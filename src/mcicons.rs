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
/// have their own picture; blocks are shown with a face of their block texture.
pub fn candidates(material: &str) -> Vec<String> {
    let n = normalize(material);
    if n.is_empty() {
        return Vec::new();
    }
    let mut v = vec![format!("item/{n}.png"), format!("block/{n}.png")];
    for suffix in ["front", "side", "top", "bottom", "0"] {
        v.push(format!("block/{n}_{suffix}.png"));
    }
    v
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
    for kind in ["item", "block"] {
        std::fs::create_dir_all(tmp.join(kind)).map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    for (i, rel) in &wanted {
        let mut f = zip.by_index(*i).map_err(|e| e.to_string())?;
        let mut bytes = Vec::with_capacity(f.size() as usize);
        f.by_ref().take(MAX_FILE_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        std::fs::write(tmp.join(rel), bytes).map_err(|e| format!("{rel}: {e}"))?;
    }
    let dest = root.join(version);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&tmp, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    std::fs::write(root.join("active.txt"), version).map_err(|e| e.to_string())?;
    GENERATION.fetch_add(1, Ordering::Relaxed);
    Ok(wanted.len())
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
            let face = NOT_ITEMS.iter().any(|s| stem.ends_with(s)) || stem.chars().last().is_some_and(|c| c.is_ascii_digit()) || stem.contains("_stage");
            if kind == "item" || !face {
                set.insert(stem.to_uppercase());
            } else if let Some(base) = ["_front", "_side", "_top"].iter().find_map(|f| stem.strip_suffix(f)).filter(|b| !b.is_empty()) {
                // a block known only by its faces (a furnace has `furnace_front`, `furnace_side`, `furnace_top`)
                set.insert(base.to_uppercase());
            }
        }
    }
    set.into_iter().collect()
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
        candidates(&key).into_iter().find_map(|rel| decode(&std::fs::read(dir.join(rel)).ok()?))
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

    // one test: the textures folder is chosen by an environment variable (shared by the whole process)
    #[test]
    fn textures_are_loaded_by_hand_from_a_jar_and_can_be_removed() {
        let dir = std::env::temp_dir().join(format!("lienzo-mcicons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // SAFETY: the only test that reads or writes this variable, and no other thread of it runs meanwhile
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
        assert!(rgba("minecraft:furnace").is_some(), "a block shown with its front face");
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
        let c = candidates("TRIPWIRE_HOOK");
        assert_eq!(c[0], "item/tripwire_hook.png");
        assert_eq!(c[1], "block/tripwire_hook.png");
        assert!(c.contains(&"block/tripwire_hook_front.png".to_string()));
        assert!(candidates("").is_empty());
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
