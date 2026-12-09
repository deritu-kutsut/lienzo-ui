//! The Minecraft font for the editor and Try it.
//!
//! The font is Mojang's: Lienzo UI does not ship it. It comes with the textures a person loads from their own game
//! (`mcicons`), with the same rule: only to draw the editor and Try it, never written into a design or an export.
//! Without it, or for a character its bitmaps do not have, the text is drawn with the font of the app.

use eframe::egui::{self, Color32, Pos2, Rect};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// The files of a client jar that make the Latin, Greek and Cyrillic letters, and the name each one is kept under.
pub const JAR_FILES: [(&str, &str); 4] = [
    ("assets/minecraft/font/include/default.json", "font/default.json"),
    ("assets/minecraft/textures/font/ascii.png", "font/ascii.png"),
    ("assets/minecraft/textures/font/accented.png", "font/accented.png"),
    ("assets/minecraft/textures/font/nonlatin_european.png", "font/nonlatin_european.png"),
];

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    page: usize,
    uv: Rect,
    /// Size on screen and distance from the top of the line, in GUI pixels.
    w: f32,
    h: f32,
    top: f32,
    pub advance: f32,
}

pub struct Font {
    pages: Vec<egui::ColorImage>,
    glyphs: HashMap<char, Glyph>,
}

/// Reads the font kept in `dir/font`. `None` when it is not there or is damaged.
pub fn read(dir: &Path) -> Option<Font> {
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("font/default.json")).ok()?).ok()?;
    let mut font = Font { pages: Vec::new(), glyphs: HashMap::new() };
    for provider in json.get("providers")?.as_array()? {
        if provider.get("type").and_then(|t| t.as_str()) != Some("bitmap") {
            continue;
        }
        let Some(file) = provider.get("file").and_then(|f| f.as_str()).and_then(|f| f.rsplit('/').next()) else { continue };
        // only the files that were kept: the name never becomes a path outside the folder
        if !JAR_FILES.iter().any(|(_, kept)| *kept == format!("font/{file}")) {
            continue;
        }
        let Some(img) = std::fs::read(dir.join("font").join(file)).ok().and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8()) else { continue };
        let rows: Vec<Vec<char>> = provider.get("chars").and_then(|c| c.as_array()).into_iter().flatten().filter_map(|r| r.as_str()).map(|r| r.chars().collect()).collect();
        let columns = rows.first().map_or(0, Vec::len);
        if columns == 0 || img.width() > 2048 || img.height() > 2048 {
            continue;
        }
        let (cw, ch) = (img.width() / columns as u32, img.height() / rows.len() as u32);
        if cw == 0 || ch == 0 {
            continue;
        }
        let height = provider.get("height").and_then(|v| v.as_f64()).unwrap_or(8.0) as f32;
        let ascent = provider.get("ascent").and_then(|v| v.as_f64()).unwrap_or(7.0) as f32;
        let scale = height / ch as f32;
        let page = font.pages.len();
        for (row, chars) in rows.iter().enumerate() {
            for (col, &c) in chars.iter().take(columns).enumerate() {
                if c == '\0' || c == ' ' {
                    continue;
                }
                let (x0, y0) = (col as u32 * cw, row as u32 * ch);
                // a letter is as wide as its last painted column
                let Some(used) = (0..cw).rev().find(|&x| (0..ch).any(|y| img.get_pixel(x0 + x, y0 + y).0[3] > 0)).map(|x| x + 1) else { continue };
                let (iw, ih) = (img.width() as f32, img.height() as f32);
                let uv = Rect::from_min_max(Pos2::new(x0 as f32 / iw, y0 as f32 / ih), Pos2::new((x0 + used) as f32 / iw, (y0 + ch) as f32 / ih));
                font.glyphs.entry(c).or_insert(Glyph { page, uv, w: used as f32 * scale, h: height, top: 7.0 - ascent, advance: (used as f32 * scale).round() + 1.0 });
            }
        }
        font.pages.push(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()));
    }
    (!font.glyphs.is_empty()).then_some(font)
}

