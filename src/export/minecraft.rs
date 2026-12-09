//! Minecraft export (profile `minecraft.inventory`, Paper 1.20.1, vanilla client) for the Dalytria UI runtime.
//!
//! One design gives, inside the server folder:
//! - `plugins/DalytriaUI/interfaces/<id>.dui.json`: the DUI-IR document (working name and version 1, pending approval),
//!   the only thing the Java runtime reads. It knows nothing about Lienzo UI's internal structures.
//! - `plugins/DalytriaUI/resourcepacks/<id>/…` and `<id>.zip` when the design uses Glyphs: `pack.mcmeta`, one bitmap font
//!   and the textures. The zip is reproducible (fixed timestamps, sorted entries) and its SHA-256 is in the IR.
//!
//! The rules come from `crate::mcprofile` (nothing is duplicated here). A design that exceeds the profile is rejected
//! with every problem listed; it is never exported silently.

use super::Change;
use crate::components as comp;
use crate::mcprofile::{self, Profile};
use crate::model::Doc;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const MC_ROOT: &str = "plugins/DalytriaUI";
pub const IR_FORMAT: &str = "dui-ir";
pub const IR_VERSION: u32 = 1;
const FIRST_GLYPH: u32 = 0xE000;
const LAST_GLYPH: u32 = 0xF8FF;

pub fn is_minecraft_root(d: &Path) -> bool {
    d.join("server.properties").is_file() || d.join("config/paper-global.yml").is_file()
}

/// The server folder that contains `dir`, looking upward.
pub fn find_minecraft_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().find(|d| is_minecraft_root(d)).map(|d| d.to_path_buf())
}

/// Identifier of the interface (file name and runtime id).
pub fn interface_id(doc: &Doc) -> String {
    super::godot::snake(&doc.title)
}

pub struct Built {
    pub ir: Value,
    /// Project-relative files, in a fixed order.
    pub files: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
}

struct GlyphOut {
    key: String,
    namespace: String,
    font: String,
    texture: String,
    ch: char,
    ascent: i64,
    height: i64,
    png: Vec<u8>,
}

/// Background glyph: every plain picture, shape or empty frame of the design is painted into one picture the size of the
/// vanilla container. The runtime draws it through the title of the inventory.
struct Background {
    img: image::RgbaImage,
    width: u32,
    height: u32,
    /// Texts of the design painted into the picture.
    texts: usize,
    /// Top-left corner of the picture relative to the container (0 or negative).
    ox: i64,
    oy: i64,
    /// Where the cursor is when the title starts (the sequence ends there) and the ascent of a glyph whose top is at y = 0.
    title_x: i64,
    ascent: i64,
}

/// A glyph texture of the font cannot be larger than 256 x 256 (Minecraft's font atlas page): bigger pictures are cut
/// into tiles, one character each. First character of the tiles and of the spaces (private use area).
const BG_TILE: u32 = 256;
const BG_FIRST_TILE: u32 = 0xE000;
const BG_FIRST_SPACE: u32 = 0xF801;
/// How far the background may reach outside the container, in pixels.
const BG_MARGIN: f32 = 512.0;
/// Above the container the first tile needs ascent (title y + 7 - top) <= its height (<= 256).
const BG_TOP_MARGIN: f32 = 230.0;

fn blend(img: &mut image::RgbaImage, x: i64, y: i64, c: [u8; 4], k: f32) {
    if x < 0 || y < 0 || x >= img.width() as i64 || y >= img.height() as i64 {
        return;
    }
    let a = (c[3] as f32 / 255.0) * k.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let d = img.get_pixel_mut(x as u32, y as u32);
    let da = d[3] as f32 / 255.0;
    let oa = a + da * (1.0 - a);
    for i in 0..3 {
        d[i] = if oa > 0.0 { ((c[i] as f32 * a + d[i] as f32 * da * (1.0 - a)) / oa).round() as u8 } else { 0 };
    }
    d[3] = (oa * 255.0).round() as u8;
}

/// True when the point (relative to a w x h box) lies inside its rounded corners.
fn in_rounded(px: f32, py: f32, w: f32, h: f32, r: f32) -> bool {
    let r = r.clamp(0.0, w.min(h) / 2.0);
    let (cx, cy) = (px.clamp(r, (w - r).max(r)), py.clamp(r, (h - r).max(r)));
    let (dx, dy) = (px - cx, py - cy);
    dx * dx + dy * dy <= r * r + 0.25
}

/// Paints the text of an element with the same egui layout the editor uses, into `img` (software rasteriser: the glyph
/// atlas is sampled triangle by triangle). Rotation is ignored.
fn render_text(img: &mut image::RgbaImage, e: &crate::model::Element, op: f32) {
    use eframe::egui::{self, epaint::{ClippedPrimitive, Primitive, TextShape}, Color32, TextureId};
    let text = e.caption();
    if text.is_empty() || e.w <= 0.0 {
        return;
    }
    let color = Color32::from_rgba_unmultiplied(e.text_color[0], e.text_color[1], e.text_color[2], (e.text_color[3] as f32 * op.clamp(0.0, 1.0)).round() as u8);
    let ctx = egui::Context::default();
    let (pl, pr, pv) = crate::render::text_padding(e);
    let inner_w = (e.w - pl - pr).max(1.0);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let galley = ui.painter().layout_job(crate::render::text_job(e, text, 1.0, inner_w, Some(color)));
        let gh = galley.size().y;
        let left = e.x + pl;
        let ax = match e.align {
            0 => left,
            2 => left + inner_w,
            _ => left + inner_w / 2.0,
        };
        let ay = if e.kind == crate::model::Kind::Text {
            e.y
        } else {
            match e.valign {
                0 => e.y + pv,
                2 => e.y + e.h - pv - gh,
                _ => e.y + (e.h - gh) / 2.0,
            }
        };
        let pos = egui::pos2(ax, ay);
        if e.bold {
            ui.painter().add(TextShape::new(pos + egui::vec2(e.font_size * 0.035, 0.0), galley.clone(), color));
        }
        ui.painter().add(TextShape::new(pos, galley, color));
    });
    // the glyph atlas: a full upload followed by patches
    let mut atlas: Option<([usize; 2], Vec<Color32>)> = None;
    for (id, deltas) in out.textures_delta.set.drain() {
        if id != TextureId::Managed(0) {
            continue;
        }
        for delta in deltas {
            let egui::ImageData::Color(c) = delta.image;
            match delta.pos {
                None => atlas = Some((c.size, c.pixels.clone())),
                Some([x0, y0]) => {
                    if let Some(([aw, ah], px)) = atlas.as_mut() {
                        for row in 0..c.size[1].min(ah.saturating_sub(y0)) {
                            for col in 0..c.size[0].min(aw.saturating_sub(x0)) {
                                px[(y0 + row) * *aw + x0 + col] = c.pixels[row * c.size[0] + col];
                            }
                        }
                    }
                }
            }
        }
    }
    let Some(([aw, ah], atlas)) = atlas else { return };
    for ClippedPrimitive { clip_rect, primitive } in ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point) {
        let Primitive::Mesh(mesh) = primitive else { continue };
        if mesh.texture_id != TextureId::Managed(0) {
            continue;
        }
        for t in mesh.indices.chunks_exact(3) {
            let v = [mesh.vertices[t[0] as usize], mesh.vertices[t[1] as usize], mesh.vertices[t[2] as usize]];
            let area = (v[1].pos.x - v[0].pos.x) * (v[2].pos.y - v[0].pos.y) - (v[2].pos.x - v[0].pos.x) * (v[1].pos.y - v[0].pos.y);
            if area.abs() < 1e-6 {
                continue;
            }
            let (minx, maxx) = (v.iter().map(|q| q.pos.x).fold(f32::MAX, f32::min).floor() as i64, v.iter().map(|q| q.pos.x).fold(f32::MIN, f32::max).ceil() as i64);
            let (miny, maxy) = (v.iter().map(|q| q.pos.y).fold(f32::MAX, f32::min).floor() as i64, v.iter().map(|q| q.pos.y).fold(f32::MIN, f32::max).ceil() as i64);
            for py in miny.max(0)..=maxy.min(img.height() as i64 - 1) {
                for px in minx.max(0)..=maxx.min(img.width() as i64 - 1) {
                    let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                    if fx < clip_rect.min.x || fx > clip_rect.max.x || fy < clip_rect.min.y || fy > clip_rect.max.y {
                        continue;
                    }
                    let w0 = ((v[1].pos.x - fx) * (v[2].pos.y - fy) - (v[2].pos.x - fx) * (v[1].pos.y - fy)) / area;
                    let w1 = ((v[2].pos.x - fx) * (v[0].pos.y - fy) - (v[0].pos.x - fx) * (v[2].pos.y - fy)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -0.001 || w1 < -0.001 || w2 < -0.001 {
                        continue;
                    }
                    let (u, vv) = (w0 * v[0].uv.x + w1 * v[1].uv.x + w2 * v[2].uv.x, w0 * v[0].uv.y + w1 * v[1].uv.y + w2 * v[2].uv.y);
                    let (tx, ty) = (((u * aw as f32) as usize).min(aw - 1), ((vv * ah as f32) as usize).min(ah - 1));
                    let texel = atlas[ty * aw + tx];
                    let c = v[0].color;
                    // both are premultiplied: the product is the premultiplied source
                    let sa = c.a() as f32 / 255.0 * texel.a() as f32 / 255.0;
                    if sa <= 0.0 {
                        continue;
                    }
                    let ch = |cc: u8, tt: u8| ((cc as f32 / 255.0 * tt as f32 / 255.0) / sa * 255.0).round().clamp(0.0, 255.0) as u8;
                    blend(img, px, py, [ch(c.r(), texel.r()), ch(c.g(), texel.g()), ch(c.b(), texel.b()), 255], sa);
                }
            }
        }
    }
}

