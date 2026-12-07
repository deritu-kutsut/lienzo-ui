//! Ready-made pieces with the look of the game, for the Minecraft palette.
//!
//! A piece is an ordinary element (Panel or Text) with vanilla colours plus a marker in `targets.minecraft.piece`
//! (not `component`: it is not a component of the inventory, it is decoration). Panels and texts are background
//! kinds (`mcprofile::is_background_kind`), so the exporter bakes them into the background picture of the
//! interface and nothing in DUI-IR changes. A piece that must react to a click is an `InventorySlot` component, see
//! `components.rs`: a resource pack cannot make a drawn button clickable by itself.
//!
//! The canvas of an inventory is in game pixels (slots are 16 x 16, a chest is 176 wide), so one game pixel is one design pixel.

use crate::model::{Element, Kind};
use serde_json::{json, Map, Value};

/// Key of the piece id inside `targets.minecraft`.
const MARKER: &str = "piece";
/// Design pixels per game pixel: the canvas of an inventory is in game pixels (a chest is 176 wide, a slot 16).
pub const SCALE: f32 = 1.0;

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const DARK_TEXT: [u8; 4] = [64, 64, 64, 255];

struct Piece {
    id: &'static str,
    /// English label (translated when shown).
    label: &'static str,
    build: fn() -> Element,
}

fn boxed(name: &str, w: f32, h: f32) -> Element {
    let mut e = Element::new(0, Kind::Panel);
    e.name = name.into();
    e.w = w;
    e.h = h;
    e.radius = 0.0;
    e
}

fn button(name: &str, w: f32, text: &str) -> Element {
    let mut e = boxed(name, w, 20.0 * SCALE);
    e.fill = [112, 112, 112, 255];
    e.stroke = BLACK;
    e.stroke_w = SCALE;
    e.text = text.into();
    e.font_size = 8.0 * SCALE;
    e.text_color = WHITE;
    e.align = 1;
    e.valign = 1;
    e.shadow.on = true;
    e.shadow.color = [62, 62, 62, 255];
    e.shadow.offset = [SCALE, -SCALE];
    raised(&mut e);
    e
}

fn words(name: &str, text: &str, color: [u8; 4], w: f32) -> Element {
    let mut e = Element::new(0, Kind::Text);
    e.name = name.into();
    e.text = text.into();
    e.w = w;
    e.h = 12.0 * SCALE;
    e.font_size = 8.0 * SCALE;
    e.text_color = color;
    e.align = 0;
    e.valign = 1;
    e
}

fn shadowed() -> Element {
    let mut e = words("Shadowed text", "Shadowed text", WHITE, 160.0 * SCALE / 2.0);
    e.shadow.on = true;
    e.shadow.color = [62, 62, 62, 255];
    e.shadow.offset = [SCALE, -SCALE];
    e
}

fn panel() -> Element {
    let mut e = boxed("Panel", 100.0 * SCALE, 60.0 * SCALE);
    e.fill = [198, 198, 198, 255];
    e.stroke = [85, 85, 85, 255];
    e.stroke_w = SCALE;
    raised(&mut e);
    e
}

fn well() -> Element {
    let mut e = boxed("Well", 72.0 * SCALE, 36.0 * SCALE);
    e.fill = [139, 139, 139, 255];
    e.stroke = [55, 55, 55, 255];
    e.stroke_w = SCALE;
    sunken(&mut e);
    e
}

fn progress() -> Element {
    let mut e = boxed("Progress bar", 100.0 * SCALE, 10.0 * SCALE);
    e.fill = [55, 55, 55, 255];
    e.stroke = BLACK;
    e.stroke_w = SCALE;
    set_progress(&mut e, 60);
    e
}

fn divider() -> Element {
    let mut e = boxed("Divider", 100.0 * SCALE, SCALE);
    e.fill = [55, 55, 55, 255];
    e.stroke_w = 0.0;
    e
}

fn tick_box() -> Element {
    let mut e = boxed("Tick box", 20.0 * SCALE, 20.0 * SCALE);
    e.fill = BLACK;
    e.stroke = [160, 160, 160, 255];
    e.stroke_w = SCALE;
    sunken(&mut e);
    e
}

fn card() -> Element {
    let mut e = boxed("Card", 120.0 * SCALE, 80.0 * SCALE);
    e.fill = [60, 60, 60, 255];
    e.stroke = [130, 130, 130, 255];
    e.stroke_w = SCALE;
    raised(&mut e);
    e
}

