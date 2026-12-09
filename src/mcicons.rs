//! Pictures and names of Minecraft items for the editor and Try it.
//!
//! Minecraft's textures are Mojang's: Lienzo UI neither ships nor shares them. A person loads them **by hand** from
//! their own copy of the game: they say which game version (a client `.jar` of `.minecraft/versions`), and the app reads
//! every item and block texture of that jar into a folder of the user's own computer (`library::minecraft_textures_dir`).
//! They are used only to draw the editor and Try it. They are never written into a design, an export, a resource pack or
//! anything uploaded, and *Remove textures* deletes them. Without them the editor shows the material name, as before.
//! `LIENZO_MC_CACHE` points the folder somewhere else (tests).

use eframe::egui;
use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Changes whenever the loaded textures change, so the pictures already read are read again.
static GENERATION: AtomicU64 = AtomicU64::new(0);
const MAX_FILES: usize = 8_000;
const MAX_FILE_BYTES: u64 = 256 * 1024;

/// Changes whenever the textures are loaded or removed.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("LIENZO_MC_CACHE").map(PathBuf::from).unwrap_or_else(crate::library::minecraft_textures_dir)
}

fn valid_version(v: &str) -> bool {
    !v.is_empty() && v.len() <= 40 && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The game versions found in the default launcher folder, as (version, client jar). Only a suggestion for the window:
/// nothing is read until the person presses *Load*.
pub fn detected_versions() -> Vec<(String, PathBuf)> {
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".minecraft"))) else { return Vec::new() };
    let versions = if appdata.join(".minecraft/versions").is_dir() { appdata.join(".minecraft/versions") } else { appdata.join("versions") };
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(versions)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let jar = e.path().join(format!("{name}.jar"));
            (valid_version(&name) && jar.is_file()).then_some((name, jar))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Normalised item name: `DIAMOND_SWORD`, `minecraft:diamond_sword` and ` Diamond_Sword ` are the same.
pub fn normalize(material: &str) -> String {
    let m = material.trim().to_lowercase();
    m.trim_start_matches("minecraft:").chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_').collect()
}

/// Files (relative to the textures folder of a version) where the picture of an item may be, most likely first: items
/// have their own flat picture; a block that has none is drawn as a cube from its block textures (see `cube`).
pub fn candidates(material: &str) -> Vec<String> {
    let n = normalize(material);
    if n.is_empty() {
        return Vec::new();
    }
    vec![format!("item/{n}.png")]
}

/// Block textures to try for one face of the cube of block `n`, most likely first.
fn face_files(n: &str, face: &str) -> Vec<String> {
    let order: &[&str] = match face {
        "top" => &["_top", "", "_side", "_front"],
        "left" => &["_front", "_side", "", "_top"],
        _ => &["_side", "_front", "", "_top"],
    };
    order.iter().map(|s| format!("block/{n}{s}.png")).collect()
}

/// Draws a block as the game does in inventories: a cube seen from above, its top face light and its two sides darker.
/// 32 x 32 pixels, transparent outside the cube. Each face samples its texture without smoothing.
pub fn cube(top: &image::RgbaImage, left: &image::RgbaImage, right: &image::RgbaImage) -> image::RgbaImage {
    let mut out = image::RgbaImage::new(32, 32);
    let sample = |img: &image::RgbaImage, s: f32, t: f32, shade: f32| {
        let x = ((s * img.width() as f32) as u32).min(img.width() - 1);
        let y = ((t * img.height() as f32) as u32).min(img.height() - 1);
        let p = img.get_pixel(x, y).0;
        image::Rgba([(p[0] as f32 * shade) as u8, (p[1] as f32 * shade) as u8, (p[2] as f32 * shade) as u8, p[3]])
    };
    for py in 0..32u32 {
        for px in 0..32u32 {
            let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
            // top face: (16, 0) + s * (16, 8) + t * (-16, 8)
            let (s, t) = (((x - 16.0) / 16.0 + y / 8.0) / 2.0, (y / 8.0 - (x - 16.0) / 16.0) / 2.0);
            if (0.0..1.0).contains(&s) && (0.0..1.0).contains(&t) {
                out.put_pixel(px, py, sample(top, s, t, 1.0));
                continue;
            }
            // left face: (0, 8) + s * (16, 8) + t * (0, 16)
            let s = x / 16.0;
            let t = (y - 8.0 - 8.0 * s) / 16.0;
            if x < 16.0 && (0.0..1.0).contains(&t) {
                out.put_pixel(px, py, sample(left, s, t, 0.8));
                continue;
            }
            // right face: (16, 16) + s * (16, -8) + t * (0, 16)
            let s = (x - 16.0) / 16.0;
            let t = (y - 16.0 + 8.0 * s) / 16.0;
            if x >= 16.0 && (0.0..1.0).contains(&t) {
                out.put_pixel(px, py, sample(right, s, t, 0.6));
            }
        }
    }
    out
}