/// Fills the box of a panel, button, ellipse or picture-less image the way the editor draws it (solid colour, rounded
/// corners, stroke inside).
fn fill_shape(img: &mut image::RgbaImage, e: &crate::model::Element, op: f32) {
    let (x0, y0) = (e.x.round() as i64, e.y.round() as i64);
    let (w, h) = (e.w.round().max(1.0), e.h.round().max(1.0));
    let ellipse = e.kind == crate::model::Kind::Ellipse;
    let radius = if ellipse { w.min(h) / 2.0 } else { e.radius };
    let sw = e.stroke_w.max(0.0);
    for py in 0..h as i64 {
        for px in 0..w as i64 {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let inside = if ellipse {
                let (nx, ny) = ((fx - w / 2.0) / (w / 2.0), (fy - h / 2.0) / (h / 2.0));
                nx * nx + ny * ny <= 1.0
            } else {
                in_rounded(fx, fy, w, h, radius)
            };
            if !inside {
                continue;
            }
            let on_stroke = sw > 0.0 && e.stroke[3] > 0 && {
                if ellipse {
                    let (nx, ny) = ((fx - w / 2.0) / (w / 2.0 - sw).max(0.5), (fy - h / 2.0) / (h / 2.0 - sw).max(0.5));
                    nx * nx + ny * ny > 1.0
                } else {
                    !in_rounded(fx - sw, fy - sw, (w - 2.0 * sw).max(0.0), (h - 2.0 * sw).max(0.0), (radius - sw).max(0.0))
                }
            };
            blend(img, x0 + px, y0 + py, if on_stroke { e.stroke } else { e.fill }, op);
        }
    }
}

/// The relief and the filled part of a bar of the Minecraft pieces (`mcpieces::overlays`), the same rectangles the editor draws.
fn fill_overlays(img: &mut image::RgbaImage, e: &crate::model::Element, op: f32) {
    let (x0, y0) = (e.x.round() as i64, e.y.round() as i64);
    for o in crate::mcpieces::overlays(e) {
        let [x, y, w, h] = o.rect;
        for py in 0..h.round() as i64 {
            for px in 0..w.round() as i64 {
                blend(img, x0 + x.round() as i64 + px, y0 + y.round() as i64 + py, o.color, op);
            }
        }
    }
}

/// Advance of each ASCII character of the default font of Minecraft (pixels, spacing included). `None` when the text has
/// a character outside ASCII (the width then depends on the font fallbacks and cannot be known here).
pub fn vanilla_width(text: &str) -> Option<i64> {
    let mut total = 0;
    for c in text.chars() {
        total += match c {
            '!' | '\'' | ',' | '.' | ':' | ';' | 'i' | '|' => 2,
            '`' | 'l' => 3,
            ' ' | '"' | '(' | ')' | '*' | 'I' | '[' | ']' | 't' | '{' | '}' => 4,
            '<' | '>' | 'f' | 'k' => 5,
            '@' | '~' => 7,
            c if c.is_ascii_graphic() => 6,
            _ => return None,
        };
    }
    Some(total)
}

fn render_background(doc: &Doc, l: &mcprofile::Layout, pictures: &super::godot::Pictures, warnings: &mut Vec<String>) -> Option<Background> {
    use crate::model::Kind;
    let (cw, ch) = l.canvas();
    let title = mcprofile::title(doc);
    // a text equal to the inventory title is only a visual reference: Minecraft draws the real title, sharp
    let is_decor = |e: &crate::model::Element| {
        !(e.kind == Kind::Text && !title.is_empty() && e.text.trim() == title.trim())
            && comp::of(e).is_none()
            && doc.shown(e.id)
            && mcprofile::is_background_kind(e)
            && e.w > 0.0
            && e.h > 0.0
    };
    // The picture covers the container and whatever the design puts around it (the title text is not clipped by the
    // container, so the glyph can reach outside); at most BG_MARGIN pixels beyond each side.
    let mut b = [0.0f32, 0.0, cw, ch];
    for e in doc.elements.iter().filter(|e| is_decor(e)) {
        let a = e.aabb();
        b = [b[0].min(a[0]), b[1].min(a[1]), b[2].max(a[2]), b[3].max(a[3])];
    }
    let clamped = [b[0].max(-BG_MARGIN), b[1].max(-BG_TOP_MARGIN), b[2].min(cw + BG_MARGIN), b[3].min(ch + BG_MARGIN)];
    if clamped != b {
        warnings.push(format!("some elements reach too far outside the inventory (at most {BG_MARGIN} px at the sides and bottom, {BG_TOP_MARGIN} px above): that part is cut off"));
    }
    let (ox, oy) = (clamped[0].floor() as i64, clamped[1].floor() as i64);
    let (width, height) = ((clamped[2].ceil() as i64 - ox) as u32, (clamped[3].ceil() as i64 - oy) as u32);
    let mut img = image::RgbaImage::new(width, height);
    let mut drawn = 0usize;
    let mut texts = 0usize;
    // The cells of the container, at their place of the stacking order (see `mcprofile::cells_level`). The picture covers
    // the vanilla container, so it repaints the slots and the player's inventory the way the editor shows them.
    let draw_cells = |img: &mut image::RgbaImage| {
        let cell = |img: &mut image::RgbaImage, r: [f32; 4], fill: bool| {
            let (x, y, w, h) = (r[0].round() as i64, r[1].round() as i64, r[2].round() as i64, r[3].round() as i64);
            for py in 0..h {
                for px in 0..w {
                    let edge = if py == 0 || px == 0 {
                        Some([55, 55, 55, 255])
                    } else if py == h - 1 || px == w - 1 {
                        Some([255, 255, 255, 255])
                    } else if fill {
                        Some([139, 139, 139, 255])
                    } else {
                        None
                    };
                    if let Some(c) = edge {
                        blend(img, x + px, y + py, c, 1.0);
                    }
                }
            }
        };
        let sh = |r: [f32; 4]| [r[0] - ox as f32, r[1] - oy as f32, r[2], r[3]];
        for n in 0..l.slot_count() {
            let r = l.slot_rect(n);
            let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
            let covered = doc.elements.iter().any(|e| {
                is_decor(e)
                    && e.w < 36.0
                    && e.h < 36.0
                    && cx >= e.x
                    && cx <= e.x + e.w
                    && cy >= e.y
                    && cy <= e.y + e.h
            });
            cell(img, sh(r), !covered);
        }
        let iy = l.player_y;
        for row in 0..4i64 {
            let y = iy + row as f32 * 18.0 + if row == 3 { 4.0 } else { 0.0 };
            for c in 0..9i64 {
                cell(img, sh([8.0 + c as f32 * 18.0, y, 16.0, 16.0]), true);
            }
        }
    };
    let level = mcprofile::cells_level(doc);
    let mut cells_done = false;
    for (index, e) in doc.elements.iter().enumerate() {
        if index == level {
            draw_cells(&mut img);
            cells_done = true;
        }
        if !is_decor(e) {
            continue;
        }
        let shifted = {
            let mut c = e.clone();
            c.x -= ox as f32;
            c.y -= oy as f32;
            c
        };
        let e = &shifted;
        if e.rot.abs() > 0.01 {
            warnings.push(format!("{}: rotated elements are drawn without rotation in the background picture", e.name));
        }
        let op = e.opacity.clamp(0.0, 1.0);
        let mut painted = true;
        match e.kind {
            Kind::Image => {
                let src = pictures.files.get(&e.image).and_then(|rel| pictures.data.iter().find(|(r, _)| r == rel)).and_then(|(_, b)| image::load_from_memory(b).ok());
                match src {
                    Some(src) => {
                        let (x0, y0) = (e.x.round() as i64, e.y.round() as i64);
                        let scaled = image::imageops::resize(&src.to_rgba8(), e.w.round().max(1.0) as u32, e.h.round().max(1.0) as u32, image::imageops::FilterType::Nearest);
                        for (px, py, c) in scaled.enumerate_pixels() {
                            blend(&mut img, x0 + px as i64, y0 + py as i64, c.0, op);
                        }
                    }
                    None => {
                        // like the editor: an image without a picture is a coloured box
                        if !e.image.is_empty() {
                            warnings.push(format!("{}: its picture could not be read, a coloured box is drawn instead", e.name));
                        }
                        fill_shape(&mut img, e, op);
                    }
                }
            }
            Kind::Panel | Kind::Ellipse | Kind::Button => {
                fill_shape(&mut img, e, op);
                fill_overlays(&mut img, e, op);
            }
            Kind::Text => {
                if e.fill[3] > 0 {
                    fill_shape(&mut img, e, op);
                }
                painted = !e.caption().is_empty() || e.fill[3] > 0;
            }
            _ => painted = false,
        }
        if e.kind != Kind::Empty && !e.caption().is_empty() {
            render_text(&mut img, e, op);
            texts += 1;
            painted = true;
        }
        if painted {
            drawn += 1;
        }
    }
    if !cells_done {
        draw_cells(&mut img);
    }
    if drawn == 0 {
        return None;
    }
    // where the title begins: its left edge (a centred title of zero width starts in the middle) and 13 px under the top
    // for a title drawn at y = 6 (the baseline of the font is 7 px under the text origin)
    let (tx, ty) = l.title_origin();
    // A centred title starts at (width - text width) / 2 and its width includes the whole component: the sequence adds
    // nothing (it returns to where it began), so the cursor starts exactly where the vanilla title would.
    let title_x = tx.map(|x| x.round() as i64).unwrap_or_else(|| match vanilla_width(&mcprofile::title(doc)) {
        Some(w) => (cw as i64 - w) / 2,
        None => (cw / 2.0).floor() as i64,
    });
    Some(Background { img, width, height, texts, ox, oy, title_x, ascent: ty.round() as i64 + 7 })
}