/// A container that places its children itself (uGUI layout group): rows, columns and grids in game pixels.
fn container(name: &str, w: f32, h: f32, mode: crate::model::LayoutMode, align: u8) -> Element {
    let mut e = Element::new(0, Kind::Empty);
    e.name = name.into();
    e.w = w;
    e.h = h;
    e.layout.mode = mode;
    e.layout.align = align;
    e.layout.padding = [4.0 * SCALE; 4];
    e.layout.spacing = [4.0 * SCALE, 4.0 * SCALE];
    e
}

fn row() -> Element {
    container("Row", 160.0 * SCALE, 28.0 * SCALE, crate::model::LayoutMode::Horizontal, 3)
}

fn column() -> Element {
    let mut e = container("Column", 100.0 * SCALE, 100.0 * SCALE, crate::model::LayoutMode::Vertical, 1);
    // children share the width: a column of buttons fills it
    e.layout.expand_w = true;
    e
}

fn grid() -> Element {
    let mut e = container("Grid", 90.0 * SCALE, 54.0 * SCALE, crate::model::LayoutMode::Grid, 0);
    e.layout.cell = [16.0 * SCALE, 16.0 * SCALE];
    e.layout.spacing = [2.0 * SCALE, 2.0 * SCALE];
    e
}

fn two_columns() -> Element {
    let mut e = container("Two columns", 160.0 * SCALE, 80.0 * SCALE, crate::model::LayoutMode::Grid, 0);
    // 4 + 74 + 4 + 74 + 4 = 160: exactly two cells per row
    e.layout.cell = [74.0 * SCALE, 16.0 * SCALE];
    e
}

static PIECES: &[Piece] = &[
    Piece { id: "button", label: "MC button", build: || button("Button", 100.0 * SCALE, "Button") },
    Piece { id: "wide_button", label: "MC wide button", build: || button("Wide button", 160.0 * SCALE, "Button") },
    Piece { id: "small_button", label: "MC small button", build: || button("Small button", 60.0 * SCALE, "OK") },
    Piece { id: "icon_button", label: "MC icon button", build: || { let mut e = button("Icon button", 20.0 * SCALE, ""); e.w = 20.0 * SCALE; e } },
    Piece { id: "title", label: "MC title", build: || words("Title", "Title", DARK_TEXT, 120.0 * SCALE) },
    Piece { id: "label", label: "MC label", build: || words("Label", "Label", DARK_TEXT, 80.0 * SCALE) },
    Piece { id: "shadowed_text", label: "MC shadowed text", build: shadowed },
    Piece { id: "hint", label: "MC hint", build: || words("Hint", "Hint", [160, 160, 160, 255], 80.0 * SCALE) },
    Piece { id: "panel", label: "MC panel", build: panel },
    Piece { id: "well", label: "MC well", build: well },
    Piece { id: "progress_bar", label: "MC progress bar", build: progress },
    Piece { id: "divider", label: "MC divider", build: divider },
    Piece { id: "tick_box", label: "MC tick box", build: tick_box },
    Piece { id: "card", label: "MC card", build: card },
    Piece { id: "row", label: "MC row", build: row },
    Piece { id: "column", label: "MC column", build: column },
    Piece { id: "grid", label: "MC grid", build: grid },
    Piece { id: "two_columns", label: "MC two columns", build: two_columns },
];

/// Writes one key of the piece data (`targets.minecraft`), keeping the others.
fn put(e: &mut Element, key: &str, v: Value) {
    let entry = e.targets.entry(crate::components::TARGET.to_string()).or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(m) = entry.as_object_mut() {
        m.insert(key.to_string(), v);
    }
}

fn data<'a>(e: &'a Element, key: &str) -> Option<&'a Value> {
    e.targets.get(crate::components::TARGET)?.get(key)
}

/// Relief of the piece: the game draws a light edge on the top and left and a dark one on the bottom and right of a
/// raised surface (buttons, panels) and the opposite on a sunken one (wells, boxes).
fn raised(e: &mut Element) {
    put(e, "bevel", json!("raised"));
}

fn sunken(e: &mut Element) {
    put(e, "bevel", json!("sunken"));
}

/// Percentage of a progress bar (0 to 100), when the piece is one.
pub fn bar_value(e: &Element) -> Option<i64> {
    data(e, "progress")?.as_i64().map(|n| n.clamp(0, 100))
}

pub fn set_progress(e: &mut Element, pct: i64) {
    put(e, "progress", json!(pct.clamp(0, 100)));
}

/// A coloured rectangle in the local frame of the element (from its top left corner, design pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    pub rect: [f32; 4],
    pub color: [u8; 4],
}