impl Font {
    /// Width of a line in GUI pixels, or `None` when a character is not in the font.
    pub fn width(&self, text: &str) -> Option<f32> {
        text.chars().map(|c| if c == ' ' { Some(4.0) } else { self.glyphs.get(&c).map(|g| g.advance) }).sum()
    }
}

type Loaded = Option<(Arc<Font>, Vec<egui::TextureHandle>)>;

/// The loaded font with its textures, read once per load of the textures.
fn loaded(ctx: &egui::Context) -> Loaded {
    let id = egui::Id::new(("minecraft_font", crate::mcicons::generation()));
    if let Some(hit) = ctx.data(|d| d.get_temp::<Loaded>(id)) {
        return hit;
    }
    let font = crate::mcicons::active().and_then(|v| read(&crate::mcicons::cache_dir().join(v))).map(|f| {
        let textures = f.pages.iter().enumerate().map(|(i, img)| ctx.load_texture(format!("minecraft_font_{i}"), img.clone(), egui::TextureOptions::NEAREST)).collect();
        (Arc::new(f), textures)
    });
    ctx.data_mut(|d| d.insert_temp(id, font.clone()));
    font
}

/// Width on screen of a line in the Minecraft font (`px` = screen points per GUI pixel).
pub fn width(ctx: &egui::Context, text: &str, px: f32) -> Option<f32> {
    loaded(ctx)?.0.width(text).map(|w| w * px)
}

/// Paints a line of coloured pieces in the Minecraft font, its top left corner at `at`. `false` when it cannot (no
/// font loaded or a character is missing), and then nothing is painted.
pub fn paint(p: &egui::Painter, at: Pos2, spans: &[(String, Color32)], px: f32, shadow: bool) -> bool {
    let Some((font, textures)) = loaded(p.ctx()) else { return false };
    if spans.iter().any(|(s, _)| font.width(s).is_none()) {
        return false;
    }
    // the shadow of the game is the same text, a quarter as bright, one pixel down and right
    for pass in [true, false] {
        if pass && !shadow {
            continue;
        }
        let mut meshes: Vec<egui::Mesh> = textures.iter().map(|t| egui::Mesh::with_texture(t.id())).collect();
        let mut x = at.x + if pass { px } else { 0.0 };
        let y = at.y + if pass { px } else { 0.0 };
        for (text, colour) in spans {
            let colour = if pass { Color32::from_rgb(colour.r() / 4, colour.g() / 4, colour.b() / 4) } else { *colour };
            for c in text.chars() {
                match font.glyphs.get(&c) {
                    Some(g) => {
                        meshes[g.page].add_rect_with_uv(Rect::from_min_size(Pos2::new(x, y + g.top * px), egui::vec2(g.w, g.h) * px), g.uv, colour);
                        x += g.advance * px;
                    }
                    None => x += 4.0 * px,
                }
            }
        }
        for m in meshes.into_iter().filter(|m| !m.is_empty()) {
            p.add(egui::Shape::mesh(m));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_as_wide_as_what_it_paints() {
        let dir = std::env::temp_dir().join(format!("lienzo-font-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("font")).unwrap();
        // two cells of 8 x 8: 'i' paints one column, 'm' five
        let mut img = image::RgbaImage::new(16, 8);
        img.put_pixel(0, 0, image::Rgba([255, 255, 255, 255]));
        img.put_pixel(8 + 4, 3, image::Rgba([255, 255, 255, 255]));
        img.save(dir.join("font/ascii.png")).unwrap();
        std::fs::write(dir.join("font/default.json"), r#"{"providers":[{"type":"bitmap","file":"minecraft:font/ascii.png","ascent":7,"chars":["im"]},{"type":"bitmap","file":"minecraft:font/../../x.png","chars":["z"]}]}"#).unwrap();
        let font = read(&dir).unwrap();
        assert_eq!(font.width("im i"), Some(2.0 + 6.0 + 4.0 + 2.0));
        assert_eq!(font.width("iz"), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