fn component_id(id: u64) -> String {
    format!("c{id}")
}

fn png_of(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Ok(bytes);
    }
    let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Reproducible zip: sorted entries, fixed timestamp, deflate.
fn zip_of(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut buf = Vec::new();
    {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).last_modified_time(zip::DateTime::default()).unix_permissions(0o644);
        for (name, data) in sorted {
            w.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
            w.write_all(data).map_err(|e| e.to_string())?;
        }
        w.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf)
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Validates the design against the profile and builds every file. `resolve` gives the file of a picture (None = outside
/// the allowed folders). Returns all the errors at once.
pub fn build_with(doc: &Doc, resolve: impl Fn(&str) -> Option<PathBuf>) -> Result<Built, Vec<String>> {
    let Some(p) = mcprofile::of_doc(doc) else {
        return Err(vec![crate::i18n::t("Turn on the Minecraft inventory profile first (menu Minecraft)")]);
    };
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    for f in mcprofile::validate(doc) {
        let m = match &f.element {
            Some((_, name)) => format!("{name}: {}", f.message()),
            None => f.message(),
        };
        if f.error { errors.push(m) } else { warnings.push(m) }
    }
    for (_, name, i) in comp::validate_doc(doc) {
        let m = format!("{name}: {}", i.message());
        if i.error { errors.push(m) } else { warnings.push(m) }
    }
    let layout = mcprofile::layout(doc, p);
    let id = interface_id(doc);

    // ---- glyphs: unicode assignment, textures, font files
    let mut used: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for e in doc.elements.iter().filter(|e| comp::marker(e) == Some("Glyph")) {
        let font = text_of(e, "font");
        if let Some(c) = comp::get(e, "unicode").and_then(|v| v.as_str()).and_then(comp::parse_unicode) {
            if !used.entry(font.clone()).or_default().insert(c as u32) {
                errors.push(format!("{}: the character {} is used by another Glyph of the font {}", e.name, text_of(e, "unicode"), font));
            }
        }
    }
    let glyph_doc = {
        let mut g = doc.clone();
        g.elements.retain(|e| comp::marker(e) == Some("Glyph") || (comp::of(e).is_none() && mcprofile::is_background_kind(e) && !e.image.is_empty()));
        g
    };
    let pictures = match super::godot::collect_pictures_with(&glyph_doc, true, resolve) {
        Ok(x) => x,
        Err(e) => {
            errors.push(e);
            super::godot::Pictures { files: Default::default(), data: Vec::new(), warnings: Vec::new() }
        }
    };
    warnings.extend(pictures.warnings.iter().cloned());
    let mut glyphs: Vec<GlyphOut> = Vec::new();
    let mut assigned: BTreeMap<u64, char> = BTreeMap::new();
    for e in doc.elements.iter().filter(|e| comp::marker(e) == Some("Glyph")) {
        let font = text_of(e, "font");
        let texture = text_of(e, "texture");
        if !texture.starts_with("textures/") {
            errors.push(format!("{}: the texture must be inside textures/ (for example textures/ui/icon.png)", e.name));
        }
        let ch = match comp::get(e, "unicode").and_then(|v| v.as_str()).and_then(comp::parse_unicode) {
            Some(c) => c,
            None => {
                let taken = used.entry(font.clone()).or_default();
                match (FIRST_GLYPH..=LAST_GLYPH).find(|u| !taken.contains(u)).and_then(char::from_u32) {
                    Some(c) => {
                        taken.insert(c as u32);
                        c
                    }
                    None => {
                        errors.push(format!("{}: no free character is left in the font {}", e.name, font));
                        continue;
                    }
                }
            }
        };
        assigned.insert(e.id, ch);
        let png = pictures.files.get(&e.image).and_then(|rel| pictures.data.iter().find(|(r, _)| r == rel)).map(|(_, b)| b.clone());
        let png = match png {
            Some(b) => match png_of(b) {
                Ok(b) => b,
                Err(err) => {
                    errors.push(format!("{}: the picture cannot be turned into a PNG ({err})", e.name));
                    continue;
                }
            },
            None => {
                errors.push(format!("{}: the Glyph has no picture to use as its texture", e.name));
                continue;
            }
        };
        glyphs.push(GlyphOut {
            key: text_of(e, "key"),
            namespace: text_of(e, "namespace"),
            font,
            texture,
            ch,
            ascent: comp::get(e, "ascent").and_then(|v| v.as_i64()).unwrap_or(8),
            height: comp::get(e, "height").and_then(|v| v.as_i64()).unwrap_or(8),
            png,
        });
    }
    // a texture path with two different pictures would silently lose one
    let mut by_path: BTreeMap<(String, String), Vec<u8>> = BTreeMap::new();
    for g in &glyphs {
        if let Some(old) = by_path.insert((g.namespace.clone(), g.texture.clone()), g.png.clone()) {
            if old != g.png {
                errors.push(format!("two Glyphs use the texture {}:{} with different pictures", g.namespace, g.texture));
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // ---- background glyph (plain pictures and shapes)
    let background = {
        let mut bw = Vec::new();
        let bg = render_background(doc, &layout, &pictures, &mut bw);
        warnings.extend(bw);
        bg
    };

    // ---- resource pack
    let mut pack_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut resources = json!({ "fonts": [], "glyphs": [], "pack": null });
    let mut background_ir = Value::Null;
    if !glyphs.is_empty() || background.is_some() {
        pack_files.push(("pack.mcmeta".into(), pretty(&json!({ "pack": { "pack_format": p.pack_format, "description": format!("Dalytria UI - {id}") } }))));
        let mut fonts: BTreeMap<String, Vec<&GlyphOut>> = BTreeMap::new();
        for g in &glyphs {
            fonts.entry(g.font.clone()).or_default().push(g);
        }
        for (font, list) in &fonts {
            let (ns, name) = font.split_once(':').unwrap_or(("minecraft", font.as_str()));
            let providers: Vec<Value> = list
                .iter()
                .map(|g| json!({ "type": "bitmap", "file": format!("{}:{}", g.namespace, g.texture.trim_start_matches("textures/")), "ascent": g.ascent, "height": g.height, "chars": [g.ch.to_string()] }))
                .collect();
            pack_files.push((format!("assets/{ns}/font/{name}.json"), pretty(&json!({ "providers": providers }))));
        }
        let mut done = BTreeSet::new();
        for g in &glyphs {
            let path = format!("assets/{}/{}", g.namespace, g.texture);
            if done.insert(path.clone()) {
                pack_files.push((path, g.png.clone()));
            }
        }
        let mut extra_fonts: Vec<String> = Vec::new();
        if let Some(bg) = &background {
            let font = format!("dalytria:bg_{id}");
            let (providers, textures, sequence) = match background_tiles(bg, &id) {
                Ok(t) => t,
                Err(e) => return Err(vec![e]),
            };
            pack_files.push((format!("assets/dalytria/font/bg_{id}.json"), pretty(&json!({ "providers": providers }))));
            pack_files.extend(textures);
            extra_fonts.push(font.clone());
            background_ir = json!({ "font": font, "sequence": sequence, "width": bg.width, "height": bg.height, "origin": [bg.ox, bg.oy], "texts": bg.texts });
        }
        pack_files.sort_by(|a, b| a.0.cmp(&b.0));
        let zip = match zip_of(&pack_files) {
            Ok(z) => z,
            Err(e) => return Err(vec![format!("could not build the resource pack: {e}")]),
        };
        resources["fonts"] = json!(fonts.keys().cloned().chain(extra_fonts).collect::<Vec<_>>());
        resources["glyphs"] = json!(glyphs.iter().map(|g| json!({ "font": g.font, "key": format!("{}:{}", g.namespace, g.key), "char": g.ch.to_string(), "unicode": format!("U+{:04X}", g.ch as u32), "texture": format!("{}:{}", g.namespace, g.texture) })).collect::<Vec<_>>());
        resources["pack"] = json!({ "file": format!("{id}.zip"), "sha256": sha256_hex(&zip), "pack_format": p.pack_format });
        let dir = format!("{MC_ROOT}/resourcepacks");
        let mut out: Vec<(String, Vec<u8>)> = pack_files.iter().map(|(n, b)| (format!("{dir}/{id}/{n}"), b.clone())).collect();
        out.push((format!("{dir}/{id}.zip"), zip));
        return Ok(finish(doc, p, &layout, &id, &assigned, resources, background_ir, out, warnings));
    }
    Ok(finish(doc, p, &layout, &id, &assigned, resources, Value::Null, Vec::new(), warnings))
}

/// Cuts the background into tiles of at most 256 x 256 and describes how to write them: one bitmap provider per tile
/// (its own ascent places it vertically), and a space provider whose characters move the cursor horizontally (a glyph
/// advances by its width + 1, so every tile is followed by a shift). The returned string is what the title must contain.
fn background_tiles(bg: &Background, id: &str) -> Result<(Vec<Value>, Vec<(String, Vec<u8>)>, String), String> {
    let mut providers: Vec<Value> = Vec::new();
    let mut textures: Vec<(String, Vec<u8>)> = Vec::new();
    let mut spaces: BTreeMap<i64, char> = BTreeMap::new();
    let mut seq = String::new();
    let mut x = bg.title_x; // where the cursor is, relative to the container
    let mut shift = |seq: &mut String, spaces: &mut BTreeMap<i64, char>, by: i64| -> Result<(), String> {
        if by == 0 {
            return Ok(());
        }
        let next = BG_FIRST_SPACE + spaces.len() as u32;
        let c = *spaces.entry(by).or_insert_with(|| char::from_u32(next).unwrap_or('\u{F8FF}'));
        if c as u32 > 0xF8FF {
            return Err("the background needs too many different shifts".into());
        }
        seq.push(c);
        Ok(())
    };
    let mut index = 0u32;
    for (r, y0) in (0..bg.height).step_by(BG_TILE as usize).enumerate() {
        for (c, x0) in (0..bg.width).step_by(BG_TILE as usize).enumerate() {
            let (tw, th) = (BG_TILE.min(bg.width - x0), BG_TILE.min(bg.height - y0));
            let tile = image::imageops::crop_imm(&bg.img, x0, y0, tw, th).to_image();
            if tile.pixels().all(|p| p.0[3] == 0) {
                continue; // nothing to draw here
            }
            let ch = char::from_u32(BG_FIRST_TILE + index).ok_or("the background has too many tiles")?;
            index += 1;
            let want = bg.ox + x0 as i64;
            shift(&mut seq, &mut spaces, want - x)?;
            x = want;
            seq.push(ch);
            x += tw as i64 + 1;
            let file = format!("ui/bg_{id}_{r}_{c}.png");
            let mut png = Vec::new();
            tile.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
            textures.push((format!("assets/dalytria/textures/{file}"), png));
            providers.push(json!({ "type": "bitmap", "file": format!("dalytria:{file}"), "ascent": bg.ascent - (bg.oy + y0 as i64), "height": th, "chars": [ch.to_string()] }));
        }
    }
    shift(&mut seq, &mut spaces, bg.title_x - x)?;
    let advances: Map<String, Value> = spaces.iter().map(|(by, c)| (c.to_string(), json!(by))).collect();
    providers.push(json!({ "type": "space", "advances": advances }));
    Ok((providers, textures, seq))
}

fn text_of(e: &crate::model::Element, key: &str) -> String {
    comp::get(e, key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn pretty(v: &Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_default();
    s.push('\n');
    s.into_bytes()
}

#[allow(clippy::too_many_arguments)]
fn finish(doc: &Doc, p: &Profile, screen: &mcprofile::Layout, id: &str, glyph_chars: &BTreeMap<u64, char>, resources: Value, background: Value, mut files: Vec<(String, Vec<u8>)>, mut warnings: Vec<String>) -> Built {
    let mut components = Vec::new();
    let mut actions = BTreeSet::new();
    let mut caps = BTreeSet::new();
    let mut layout = Vec::new();
    for e in &doc.elements {
        let Some(def) = comp::of(e) else { continue };
        let mut props = match e.targets.get(comp::TARGET) {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        };
        props.remove("component");
        for pd in def.props {
            props.entry(pd.key.to_string()).or_insert_with(|| comp::value_or_default(e, pd));
        }
        props.retain(|k, _| def.props.iter().any(|pd| pd.key == k));
        if def.id == "Glyph" {
            if let Some(c) = glyph_chars.get(&e.id) {
                props.insert("unicode".into(), json!(format!("U+{:04X}", *c as u32)));
            }
        }
        if def.id == "InventorySlot" {
            let item = props.get("item").and_then(|v| v.as_u64()).filter(|n| *n != 0);
            props.insert("item".into(), item.map(|n| json!(component_id(n))).unwrap_or(Value::Null));
            let slot = props.get("slot").and_then(|v| v.as_i64()).unwrap_or(0);
            let interactive = props.get("interactive").and_then(|v| v.as_bool()).unwrap_or(false);
            let action = props.get("action").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let text = |k: &str| props.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let (right, shift, sound) = (text("action_right"), text("action_shift"), text("sound"));
            if interactive {
                // a slot with only a right or shift action does not answer to the left click
                if !action.is_empty() || (right.is_empty() && shift.is_empty()) {
                    caps.insert("click_left");
                }
                for (name, cap) in [(&action, ""), (&right, "click_right"), (&shift, "click_shift")] {
                    if !name.is_empty() {
                        actions.insert(name.clone());
                        if !cap.is_empty() {
                            caps.insert(cap);
                        }
                    }
                }
                if !sound.is_empty() {
                    caps.insert("sound");
                }
            }
            if props.get("allow_place").and_then(|v| v.as_bool()).unwrap_or(false) {
                caps.insert("place_items");
                caps.insert("drag");
            }
            let mut entry = json!({ "slot": slot, "component": component_id(e.id), "type": props.get("slot_type").cloned().unwrap_or(json!("display")), "item": props.get("item").cloned().unwrap_or(Value::Null), "interactive": interactive, "action": if action.is_empty() { Value::Null } else { json!(action) } });
            // the other clicks and the sound are written only when they are used, so older designs export exactly as before
            if interactive {
                if let Some(m) = entry.as_object_mut() {
                    if !right.is_empty() {
                        m.insert("action_right".into(), json!(right));
                    }
                    if !shift.is_empty() {
                        m.insert("action_shift".into(), json!(shift));
                    }
                    if !sound.is_empty() {
                        let pct = |k: &str, d: i64| props.get(k).and_then(|v| v.as_i64()).unwrap_or(d) as f64 / 100.0;
                        m.insert("sound".into(), json!({ "key": sound, "volume": pct("sound_volume", 100), "pitch": pct("sound_pitch", 100) }));
                    }
                }
            }
            layout.push((slot, entry));
        }
        let parent = doc.parent_of(e.id).filter(|pid| doc.get(*pid).is_some_and(|x| comp::marker(x).is_some())).map(component_id);
        components.push(json!({ "id": component_id(e.id), "type": def.id, "name": e.name, "parent": parent, "props": Value::Object(props) }));
    }
    layout.sort_by_key(|(s, _)| *s);
    let inventory = if screen.screen.chest_rows {
        json!({ "type": "chest", "rows": screen.rows, "slots": screen.slot_count() })
    } else {
        json!({ "type": screen.screen.id, "slots": screen.slot_count() })
    };
    // a centred title cannot be placed by the picture: with a background the design's own texts are used instead
    let drops_title = screen.screen.centered && !background.is_null() && !mcprofile::title(doc).is_empty() && vanilla_width(&mcprofile::title(doc)).is_none();
    if drops_title {
        warnings.push(crate::i18n::tf("Minecraft centres the title of this screen and this one has characters whose width is not known (only plain ASCII is supported): the vanilla title is left out and the texts of the design are used", &[]));
    }
    let used: BTreeSet<&str> = components.iter().filter_map(|c| c["type"].as_str()).collect();
    let ir = json!({
        "format": IR_FORMAT,
        "version": IR_VERSION,
        "generator": format!("Lienzo UI {}", crate::updater::CURRENT_VERSION),
        "id": id,
        "title": if drops_title { String::new() } else { mcprofile::title(doc) },
        "profile": { "id": p.id, "version": p.version, "server": p.server, "client": p.client, "renderer": p.renderer },
        "requires": { "components": used, "capabilities": caps, "resource_pack": !resources["pack"].is_null() },
        "inventory": inventory,
        "resources": resources,
        "background": background,
        "components": components,
        "layout": layout.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
        "actions": actions,
    });
    files.insert(0, (format!("{MC_ROOT}/interfaces/{id}.dui.json"), pretty(&ir)));
    Built { ir, files, warnings }
}

pub fn build(doc: &Doc) -> Result<Built, Vec<String>> {
    let blocked = crate::library::blocked_path();
    build_with(doc, |image| Some(crate::library::resolve_image(image)).filter(|p| *p != blocked))
}

/// Writes the design into the server folder at (or above) `project`. Same contract as the other engines: returns the
/// project-relative files and what happened to each; nothing is written with `dry_run`.
pub fn write_minecraft_package_plan(doc: &Doc, project: &Path, dry_run: bool) -> Result<Vec<(String, Change)>, String> {
    let root = find_minecraft_root(project).ok_or("that folder does not look like a Minecraft server (no server.properties)")?;
    if crate::mcdialogdoc::is_dialog(doc) {
        return write_dialog(doc, &root, dry_run);
    }
    // every page of the design is an interface of its own
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut ir_files: Vec<String> = Vec::new();
    let pages = crate::mcpages::materialize(doc);
    let ids: Vec<String> = pages.iter().map(|(id, _)| id.clone()).collect();
    for (i, id) in ids.iter().enumerate() {
        if ids[..i].contains(id) {
            return Err(format!("two pages export as the interface '{id}': rename one of them"));
        }
    }
    for (id, page_doc) in &pages {
        let built = build(page_doc).map_err(|e| if pages.len() > 1 { format!("page '{id}':
{}", e.join("
")) } else { e.join("
") })?;
        for w in &built.warnings {
            eprintln!("[Lienzo UI] {}: {}", id, w);
        }
        ir_files.push(built.files[0].0.clone());
        for (rel, data) in built.files {
            match files.iter().find(|(r, _)| *r == rel) {
                Some((_, old)) if *old == data => {}
                Some(_) => return Err(format!("two pages write different contents to {rel}")),
                None => files.push((rel, data)),
            }
        }
    }
    for ir_rel in &ir_files {
        if let Ok(old) = std::fs::read(root.join(ir_rel)) {
            let ok = serde_json::from_slice::<Value>(&old).ok().is_some_and(|v| v["format"] == IR_FORMAT);
            if !ok {
                return Err(format!("{ir_rel} already exists and is not a DUI-IR document made by Lienzo UI: rename the design or remove that file"));
            }
        }
    }
    write_files(&root, files, dry_run)
}

/// A design with the dialog profile is one YAML file for Dialog Engine.
fn write_dialog(doc: &Doc, root: &Path, dry_run: bool) -> Result<Vec<(String, Change)>, String> {
    let c = crate::mcdialogdoc::compile(doc).map_err(|e| e.iter().map(|i| format!("{}: {}", i.path, i.message)).collect::<Vec<_>>().join("\n"))?;
    for w in &c.warnings {
        eprintln!("[Lienzo UI] {}: {}", w.path, w.message);
    }
    if std::fs::read(root.join(&c.path)).is_ok_and(|old| !old.starts_with(b"# Generated by Lienzo UI")) {
        return Err(format!("{} already exists and was not made by Lienzo UI: change the id of the dialog or remove that file", c.path));
    }
    // the same dialog as plain and as drawn would be two files with one name
    let (ns, id) = c.open_id.split_once(':').unwrap_or(("", ""));
    let other = if crate::mcdialogdoc::is_drawn(doc) { format!("plugins/DialogEngine/dialogs/{ns}/{id}.yml") } else { format!("plugins/DialogEngine/drawn/{ns}/{id}/dialog.yml") };
    if root.join(&other).exists() {
        return Err(format!("{other} already exists with the same name: remove it or change the id of the dialog"));
    }
    write_files(root, vec![(c.path, c.yaml.into_bytes())], dry_run)
}

fn write_files(root: &Path, files: Vec<(String, Vec<u8>)>, dry_run: bool) -> Result<Vec<(String, Change)>, String> {
    let mut plan = Vec::new();
    for (rel, data) in files {
        let p = root.join(&rel);
        let change = match std::fs::read(&p) {
            Ok(o) if o == data => Change::Unchanged,
            Ok(_) => Change::Changed,
            Err(_) => Change::New,
        };
        if !dry_run && change != Change::Unchanged {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {}", d.display(), e))?;
            }
            crate::library::write_atomic(&p, &data).map_err(|e| format!("{}: {}", p.display(), e))?;
        }
        plan.push((rel, change));
    }
    Ok(plan)
}


#[cfg(test)]
pub mod tests_support {
    use crate::components as comp;
    use crate::model::Doc;
    use serde_json::json;

    /// A design with the inventory profile and one Glyph whose picture is `image`.
    pub fn glyph_doc(image: &str) -> Doc {
        let mut d = Doc::empty(176.0, 168.0);
        crate::mcprofile::enable(&mut d, 3);
        let mut g = comp::new_element(comp::find("Glyph").unwrap());
        comp::set(&mut g, "key", json!("coin"));
        comp::set(&mut g, "texture", json!("textures/ui/coin.png"));
        g.image = image.into();
        d.add(g);
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::tests_support::glyph_doc;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lienzo_mc_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn server(name: &str) -> PathBuf {
        let d = tmp(name);
        std::fs::write(d.join("server.properties"), "").unwrap();
        d
    }
    fn shop() -> Doc {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Shop".into();
        mcprofile::add_shop_example(&mut d);
        d
    }
    fn png(dir: &Path, name: &str, color: u8) -> PathBuf {
        let p = dir.join(name);
        image::RgbaImage::from_pixel(8, 8, image::Rgba([color, 10, 10, 255])).save(&p).unwrap();
        p
    }

    #[test]
    fn it_refuses_a_design_without_the_profile() {
        let mut d = Doc::empty(100.0, 100.0);
        d.add(crate::model::Element::new(0, crate::model::Kind::Panel));
        let e = build(&d).err().unwrap();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("profile"), "{e:?}");
        let root = server("noprofile");
        assert!(write_minecraft_package_plan(&d, &root, false).is_err());
        assert!(!root.join("plugins").exists(), "nothing is written");
    }

    #[test]
    fn the_shop_becomes_a_dui_ir_document() {
        let b = build(&shop()).unwrap();
        assert_eq!(b.files[0].0, "plugins/DalytriaUI/interfaces/shop.dui.json");
        // the background panel of the example becomes the background glyph
        let names: Vec<&str> = b.files.iter().map(|f| f.0.as_str()).collect();
        assert!(names.contains(&"plugins/DalytriaUI/resourcepacks/shop/assets/dalytria/font/bg_shop.json"), "{names:?}");
        assert!(names.contains(&"plugins/DalytriaUI/resourcepacks/shop.zip"));
        let tex = &b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_shop_0_0.png")).unwrap().1;
        let img = image::load_from_memory(tex).unwrap();
        assert_eq!((img.width(), img.height()), (176, 168));
        assert_eq!(b.ir["background"]["font"], "dalytria:bg_shop");
        assert_eq!(b.ir["background"]["width"], 176);
        let ir = &b.ir;
        assert_eq!((ir["format"].as_str(), ir["version"].as_u64()), (Some("dui-ir"), Some(1)));
        assert_eq!(ir["profile"], json!({"id": "minecraft.inventory", "version": "1.20.1", "server": "paper", "client": "vanilla", "renderer": "inventory"}));
        assert_eq!(ir["inventory"], json!({"type": "chest", "rows": 3, "slots": 27}));
        assert_eq!(ir["title"], "Shop", "the real title is drawn by Minecraft");
        assert_eq!(ir["requires"]["resource_pack"], true);
        assert_eq!(ir["requires"]["components"], json!(["InventorySlot", "Item"]));
        assert_eq!(ir["requires"]["capabilities"], json!(["click_left"]));
        assert_eq!(ir["actions"], json!(["shop.buy:apple", "shop.buy:arrows", "shop.buy:sword", "shop.next", "shop.prev"]));
        let layout = ir["layout"].as_array().unwrap();
        assert_eq!(layout.iter().map(|l| l["slot"].as_i64().unwrap()).collect::<Vec<_>>(), vec![11, 13, 15, 18, 26], "sorted by slot");
        // each slot points at an Item component of the document
        let ids: Vec<&str> = ir["components"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
        for l in layout {
            assert!(ids.contains(&l["item"].as_str().unwrap()), "{l}");
        }
        // the runtime never sees the editor's internals
        let text = ir.to_string();
        for internal in ["\"fill\"", "\"stroke\"", "\"targets\"", "\"x\":", "\"on_click\"", "\"kind\""] {
            assert!(!text.contains(internal), "{internal} leaked into the IR");
        }
        // every property of the registry is present with its value
        let item = ir["components"].as_array().unwrap().iter().find(|c| c["type"] == "Item").unwrap();
        for pd in comp::find("Item").unwrap().props {
            assert!(item["props"].get(pd.key).is_some(), "{}", pd.key);
        }
    }

    #[test]
    fn every_error_is_reported_and_nothing_is_written() {
        let mut d = shop();
        // slot out of range, unknown component, bad action and a texture outside textures/
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        comp::set(&mut s, "slot", json!(40));
        d.add(s);
        let mut x = crate::model::Element::new(0, crate::model::Kind::Panel);
        x.targets.insert("minecraft".into(), json!({"component": "Hologram"}));
        d.add(x);
        let mut a = comp::new_element(comp::find("InventorySlot").unwrap());
        comp::set(&mut a, "slot", json!(3));
        comp::set(&mut a, "action", json!("rm -rf /"));
        d.add(a);
        let errs = build(&d).err().unwrap();
        let all = errs.join("\n");
        assert!(all.contains("Slot 40 does not exist") && all.contains("Hologram") && all.contains("never code"), "{all}");
        let root = server("errors");
        let e = write_minecraft_package_plan(&d, &root, false).unwrap_err();
        assert!(e.contains("Hologram") && e.contains("Slot 40"), "{e}");
        assert!(!root.join("plugins").exists());
    }

    #[test]
    fn dry_run_and_rewrite_follow_the_other_engines() {
        let root = server("plan");
        let d = shop();
        let dry = write_minecraft_package_plan(&d, &root, true).unwrap();
        assert_eq!(dry[0], ("plugins/DalytriaUI/interfaces/shop.dui.json".to_string(), Change::New));
        assert!(dry.iter().all(|(_, c)| *c == Change::New));
        assert!(!root.join("plugins").exists(), "dry run writes nothing");
        write_minecraft_package_plan(&d, &root, false).unwrap();
        assert!(root.join("plugins/DalytriaUI/interfaces/shop.dui.json").is_file());
        assert_eq!(write_minecraft_package_plan(&d, &root, false).unwrap()[0].1, Change::Unchanged);
        let mut d2 = d.clone();
        mcprofile::enable(&mut d2, 4);
        assert_eq!(write_minecraft_package_plan(&d2, &root, true).unwrap()[0].1, Change::Changed);
        // a file that is not ours is never overwritten
        std::fs::write(root.join("plugins/DalytriaUI/interfaces/shop.dui.json"), "{\"other\":1}").unwrap();
        assert!(write_minecraft_package_plan(&d, &root, false).unwrap_err().contains("not a DUI-IR"));
        assert_eq!(std::fs::read_to_string(root.join("plugins/DalytriaUI/interfaces/shop.dui.json")).unwrap(), "{\"other\":1}");
    }

    #[test]
    fn plain_shapes_become_the_background_glyph_and_nothing_else_does() {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Plain".into();
        mcprofile::enable(&mut d, 3);
        let b = build(&d).unwrap();
        assert_eq!(b.files.len(), 1, "no decoration, no pack");
        assert!(b.ir["background"].is_null());
        let mut red = crate::model::Element::new(0, crate::model::Kind::Panel);
        (red.x, red.y, red.w, red.h) = (0.0, 0.0, 50.0, 50.0);
        red.fill = [200, 0, 0, 255];
        red.stroke_w = 0.0;
        d.add(red);
        let b = build(&d).unwrap();
        let tex = b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_plain_0_0.png")).unwrap();
        let img = image::load_from_memory(&tex.1).unwrap().to_rgba8();
        assert_eq!(img.get_pixel(25, 25).0, [200, 0, 0, 255]);
        assert_eq!(img.get_pixel(120, 150).0[3], 255, "the player's inventory is repainted");
        let font = b.files.iter().find(|f| f.0.ends_with("font/bg_plain.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        assert_eq!(v["providers"][0]["ascent"], 13);
        let moves: Vec<i64> = v["providers"][1]["advances"].as_object().unwrap().values().map(|x| x.as_i64().unwrap()).collect();
        assert!(moves.contains(&-8) && moves.contains(&-169), "{moves:?}: back to the left edge, then to the title origin");
        assert_eq!(b.files, build(&d).unwrap().files, "same design, same bytes");
    }

    #[test]
    fn texts_are_painted_into_the_background_but_the_title_reference_is_not() {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Texts".into();
        mcprofile::enable(&mut d, 3);
        assert_eq!(build(&d).unwrap().ir["title"], "", "no title was set");
        d.targets.get_mut("minecraft").unwrap().as_object_mut().unwrap().insert("title".into(), json!("Vanilla"));
        assert_eq!(build(&d).unwrap().ir["title"], "Vanilla");
        let mut t = crate::model::Element::new(0, crate::model::Kind::Text);
        t.text = "HHHH".into();
        (t.x, t.y, t.w, t.h) = (20.0, 100.0, 120.0, 40.0);
        t.font_size = 30.0;
        t.text_color = [255, 255, 255, 255];
        t.align = 0;
        d.add(t);
        let b = build(&d).unwrap();
        assert_eq!(b.ir["title"], "Vanilla", "the vanilla title stays");
        assert_eq!(b.ir["background"]["texts"], 1);
        // a text that repeats the title is only a reference: it is not painted
        let mut r = crate::model::Element::new(0, crate::model::Kind::Text);
        r.text = "Vanilla".into();
        (r.x, r.y, r.w, r.h) = (20.0, 20.0, 120.0, 40.0);
        r.font_size = 30.0;
        r.text_color = [255, 0, 0, 255];
        d.add(r);
        assert_eq!(build(&d).unwrap().ir["background"]["texts"], 1, "the reference text adds nothing");
        let tex = b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_texts_0_0.png")).unwrap();
        let img = image::load_from_memory(&tex.1).unwrap().to_rgba8();
        let lit = img.enumerate_pixels().filter(|(x, y, p)| *x >= 20 && *x < 140 && *y >= 100 && *y < 140 && p.0[3] > 0 && p.0[0] > 200 && p.0[1] > 200).count();
        assert!(lit > 40, "the letters are drawn where the element is: {lit}");
    }

    #[test]
    fn the_background_can_reach_outside_the_inventory() {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Wide".into();
        mcprofile::enable(&mut d, 3);
        let mut left = crate::model::Element::new(0, crate::model::Kind::Panel);
        (left.x, left.y, left.w, left.h) = (-40.0, -10.0, 30.0, 30.0);
        left.fill = [0, 200, 0, 255];
        left.radius = 0.0;
        left.stroke_w = 0.0;
        d.add(left);
        let b = build(&d).unwrap();
        let tex = b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_wide_0_0.png")).unwrap();
        let img = image::load_from_memory(&tex.1).unwrap().to_rgba8();
        assert_eq!((img.width(), img.height()), (216, 178), "176 + 40 wide, 168 + 10 tall");
        assert_eq!(img.get_pixel(5, 5).0, [0, 200, 0, 255], "the panel sits at the corner of the picture");
        assert_eq!(img.get_pixel(40 + 8 + 2, 10 + 18 + 8).0[3], 255, "the container keeps its place, shifted by the margin");
        let font = b.files.iter().find(|f| f.0.ends_with("font/bg_wide.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        assert_eq!(v["providers"][0]["ascent"], 23, "13 + 10");
        let moves: Vec<i64> = v["providers"][1]["advances"].as_object().unwrap().values().map(|x| x.as_i64().unwrap()).collect();
        assert!(moves.contains(&-48), "{moves:?}: start 40 px left of the container");
        assert_eq!(b.ir["background"]["origin"], json!([-40, -10]));
    }

    #[test]
    fn a_picture_larger_than_256_is_cut_into_tiles() {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Big".into();
        mcprofile::enable(&mut d, 3);
        let mut wide = crate::model::Element::new(0, crate::model::Kind::Panel);
        (wide.x, wide.y, wide.w, wide.h) = (-100.0, -50.0, 400.0, 300.0);
        wide.fill = [10, 20, 30, 255];
        wide.radius = 0.0;
        wide.stroke_w = 0.0;
        d.add(wide);
        let b = build(&d).unwrap();
        // 176 + 100 + 124 = 400 wide, 168 + 50 + 82 = 300 tall: 2 columns x 2 rows
        for f in ["bg_big_0_0.png", "bg_big_0_1.png", "bg_big_1_0.png", "bg_big_1_1.png"] {
            let t = b.files.iter().find(|x| x.0.ends_with(f)).unwrap_or_else(|| panic!("{f} is missing"));
            let img = image::load_from_memory(&t.1).unwrap();
            assert!(img.width() <= 256 && img.height() <= 256, "{f}: {}x{}", img.width(), img.height());
        }
        let font = b.files.iter().find(|f| f.0.ends_with("font/bg_big.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        let providers = v["providers"].as_array().unwrap();
        assert_eq!(providers.len(), 5, "four tiles and the spaces");
        for t in &providers[..4] {
            assert!(t["ascent"].as_i64().unwrap() <= t["height"].as_i64().unwrap(), "ascent must not exceed height: {t}");
        }
        // the first row starts at the top (13 - (-50)), the second 256 px lower
        assert_eq!(providers[0]["ascent"], 63);
        assert_eq!(providers[2]["ascent"], 63 - 256);
        assert_eq!(b.ir["background"]["width"], 400);
        let seq = b.ir["background"]["sequence"].as_str().unwrap();
        assert_eq!(seq.chars().filter(|c| (0xE000..0xF000).contains(&(*c as u32))).count(), 4);
    }

    #[test]
    fn the_stacking_order_decides_whether_a_picture_covers_the_cells() {
        let cover = || {
            let mut e = crate::model::Element::new(0, crate::model::Kind::Panel);
            (e.x, e.y, e.w, e.h) = (0.0, 0.0, 176.0, 168.0);
            e.fill = [0, 200, 0, 255];
            e.radius = 0.0;
            e.stroke_w = 0.0;
            e
        };
        let pixel = |d: &Doc| {
            let b = build(d).unwrap();
            let t = b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_order_0_0.png")).unwrap();
            // slot 0 of the chest: x 8..24, y 18..34
            image::load_from_memory(&t.1).unwrap().to_rgba8().get_pixel(14, 24).0
        };
        // above the slot components: the picture covers the cells
        let mut over = Doc::empty(10.0, 10.0);
        over.title = "Order".into();
        mcprofile::add_shop_example(&mut over);
        over.add(cover());
        assert_eq!(pixel(&over), [0, 200, 0, 255]);
        // below them: the cells are painted over the picture
        let mut under = Doc::empty(10.0, 10.0);
        under.title = "Order".into();
        under.add(cover());
        mcprofile::add_shop_example(&mut under);
        assert_eq!(pixel(&under), [139, 139, 139, 255]);
        assert_eq!(mcprofile::cells_level(&under), 2, "after the background and the cover");
    }

    fn screen_doc(screen: &str, title: &str) -> Doc {
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "Screen".into();
        mcprofile::enable(&mut d, 3);
        mcprofile::set_screen(&mut d, screen);
        d.targets.get_mut("minecraft").unwrap().as_object_mut().unwrap().insert("title".into(), json!(title));
        let mut bg = crate::model::Element::new(0, crate::model::Kind::Panel);
        (bg.x, bg.y, bg.w, bg.h) = (0.0, 0.0, 176.0, mcprofile::screen_by_id(screen).unwrap().height);
        bg.fill = [90, 90, 200, 255];
        bg.radius = 0.0;
        bg.stroke_w = 0.0;
        d.add(bg);
        d
    }

    #[test]
    fn other_screens_export_their_own_inventory_type_and_size() {
        for s in mcprofile::SCREENS.iter().filter(|s| !s.chest_rows) {
            let b = build(&screen_doc(s.id, "T")).unwrap_or_else(|e| panic!("{}: {e:?}", s.id));
            assert_eq!(b.ir["inventory"], json!({"type": s.id, "slots": s.slots.len()}), "{}", s.id);
            let tex = b.files.iter().find(|f| f.0.ends_with("textures/ui/bg_screen_0_0.png")).unwrap();
            let img = image::load_from_memory(&tex.1).unwrap();
            assert_eq!((img.width() as f32, img.height() as f32), (s.width, s.height), "{}: the picture covers the whole screen", s.id);
        }
    }

    #[test]
    fn a_title_that_starts_on_the_left_keeps_its_vanilla_text() {
        let b = build(&screen_doc("anvil", "Repair")).unwrap();
        assert_eq!(b.ir["title"], "Repair");
        let font = b.files.iter().find(|f| f.0.ends_with("font/bg_screen.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        assert_eq!(v["providers"][0]["ascent"], 13, "the anvil title is at y = 6");
        let moves: Vec<i64> = v["providers"][1]["advances"].as_object().unwrap().values().map(|x| x.as_i64().unwrap()).collect();
        assert!(moves.contains(&-60), "{moves:?}: the picture starts at the left edge, the title begins at x = 60");
        let e = build(&screen_doc("enchanting", "Enchant")).unwrap();
        let font = e.files.iter().find(|f| f.0.ends_with("font/bg_screen.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        assert_eq!(v["providers"][0]["ascent"], 12, "the enchanting title is at y = 5");
    }

    #[test]
    fn a_centred_title_keeps_its_vanilla_text_and_the_picture_follows_it() {
        // "Smelter": S(6) m(6) e(6) l(3) t(4) e(6) r(6) = 37 px -> the vanilla title starts at (176 - 37) / 2 = 69
        assert_eq!(vanilla_width("Smelter"), Some(37));
        let b = build(&screen_doc("furnace", "Smelter")).unwrap();
        assert_eq!(b.ir["title"], "Smelter", "the vanilla title stays");
        let font = b.files.iter().find(|f| f.0.ends_with("font/bg_screen.json")).unwrap();
        let v: Value = serde_json::from_slice(&font.1).unwrap();
        let moves: Vec<i64> = v["providers"][1]["advances"].as_object().unwrap().values().map(|x| x.as_i64().unwrap()).collect();
        assert!(moves.contains(&-69), "{moves:?}: the picture starts at the left edge, 69 px before the title");
        // a title with characters of unknown width cannot be followed
        let odd = build(&screen_doc("furnace", "Fundici\u{f3}n")).unwrap();
        assert_eq!(odd.ir["title"], "");
        assert!(odd.warnings.iter().any(|w| w.contains("centres the title")), "{:?}", odd.warnings);
        assert_eq!(vanilla_width("Fundici\u{f3}n"), None);
        // without a picture the vanilla text stays
        let mut plain = Doc::empty(10.0, 10.0);
        plain.title = "Plain".into();
        mcprofile::enable(&mut plain, 3);
        mcprofile::set_screen(&mut plain, "furnace");
        plain.targets.get_mut("minecraft").unwrap().as_object_mut().unwrap().insert("title".into(), json!("Smelter"));
        assert_eq!(build(&plain).unwrap().ir["title"], "Smelter");
    }

    #[test]
    fn it_is_reproducible_and_ignores_unrelated_targets() {
        let a = build(&shop()).unwrap();
        let b = build(&shop()).unwrap();
        assert_eq!(a.files, b.files);
        let mut d = shop();
        d.targets.insert("unity".into(), json!({"x": 1}));
        d.elements[0].targets.insert("godot".into(), json!({"y": [1, 2]}));
        assert_eq!(build(&d).unwrap().files, a.files);
    }

    #[test]
    fn the_server_folder_is_detected() {
        let root = server("detect");
        std::fs::create_dir_all(root.join("plugins/DalytriaUI")).unwrap();
        assert_eq!(super::super::engine::detect(&root.join("plugins/DalytriaUI")), Some((super::super::engine::Engine::Minecraft, root.clone())));
        assert_eq!(super::super::engine::Engine::from_key("Paper"), Some(super::super::engine::Engine::Minecraft));
        let plan = super::super::engine::write_package_plan(&shop(), &root, None, false).unwrap();
        assert_eq!(plan.0, super::super::engine::Engine::Minecraft);
        assert!(root.join(MC_ROOT).join("interfaces/shop.dui.json").is_file());
    }

    #[test]
    fn glyphs_produce_a_reproducible_resource_pack() {
        let dir = tmp("glyph");
        let p = png(&dir, "coin.png", 200);
        let mut d = glyph_doc("coin.png");
        let mut g2 = comp::new_element(comp::find("Glyph").unwrap());
        comp::set(&mut g2, "key", json!("gem"));
        comp::set(&mut g2, "texture", json!("textures/ui/gem.png"));
        comp::set(&mut g2, "ascent", json!(7));
        g2.image = "coin.png".into();
        d.add(g2);
        d.title = "Glyphs".into();
        let b = build_with(&d, |_| Some(p.clone())).unwrap_or_else(|e| panic!("{e:?}"));
        let names: Vec<&str> = b.files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names[0], "plugins/DalytriaUI/interfaces/glyphs.dui.json");
        for want in ["pack.mcmeta", "assets/dalytria/font/glyphs.json", "assets/dalytria/textures/ui/coin.png", "assets/dalytria/textures/ui/gem.png"] {
            assert!(names.contains(&format!("{MC_ROOT}/resourcepacks/glyphs/{want}").as_str()), "{want} missing in {names:?}");
        }
        assert!(names.contains(&format!("{MC_ROOT}/resourcepacks/glyphs.zip").as_str()));
        let get = |n: &str| &b.files.iter().find(|(f, _)| f.ends_with(n)).unwrap().1;
        let mcmeta: Value = serde_json::from_slice(get("pack.mcmeta")).unwrap();
        assert_eq!(mcmeta["pack"]["pack_format"], 15);
        let font: Value = serde_json::from_slice(get("font/glyphs.json")).unwrap();
        let prov = font["providers"].as_array().unwrap();
        assert_eq!(prov.len(), 2);
        assert_eq!((prov[0]["type"].as_str(), prov[0]["file"].as_str(), prov[0]["chars"][0].as_str()), (Some("bitmap"), Some("dalytria:ui/coin.png"), Some("\u{E000}")));
        assert_eq!((prov[1]["ascent"].as_i64(), prov[1]["chars"][0].as_str()), (Some(7), Some("\u{E001}")));
        // the zip: its hash is in the IR, and it holds the same files
        let zip = get("glyphs.zip");
        assert_eq!(b.ir["resources"]["pack"]["sha256"], sha256_hex(zip));
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip.clone())).unwrap();
        let mut inside: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect();
        let sorted = { let mut s = inside.clone(); s.sort(); s };
        assert_eq!(inside, sorted, "entries are sorted");
        inside.sort();
        assert_eq!(inside, vec!["assets/dalytria/font/glyphs.json", "assets/dalytria/textures/ui/coin.png", "assets/dalytria/textures/ui/gem.png", "pack.mcmeta"]);
        assert_eq!(b.ir["requires"]["resource_pack"], true);
        assert_eq!(b.ir["components"][0]["props"]["unicode"], "U+E000");
        // reproducible
        let again = build_with(&d, |_| Some(p.clone())).unwrap();
        assert_eq!(again.files, b.files);
        // and a different picture changes the hash
        let p2 = png(&dir, "other.png", 99);
        assert_ne!(build_with(&d, |_| Some(p2.clone())).unwrap().ir["resources"]["pack"]["sha256"], b.ir["resources"]["pack"]["sha256"]);
    }

    #[test]
    fn glyph_problems_are_errors() {
        let dir = tmp("glyph_err");
        let p = png(&dir, "coin.png", 1);
        // no picture
        let d = glyph_doc("");
        assert!(build_with(&d, |_| Some(p.clone())).err().unwrap().join("\n").contains("no picture"));
        // texture outside textures/
        let mut d = glyph_doc("coin.png");
        comp::set(&mut d.elements[0], "texture", json!("fonts/coin.png"));
        assert!(build_with(&d, |_| Some(p.clone())).err().unwrap().join("\n").contains("textures/"));
        // two glyphs with the same character in one font
        let mut d = glyph_doc("coin.png");
        comp::set(&mut d.elements[0], "unicode", json!("U+E010"));
        let mut g = d.elements[0].clone();
        g.name = "Second".into();
        comp::set(&mut g, "key", json!("other"));
        comp::set(&mut g, "texture", json!("textures/ui/other.png"));
        d.add(g);
        assert!(build_with(&d, |_| Some(p.clone())).err().unwrap().join("\n").contains("used by another Glyph"));
        // same texture path with different pictures
        let mut d = glyph_doc("coin.png");
        let mut g = d.elements[0].clone();
        comp::set(&mut g, "key", json!("twin"));
        g.image = "other.png".into();
        d.add(g);
        let p2 = png(&dir, "other.png", 77);
        let (pa, pb) = (p.clone(), p2.clone());
        let r = build_with(&d, move |i| Some(if i == "coin.png" { pa.clone() } else { pb.clone() }));
        assert!(r.err().unwrap().join("\n").contains("different pictures"));
    }

    #[test]
    fn warnings_do_not_block_the_export() {
        let b = build(&shop()).unwrap();
        // the background and the title text are painted into one picture: it is said, not hidden
        assert!(b.warnings.iter().any(|w| w.contains("background picture")), "{:?}", b.warnings);
        let mut d = shop();
        d.add(crate::model::Element::new(0, crate::model::Kind::Slider));
        let b = build(&d).unwrap();
        assert!(b.warnings.iter().any(|w| w.contains("not Minecraft components")), "{:?}", b.warnings);
    }
}