fn lighter(c: [u8; 4]) -> [u8; 4] {
    let up = |v: u8| (v as u16 + 70).min(255) as u8;
    [up(c[0]), up(c[1]), up(c[2]), c[3]]
}

fn darker(c: [u8; 4]) -> [u8; 4] {
    [c[0] / 2, c[1] / 2, c[2] / 2, c[3]]
}

/// What is drawn over the box of the piece, under its text: the relief and the filled part of a bar. The editor canvas
/// and the exporter both draw exactly these rectangles, so the picture in the resource pack is the one on screen.
pub fn overlays(e: &Element) -> Vec<Overlay> {
    let (w, h) = (e.w, e.h);
    let sw = e.stroke_w.max(0.0);
    let t = SCALE;
    let mut out = Vec::new();
    if let Some(pct) = bar_value(e) {
        let inner = ((w - 2.0 * sw).max(0.0) * pct as f32 / 100.0).round();
        if inner > 0.0 {
            let bar = [85, 255, 85, 255];
            out.push(Overlay { rect: [sw, sw, inner, (h - 2.0 * sw).max(0.0)], color: bar });
            out.push(Overlay { rect: [sw, sw, inner, t.min((h - 2.0 * sw).max(0.0))], color: lighter(bar) });
        }
    }
    let kind = data(e, "bevel").and_then(|v| v.as_str());
    if let Some(kind) = kind {
        let (light, dark) = (lighter(e.fill), darker(e.fill));
        let (top_left, bottom_right) = if kind == "sunken" { (dark, light) } else { (light, dark) };
        let (iw, ih) = ((w - 2.0 * sw).max(0.0), (h - 2.0 * sw).max(0.0));
        if iw > 2.0 * t && ih > 2.0 * t {
            out.push(Overlay { rect: [sw, sw, iw, t], color: top_left });
            out.push(Overlay { rect: [sw, sw, t, ih], color: top_left });
            out.push(Overlay { rect: [sw, h - sw - t, iw, t], color: bottom_right });
            out.push(Overlay { rect: [w - sw - t, sw, t, ih], color: bottom_right });
        }
    }
    out
}

fn build(p: &Piece) -> Element {
    let mut e = (p.build)();
    put(&mut e, MARKER, json!(p.id));
    e
}

/// The pieces as palette tiles: label and a new element.
pub fn palette() -> Vec<(&'static str, Element)> {
    PIECES.iter().map(|p| (p.label, build(p))).collect()
}