/// The loaded version, if any.
pub fn active() -> Option<String> {
    let v = std::fs::read_to_string(cache_dir().join("active.txt")).ok()?.trim().to_string();
    (valid_version(&v) && cache_dir().join(&v).is_dir()).then_some(v)
}

/// Reads every item and block texture of the game `jar` into the textures folder as `version` and makes it the loaded
/// one (the previous load is replaced). Returns how many pictures were kept.
pub fn load_from_jar(jar: &Path, version: &str) -> Result<usize, String> {
    if !valid_version(version) {
        return Err("the version name may only have letters, digits, dots, dashes and underscores".into());
    }
    let file = std::fs::File::open(jar).map_err(|e| format!("{}: {e}", jar.display()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| "that file is not a Minecraft client .jar".to_string())?;
    let mut wanted: Vec<(usize, String)> = Vec::new();
    for i in 0..zip.len() {
        let Ok(f) = zip.by_index(i) else { continue };
        let Ok(name) = f.name().map(|n| n.to_string()) else { continue };
        let Some(rest) = name.strip_prefix("assets/minecraft/textures/") else { continue };
        let Some((kind, file)) = rest.split_once('/') else { continue };
        if kind == "entity" {
            // the items that are drawn from an entity model: chests, shulker boxes and heads
            if entity_wanted(file) && f.size() <= MAX_FILE_BYTES && wanted.len() < MAX_FILES {
                wanted.push((i, format!("entity/{}", file.replace('/', "__"))));
            }
            continue;
        }
        let ok_name = file.ends_with(".png") && !file.contains('/') && file.len() <= 80 && file.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'));
        if (kind == "item" || kind == "block") && ok_name && f.size() <= MAX_FILE_BYTES && wanted.len() < MAX_FILES {
            wanted.push((i, format!("{kind}/{file}")));
        }
    }
    if !wanted.iter().any(|(_, n)| n.starts_with("item/")) {
        return Err("that .jar has no Minecraft item textures".into());
    }
    let root = cache_dir();
    let tmp = root.join(format!("{version}.loading"));
    let _ = std::fs::remove_dir_all(&tmp);
    for kind in ["item", "block", "entity", "font"] {
        std::fs::create_dir_all(tmp.join(kind)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    for (i, rel) in &wanted {
        let mut f = zip.by_index(*i).map_err(|e| e.to_string())?;
        let mut bytes = Vec::with_capacity(f.size() as usize);
        f.by_ref().take(MAX_FILE_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        std::fs::write(tmp.join(rel), bytes).map_err(|e| format!("{rel}: {e}"))?;
    }
    // the font of the game, for the texts of the previews (a jar without it only loses that)
    for (inside, kept) in crate::mcfont::JAR_FILES {
        let Ok(mut f) = zip.by_name(inside) else { continue };
        let mut bytes = Vec::new();
        f.by_ref().take(MAX_FILE_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        std::fs::write(tmp.join(kept), bytes).map_err(|e| format!("{kept}: {e}"))?;
    }
    let dest = root.join(version);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&tmp, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    std::fs::write(root.join("active.txt"), version).map_err(|e| e.to_string())?;
    GENERATION.fetch_add(1, Ordering::Relaxed);
    Ok(wanted.len())
}

/// The entity textures that are kept: those of the items that have no flat picture because the game draws them from a model.
fn entity_wanted(file: &str) -> bool {
    matches!(file, "chest/normal.png" | "chest/trapped.png" | "chest/ender.png" | "steve.png" | "player/wide/steve.png" | "skeleton/skeleton.png" | "skeleton/wither_skeleton.png" | "zombie/zombie.png" | "creeper/creeper.png")
        || matches!(file, "banner_base.png" | "shield_base_nopattern.png")
        || ((file.starts_with("shulker/shulker") || file.starts_with("bed/")) && file.ends_with(".png") && file.matches('/').count() == 1 && file.len() <= 40)
}

/// Deletes every texture that was loaded.
pub fn clear() -> Result<(), String> {
    let root = cache_dir();
    if root.exists() {
        std::fs::remove_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    }
    GENERATION.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

/// The 16 dye colours, with the name the items use (`RED_BANNER`).
const DYES: [(&str, [u8; 3]); 16] = [
    ("white", [249, 255, 254]),
    ("orange", [249, 128, 29]),
    ("magenta", [199, 78, 189]),
    ("light_blue", [58, 179, 218]),
    ("yellow", [254, 216, 61]),
    ("lime", [128, 199, 31]),
    ("pink", [243, 139, 170]),
    ("gray", [71, 79, 82]),
    ("light_gray", [157, 157, 151]),
    ("cyan", [22, 156, 156]),
    ("purple", [137, 50, 184]),
    ("blue", [60, 68, 170]),
    ("brown", [131, 84, 50]),
    ("green", [94, 124, 22]),
    ("red", [176, 46, 38]),
    ("black", [29, 29, 33]),
];

/// Suffixes of block textures that are faces or states of a block, not an item of their own.
const NOT_ITEMS: [&str; 14] = ["_top", "_side", "_front", "_bottom", "_back", "_overlay", "_inner", "_end", "_on", "_off", "_open", "_lit", "_powered", "_particle"];

/// The names of the loaded items (and blocks that are items), sorted. A help to pick a material, not a validator.
pub fn names() -> Vec<String> {
    let Some(v) = active() else { return Vec::new() };
    let mut set = BTreeSet::new();
    for kind in ["item", "block"] {
        for e in std::fs::read_dir(cache_dir().join(&v).join(kind)).into_iter().flatten().flatten() {
            let file = e.file_name().to_string_lossy().to_string();
            let Some(stem) = file.strip_suffix(".png") else { continue };
            // the pictures of empty armor and tool slots of the interface are not items
            if stem.starts_with("empty_") {
                continue;
            }
            let face = NOT_ITEMS.iter().any(|s| stem.ends_with(s)) || stem.chars().last().is_some_and(|c| c.is_ascii_digit()) || stem.contains("_stage");
            if kind == "item" || !face {
                set.insert(stem.to_uppercase());
            } else if let Some(base) = ["_front", "_side", "_top"].iter().find_map(|f| stem.strip_suffix(f)).filter(|b| !b.is_empty()) {
                // a block known only by its faces (a furnace has `furnace_front`, `furnace_side`, `furnace_top`)
                set.insert(base.to_uppercase());
            }
        }
    }
    // chests, shulker boxes and heads, from the entity textures that were kept
    for e in std::fs::read_dir(cache_dir().join(&v).join("entity")).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().to_string();
        let Some(stem) = file.strip_suffix(".png") else { continue };
        let name = match stem {
            "chest__normal" => Some("CHEST".to_string()),
            "chest__trapped" => Some("TRAPPED_CHEST".to_string()),
            "chest__ender" => Some("ENDER_CHEST".to_string()),
            "steve" | "player__wide__steve" => Some("PLAYER_HEAD".to_string()),
            "skeleton__skeleton" => Some("SKELETON_SKULL".to_string()),
            "skeleton__wither_skeleton" => Some("WITHER_SKELETON_SKULL".to_string()),
            "zombie__zombie" => Some("ZOMBIE_HEAD".to_string()),
            "creeper__creeper" => Some("CREEPER_HEAD".to_string()),
            "shulker__shulker" => Some("SHULKER_BOX".to_string()),
            _ => stem.strip_prefix("shulker__shulker_").map(|c| format!("{}_SHULKER_BOX", c.to_uppercase())),
        };
        set.extend(name);
    }
    // banners are one sheet tinted with the dye; shields and beds have their own sheets
    let entity = cache_dir().join(&v).join("entity");
    if entity.join("banner_base.png").is_file() {
        set.extend(DYES.iter().map(|(c, _)| format!("{}_BANNER", c.to_uppercase())));
    }
    if entity.join("shield_base_nopattern.png").is_file() {
        set.insert("SHIELD".to_string());
    }
    for e in std::fs::read_dir(&entity).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().to_string();
        if let Some(c) = file.strip_prefix("bed__").and_then(|f| f.strip_suffix(".png")) {
            set.insert(format!("{}_BED", c.to_uppercase()));
        }
    }
    set.into_iter().collect()
}

fn sub(img: &image::RgbaImage, x: u32, y: u32, w: u32, h: u32) -> image::RgbaImage {
    let (w, h) = (w.min(img.width().saturating_sub(x)).max(1), h.min(img.height().saturating_sub(y)).max(1));
    image::imageops::crop_imm(img, x.min(img.width() - 1), y.min(img.height() - 1), w, h).to_image()
}

fn stack(top: &image::RgbaImage, bottom: &image::RgbaImage) -> image::RgbaImage {
    let mut out = image::RgbaImage::new(top.width().max(bottom.width()), top.height() + bottom.height());
    image::imageops::replace(&mut out, top, 0, 0);
    image::imageops::replace(&mut out, bottom, 0, top.height() as i64);
    out
}

/// A picture centred on a transparent square (items are drawn in a square cell).
fn centered(img: &image::RgbaImage, side: u32) -> image::RgbaImage {
    let mut out = image::RgbaImage::new(side, side);
    image::imageops::replace(&mut out, img, ((side.saturating_sub(img.width())) / 2) as i64, ((side.saturating_sub(img.height())) / 2) as i64);
    out
}

/// The cube of an item the game draws from an entity model (a chest, a shulker box, a head), from the faces of its
/// texture sheet. `None` when the item is not one of those or its texture was not loaded.
fn entity_cube(dir: &Path, key: &str) -> Option<image::RgbaImage> {
    let load = |file: &str| -> Option<image::RgbaImage> { image::load_from_memory(&std::fs::read(dir.join("entity").join(file)).ok()?).ok().map(|i| i.to_rgba8()) };
    match key {
        "chest" | "trapped_chest" | "ender_chest" => {
            let sheet = load(match key {
                "chest" => "chest__normal.png",
                "trapped_chest" => "chest__trapped.png",
                _ => "chest__ender.png",
            })?;
            if sheet.width() < 64 || sheet.height() < 64 {
                return None;
            }
            // lid 14 x 5 x 14 at (0, 0), body 14 x 10 x 14 at (0, 19), latch 2 x 4 x 1 at (0, 0)
            let mut front = stack(&sub(&sheet, 14, 14, 14, 5), &sub(&sheet, 14, 33, 14, 10));
            image::imageops::overlay(&mut front, &sub(&sheet, 1, 1, 2, 4), 6, 3);
            let side = stack(&sub(&sheet, 0, 14, 14, 5), &sub(&sheet, 0, 33, 14, 10));
            Some(cube(&sub(&sheet, 14, 0, 14, 14), &front, &side))
        }
        k if k.ends_with("shulker_box") => {
            let color = k.strip_suffix("shulker_box")?.trim_end_matches('_');
            let sheet = load(&if color.is_empty() { "shulker__shulker.png".to_string() } else { format!("shulker__shulker_{color}.png") })?;
            if sheet.width() < 64 || sheet.height() < 64 {
                return None;
            }
            // lid 16 x 12 x 16 at (0, 0), base 16 x 8 x 16 at (0, 28)
            let front = stack(&sub(&sheet, 16, 16, 16, 12), &sub(&sheet, 16, 44, 16, 8));
            let side = stack(&sub(&sheet, 0, 16, 16, 12), &sub(&sheet, 0, 44, 16, 8));
            Some(cube(&sub(&sheet, 16, 0, 16, 16), &front, &side))
        }
        "player_head" | "skeleton_skull" | "wither_skeleton_skull" | "zombie_head" | "creeper_head" => {
            let sheet = load(match key {
                "player_head" => {
                    if dir.join("entity/player__wide__steve.png").is_file() {
                        "player__wide__steve.png"
                    } else {
                        "steve.png"
                    }
                }
                "skeleton_skull" => "skeleton__skeleton.png",
                "wither_skeleton_skull" => "skeleton__wither_skeleton.png",
                "zombie_head" => "zombie__zombie.png",
                _ => "creeper__creeper.png",
            })?;
            if sheet.width() < 32 || sheet.height() < 16 {
                return None;
            }
            // head 8 x 8 x 8 at (0, 0): top (8, 0), front (8, 8), side (16, 8)
            Some(cube(&sub(&sheet, 8, 0, 8, 8), &sub(&sheet, 8, 8, 8, 8), &sub(&sheet, 16, 8, 8, 8)))
        }
        "shield" => {
            let sheet = load("shield_base_nopattern.png")?;
            if sheet.width() < 14 || sheet.height() < 24 {
                return None;
            }
            // the plate, 12 x 22 at (1, 1) of the sheet
            Some(centered(&sub(&sheet, 1, 1, 12, 22), 22))
        }
        k if k.ends_with("_banner") => {
            let color = k.strip_suffix("_banner")?;
            let (_, rgb) = DYES.iter().find(|(c, _)| *c == color)?;
            let sheet = load("banner_base.png")?;
            if sheet.width() < 22 || sheet.height() < 42 {
                return None;
            }
            // the cloth, 20 x 40 at (1, 1), tinted with the dye
            let mut cloth = sub(&sheet, 1, 1, 20, 40);
            for p in cloth.pixels_mut() {
                for i in 0..3 {
                    p.0[i] = (p.0[i] as u16 * rgb[i] as u16 / 255) as u8;
                }
            }
            Some(centered(&cloth, 40))
        }
        k if k.ends_with("_bed") => {
            let color = k.strip_suffix("_bed")?;
            let sheet = load(&format!("bed__{color}.png"))?;
            if sheet.width() < 22 || sheet.height() < 44 {
                return None;
            }
            // seen from above: the head (pillow) over the foot, each 16 x 16 (at (6, 6) and (6, 28))
            Some(centered(&stack(&sub(&sheet, 6, 6, 16, 16), &sub(&sheet, 6, 28, 16, 16)), 32))
        }
        _ => None,
    }
}

/// Takes the first frame of an animated texture (a strip of square frames) and decodes it to RGBA.
fn decode(png: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(png).ok()?.to_rgba8();
    let (w, h) = (img.width(), img.height());
    if w == 0 || w > 512 || h > 16_384 {
        return None;
    }
    let side = if h > w && h % w == 0 { w } else { h.min(512) };
    let frame = image::imageops::crop_imm(&img, 0, 0, w, side).to_image();
    Some((frame.width(), frame.height(), frame.into_raw()))
}

type Picture = Option<(u32, u32, Vec<u8>)>;
static PICTURES: Mutex<Option<(u64, HashMap<String, Picture>)>> = Mutex::new(None);

/// The picture of an item as RGBA from the loaded textures (`None` when none are loaded or the item has no picture).
pub fn rgba(material: &str) -> Option<(u32, u32, Vec<u8>)> {
    let key = normalize(material);
    if key.is_empty() {
        return None;
    }
    let generation = GENERATION.load(Ordering::Relaxed);
    let mut g = PICTURES.lock().ok()?;
    if g.as_ref().is_none_or(|(n, _)| *n != generation) {
        *g = Some((generation, HashMap::new()));
    }
    let map = &mut g.as_mut()?.1;
    if let Some(hit) = map.get(&key) {
        return hit.clone();
    }
    let found = active().and_then(|v| {
        let dir = cache_dir().join(v);
        let load = |rel: String| -> Option<image::RgbaImage> {
            let (w, h, px) = decode(&std::fs::read(dir.join(rel)).ok()?)?;
            image::RgbaImage::from_raw(w, h, px)
        };
        // a flat item picture, else the block as a cube
        if let Some((w, h, px)) = candidates(&key).into_iter().find_map(|rel| decode(&std::fs::read(dir.join(rel)).ok()?)) {
            return Some((w, h, px));
        }
        let face = |name: &str| face_files(&key, name).into_iter().find_map(&load);
        if let (Some(top), Some(left), Some(right)) = (face("top"), face("left"), face("right")) {
            let c = cube(&top, &left, &right);
            return Some((c.width(), c.height(), c.into_raw()));
        }
        // chests, shulker boxes and heads: the game draws them from a model
        let c = entity_cube(&dir, &key)?;
        Some((c.width(), c.height(), c.into_raw()))
    });
    map.insert(key, found.clone());
    found
}

thread_local! {
    static TEXTURES: std::cell::RefCell<(u64, HashMap<String, Option<egui::TextureHandle>>)> = Default::default();
}

/// The picture of an item as a texture of the editor (pixels are not smoothed).
pub fn texture(ctx: &egui::Context, material: &str) -> Option<egui::TextureHandle> {
    let key = normalize(material);
    let generation = GENERATION.load(Ordering::Relaxed);
    TEXTURES.with(|t| {
        let mut t = t.borrow_mut();
        if t.0 != generation {
            *t = (generation, HashMap::new());
        }
        if let Some(hit) = t.1.get(&key) {
            return hit.clone();
        }
        let tex = rgba(&key).map(|(w, h, px)| ctx.load_texture(format!("mcitem:{key}"), egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px), egui::TextureOptions::NEAREST));
        t.1.insert(key, tex.clone());
        tex
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_jar(dir: &Path) -> PathBuf {
        use std::io::Write;
        let path = dir.join("1.99.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 10, 10, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        for name in ["assets/minecraft/textures/item/diamond_sword.png", "assets/minecraft/textures/block/stone.png", "assets/minecraft/textures/block/furnace_front.png", "assets/minecraft/textures/block/furnace_top.png", "assets/minecraft/textures/item/../evil.png", "assets/minecraft/textures/entity/zombie.png"] {
            z.start_file(name, opts).unwrap();
            z.write_all(&png).unwrap();
        }
        z.finish().unwrap();
        path
    }

    fn fake_entity_jar(dir: &Path) -> PathBuf {
        use std::io::Write;
        let path = dir.join("1.98.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        let sheet = |w: u32, h: u32, c: [u8; 4]| {
            let mut png = Vec::new();
            image::RgbaImage::from_pixel(w, h, image::Rgba(c)).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
            png
        };
        for (name, png) in [
            ("assets/minecraft/textures/item/diamond.png", sheet(16, 16, [1, 2, 3, 255])),
            ("assets/minecraft/textures/entity/chest/normal.png", sheet(64, 64, [150, 100, 40, 255])),
            ("assets/minecraft/textures/entity/shulker/shulker_red.png", sheet(64, 64, [200, 20, 20, 255])),
            ("assets/minecraft/textures/entity/shulker/shulker.png", sheet(64, 64, [150, 100, 150, 255])),
            ("assets/minecraft/textures/entity/zombie/zombie.png", sheet(64, 64, [60, 120, 60, 255])),
            ("assets/minecraft/textures/entity/zombie/other.png", sheet(64, 64, [0, 0, 0, 255])),
            ("assets/minecraft/textures/entity/banner_base.png", sheet(64, 64, [255, 255, 255, 255])),
            ("assets/minecraft/textures/entity/shield_base_nopattern.png", sheet(64, 64, [120, 90, 50, 255])),
            ("assets/minecraft/textures/entity/bed/red.png", sheet(64, 64, [190, 30, 30, 255])),
            ("assets/minecraft/textures/entity/bed/nested/x.png", sheet(64, 64, [0, 0, 0, 255])),
            ("assets/minecraft/textures/entity/player/wide/steve.png", sheet(64, 64, [180, 130, 100, 255])),
            ("assets/minecraft/textures/entity/player/slim/alex.png", sheet(64, 64, [0, 0, 0, 255])),
            ("assets/minecraft/textures/entity/pig/pig.png", sheet(64, 32, [0, 0, 0, 255])),
        ] {
            z.start_file(name, opts).unwrap();
            z.write_all(&png).unwrap();
        }
        z.finish().unwrap();
        path
    }

    #[test]
    fn chests_shulker_boxes_and_heads_are_drawn_from_their_entity_textures() {
        let dir = std::env::temp_dir().join(format!("lienzo-mcicons-entity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // SAFETY: this test and the other one that sets the variable run one after the other (they share the lock below)
        let _g = ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("LIENZO_MC_CACHE", dir.join("cache")) };
        let jar = fake_entity_jar(&dir);
        assert_eq!(load_from_jar(&jar, "1.98").unwrap(), 9, "item + only the wanted entity textures");
        let all = names();
        for n in ["CHEST", "DIAMOND", "PLAYER_HEAD", "RED_SHULKER_BOX", "SHULKER_BOX", "ZOMBIE_HEAD", "SHIELD", "RED_BANNER", "BLACK_BANNER", "RED_BED"] {
            assert!(all.contains(&n.to_string()), "{n} in {all:?}");
        }
        assert!(!all.iter().any(|n| n.contains("NESTED") || n.starts_with("BLUE_BED")));
        let banner = rgba("RED_BANNER").unwrap();
        assert_eq!((banner.0, banner.1), (40, 40));
        let mid = &banner.2[(20 * 40 + 20) * 4..(20 * 40 + 20) * 4 + 4];
        assert!(mid[0] > 150 && mid[1] < 60, "a white banner tinted red: {mid:?}");
        assert_eq!((rgba("SHIELD").unwrap().0, rgba("red_bed").unwrap().0), (22, 32));
        assert!(rgba("PURPLE_BANNER").is_some() && rgba("NOT_A_COLOUR_BANNER").is_none() && rgba("GREEN_BED").is_none());
        let chest = rgba("CHEST").unwrap();
        assert_eq!((chest.0, chest.1), (32, 32));
        assert_eq!(chest.2[(16 * 32 + 16) * 4 + 3], 255, "solid in the middle");
        assert_eq!(chest.2[3], 0, "transparent corner");
        assert!(rgba("minecraft:red_shulker_box").is_some() && rgba("SHULKER_BOX").is_some() && rgba("zombie_head").is_some() && rgba("player_head").is_some());
        assert!(rgba("TRAPPED_CHEST").is_none(), "its texture was not in the jar");
        assert!(rgba("PIG").is_none());
        clear().unwrap();
        unsafe { std::env::remove_var("LIENZO_MC_CACHE") };
        let _ = std::fs::remove_dir_all(&dir);
    }

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    // one test: the textures folder is chosen by an environment variable (shared by the whole process)
    #[test]
    fn textures_are_loaded_by_hand_from_a_jar_and_can_be_removed() {
        let dir = std::env::temp_dir().join(format!("lienzo-mcicons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // SAFETY: the tests that set this variable take the lock, so they never run at the same time
        let _g = ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("LIENZO_MC_CACHE", dir.join("cache")) };
        // nothing is read until a person loads a version
        assert!(active().is_none() && rgba("DIAMOND_SWORD").is_none() && names().is_empty());
        let jar = fake_jar(&dir);
        assert!(load_from_jar(&jar, "../bad").is_err());
        let n = load_from_jar(&jar, "1.99").unwrap();
        assert_eq!(n, 4, "item and block textures only, no path tricks, no entities");
        assert_eq!(active().as_deref(), Some("1.99"));
        let (w, h, px) = rgba("DIAMOND_SWORD").unwrap();
        assert_eq!((w, h, &px[..4]), (16, 16, &[200u8, 10, 10, 255][..]));
        let furnace = rgba("minecraft:furnace").unwrap();
        assert_eq!((furnace.0, furnace.1), (32, 32), "a block without a flat picture is drawn as a cube");
        let stone = rgba("STONE").unwrap();
        assert_eq!(stone.2[(16 * 32 + 16) * 4 + 3], 255, "the middle of the cube is solid");
        assert_eq!(stone.2[3], 0, "the corner is transparent");
        assert!(rgba("zombie").is_none());
        assert_eq!(names(), vec!["DIAMOND_SWORD", "FURNACE", "STONE"], "a block known only by its faces is listed once");
        assert!(!dir.join("cache/1.99/item/evil.png").exists());
        clear().unwrap();
        assert!(active().is_none() && rgba("DIAMOND_SWORD").is_none() && names().is_empty());
        unsafe { std::env::remove_var("LIENZO_MC_CACHE") };
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_are_normalised_and_candidates_cover_items_and_blocks() {
        assert_eq!(normalize("DIAMOND_SWORD"), "diamond_sword");
        assert_eq!(normalize("minecraft:Stone "), "stone");
        assert_eq!(normalize("../../etc"), "etc", "no path characters survive");
        assert_eq!(candidates("TRIPWIRE_HOOK"), vec!["item/tripwire_hook.png"]);
        assert_eq!(face_files("furnace", "left")[0], "block/furnace_front.png");
        assert_eq!(face_files("oak_log", "top")[0], "block/oak_log_top.png");
        assert_eq!(face_files("oak_log", "right")[1], "block/oak_log_front.png");
        assert!(candidates("").is_empty());
    }

    #[test]
    fn a_cube_has_a_light_top_and_darker_sides_and_transparent_corners() {
        let face = |c: [u8; 4]| image::RgbaImage::from_pixel(16, 16, image::Rgba(c));
        let c = cube(&face([200, 100, 50, 255]), &face([200, 100, 50, 255]), &face([200, 100, 50, 255]));
        let px = |x: u32, y: u32| c.get_pixel(x, y).0;
        assert_eq!(px(16, 4), [200, 100, 50, 255], "top");
        assert_eq!(px(6, 20)[0], 160, "left side at 80 %");
        assert_eq!(px(26, 20)[0], 120, "right side at 60 %");
        assert_eq!((px(0, 0)[3], px(31, 0)[3], px(0, 31)[3], px(31, 31)[3]), (0, 0, 0, 0));
    }

    #[test]
    fn an_animated_strip_gives_its_first_square_frame() {
        let mut img = image::RgbaImage::new(16, 64);
        for y in 0..64 {
            for x in 0..16 {
                img.put_pixel(x, y, image::Rgba([(y / 16) as u8 * 50, 0, 0, 255]));
            }
        }
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let (w, h, px) = decode(&png).unwrap();
        assert_eq!((w, h), (16, 16));
        assert_eq!(px[0], 0, "the first frame");
    }
}