/// The piece id written in the element, if it is one.
#[allow(dead_code)]
pub fn marker(e: &Element) -> Option<&str> {
    e.targets.get(crate::components::TARGET)?.get(MARKER)?.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Doc;

    #[test]
    fn every_piece_is_a_background_element_with_its_marker() {
        let mut ids = std::collections::HashSet::new();
        for (label, e) in palette() {
            assert!(label.starts_with("MC "), "{label}");
            let id = marker(&e).expect("marker");
            assert!(ids.insert(id.to_string()), "duplicate piece {id}");
            assert!(crate::mcprofile::is_background_kind(&e), "{id} would not be baked");
            assert!(crate::components::of(&e).is_none(), "{id} must not be an inventory component");
            assert!(e.w > 0.0 && e.h > 0.0 && (e.w / SCALE).fract() == 0.0 && (e.h / SCALE).fract() == 0.0, "{id} size");
        }
        assert_eq!(ids.len(), PIECES.len());
    }

    fn piece(id: &str) -> Element {
        palette().into_iter().map(|(_, e)| e).find(|e| marker(e) == Some(id)).unwrap()
    }

    fn placed_in(kind: &str, kids: usize) -> (Doc, Vec<u64>) {
        let mut d = Doc::empty(176.0, 166.0);
        let mut c = piece(kind);
        c.x = 8.0;
        c.y = 8.0;
        let cid = d.add(c);
        let mut ids = Vec::new();
        for _ in 0..kids {
            let mut b = piece("button");
            b.w = 20.0;
            b.h = 20.0;
            b.parent = Some(cid);
            ids.push(d.add(b));
        }
        d.normalize();
        d.apply_layouts();
        (d, ids)
    }

    /// A design with every piece, for looking at them in the editor:
    /// `LIENZO_WRITE_PIECES=<file> cargo test write_the_pieces_example -- --ignored`.
    #[test]
    #[ignore]
    fn write_the_pieces_example() {
        let Some(path) = std::env::var_os("LIENZO_WRITE_PIECES") else { return };
        let mut d = Doc::empty(176.0, 166.0);
        d.title = "piezas".into();
        crate::mcprofile::enable(&mut d, 3);
        let mut y = 4.0;
        let mut x = 4.0;
        for (_, mut e) in palette().into_iter().filter(|(_, e)| !matches!(marker(e), Some("row") | Some("column") | Some("grid") | Some("two_columns"))) {
            if x + e.w > 172.0 {
                x = 4.0;
                y += 24.0;
            }
            e.x = x;
            e.y = y;
            x += e.w + 4.0;
            d.add(e);
        }
        let mut col = piece("column");
        col.x = 100.0;
        col.y = 60.0;
        col.w = 70.0;
        col.h = 70.0;
        let cid = d.add(col);
        for _ in 0..3 {
            let mut b = piece("small_button");
            b.h = 14.0;
            b.parent = Some(cid);
            d.add(b);
        }
        d.normalize();
        d.apply_layouts();
        std::fs::write(path, serde_json::to_string_pretty(&d).unwrap()).unwrap();
    }

    #[test]
    fn a_column_stacks_its_children_inside_its_box_without_overlap() {
        let (d, ids) = placed_in("column", 3);
        let c = d.get(d.elements[0].id).unwrap().clone();
        let kids: Vec<_> = ids.iter().map(|i| d.get(*i).unwrap().clone()).collect();
        assert!(kids.windows(2).all(|w| w[1].y >= w[0].y + w[0].h), "no overlap: {:?}", kids.iter().map(|k| k.y).collect::<Vec<_>>());
        assert!(kids.iter().all(|k| k.x >= c.x && k.x + k.w <= c.x + c.w + 0.5 && k.y >= c.y && k.y + k.h <= c.y + c.h + 0.5));
        assert!(kids.iter().all(|k| (k.x - kids[0].x).abs() < 0.01), "same left edge");
    }

    #[test]
    fn two_columns_puts_two_children_per_row() {
        let (d, ids) = placed_in("two_columns", 4);
        let k: Vec<_> = ids.iter().map(|i| d.get(*i).unwrap().clone()).collect();
        assert!((k[0].y - k[1].y).abs() < 0.01 && k[1].x > k[0].x + 1.0, "first row has two");
        assert!((k[2].y - k[3].y).abs() < 0.01 && k[2].y > k[0].y, "second row has two");
        assert!((k[2].x - k[0].x).abs() < 0.01);
    }

    #[test]
    fn a_design_with_pieces_and_a_layout_exports_with_its_background() {
        let (mut d, _) = placed_in("column", 3);
        crate::mcprofile::enable(&mut d, 3);
        d.title = "Menu".into();
        let built = crate::export::minecraft::build_with(&d, |_| None).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(built.ir["background"]["sequence"].as_str().is_some_and(|s| !s.is_empty()), "the pieces are baked into the background");
        assert!(built.files.iter().any(|(f, _)| f.ends_with(".png")), "a picture of the background is written");
    }

    #[test]
    fn a_row_puts_children_side_by_side() {
        let (d, ids) = placed_in("row", 3);
        let k: Vec<_> = ids.iter().map(|i| d.get(*i).unwrap().clone()).collect();
        assert!(k.windows(2).all(|w| w[1].x >= w[0].x + w[0].w && (w[1].y - w[0].y).abs() < 0.01));
    }

    #[test]
    fn a_raised_button_has_light_top_left_and_dark_bottom_right() {
        let b = piece("button");
        let o = overlays(&b);
        assert_eq!(o.len(), 4);
        assert!(o[0].color[0] > b.fill[0] && o[1].color[0] > b.fill[0], "top and left are lighter");
        assert!(o[2].color[0] < b.fill[0] && o[3].color[0] < b.fill[0], "bottom and right are darker");
        let w = piece("well");
        let o = overlays(&w);
        assert!(o[0].color[0] < w.fill[0] && o[2].color[0] > w.fill[0], "a sunken well is the opposite");
    }

    #[test]
    fn the_filled_part_of_a_bar_follows_its_value() {
        let mut bar = piece("progress_bar");
        let inner = bar.w - 2.0 * bar.stroke_w;
        let filled = |e: &Element| overlays(e).first().map(|o| o.rect[2]).unwrap_or(0.0);
        assert_eq!(filled(&bar), (inner * 0.6).round());
        set_progress(&mut bar, 100);
        assert_eq!(filled(&bar), inner);
        set_progress(&mut bar, 0);
        assert_eq!(filled(&bar), 0.0);
        set_progress(&mut bar, 250);
        assert_eq!(bar_value(&bar), Some(100));
        assert!(overlays(&piece("panel")).iter().all(|o| o.rect[2] > 0.0));
        assert!(bar_value(&piece("panel")).is_none());
    }
}
