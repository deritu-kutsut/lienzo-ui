//! Read-only view of a Minecraft design as HTML and CSS (the "Code" tab). It shows what is on the page: every element as
//! an absolutely positioned box in game pixels, the pieces with their class, and the slots with the data the runtime
//! reads (`data-slot`, `data-action`, the item). It is derived from the design and cannot be edited back.

use crate::components as comp;
use crate::model::{Doc, Element, Kind};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn rgba(c: [u8; 4]) -> String {
    if c[3] == 255 {
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    } else {
        format!("rgba({}, {}, {}, {:.2})", c[0], c[1], c[2], c[3] as f32 / 255.0)
    }
}

fn px(v: f32) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r.fract() == 0.0 {
        format!("{}px", r as i64)
    } else {
        format!("{r}px")
    }
}

fn class_of(e: &Element) -> String {
    if let Some(id) = comp::marker(e) {
        return format!("mc-{}", id.to_lowercase());
    }
    if let Some(piece) = crate::mcpieces::marker(e) {
        return format!("mc-{}", piece.replace('_', "-"));
    }
    match e.kind {
        Kind::Text => "mc-text".into(),
        Kind::Image => "mc-image".into(),
        Kind::Empty => "mc-group".into(),
        _ => "mc-box".into(),
    }
}

fn style_of(e: &Element) -> String {
    let mut s = format!("left:{};top:{};width:{};height:{};", px(e.x), px(e.y), px(e.w), px(e.h));
    if e.kind != Kind::Text && e.kind != Kind::Empty && e.fill[3] > 0 {
        s += &format!("background:{};", rgba(e.fill));
    }
    if e.stroke_w > 0.0 && e.stroke[3] > 0 && e.kind != Kind::Text {
        s += &format!("border:{} solid {};", px(e.stroke_w), rgba(e.stroke));
    }
    if e.radius > 0.0 {
        s += &format!("border-radius:{};", px(e.radius));
    }
    if !e.text.is_empty() {
        s += &format!("color:{};font-size:{};", rgba(e.text_color), px(e.font_size));
        s += &format!("text-align:{};", ["left", "center", "right"][(e.align as usize).min(2)]);
        if e.bold {
            s += "font-weight:bold;";
        }
    }
    if e.opacity < 1.0 {
        s += &format!("opacity:{:.2};", e.opacity);
    }
    s
}

fn element_html(e: &Element, layout: Option<&crate::mcprofile::Layout>) -> String {
    let class = class_of(e);
    let mut attrs = format!("class=\"{}\" style=\"{}\"", class, esc(&style_of(e)));
    if comp::marker(e) == Some("InventorySlot") {
        let get = |k: &str| comp::get(e, k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        // the slot is where the element sits on the grid (the same rule as the exporter and Try it)
        let slot = layout.and_then(|l| crate::mcprofile::slot_under(e, l)).or_else(|| comp::get(e, "slot").and_then(|v| v.as_i64())).unwrap_or(0);
        attrs += &format!(" data-slot=\"{slot}\"");
        if comp::get(e, "interactive").and_then(|v| v.as_bool()).unwrap_or(false) {
            let action = get("action");
            if !action.is_empty() {
                attrs += &format!(" data-action=\"{}\"", esc(&action));
            }
        }
        attrs += &format!(" data-type=\"{}\"", esc(&get("slot_type")));
    }
    if comp::marker(e) == Some("Item") {
        let get = |k: &str| comp::get(e, k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        attrs += &format!(" data-material=\"{}\"", esc(&get("material")));
        let name = get("display_name");
        if !name.is_empty() {
            attrs += &format!(" title=\"{}\"", esc(&crate::mctry::plain(&name)));
        }
    }
    let name = esc(&e.name);
    let inner = if e.text.is_empty() { String::new() } else { esc(&e.text) };
    format!("    <div {attrs}>{inner}</div> <!-- {name} -->\n")
}

const CSS: &str = "  .mc-screen { position: relative; font-family: 'Minecraft', monospace; image-rendering: pixelated; }
  .mc-screen > * { position: absolute; box-sizing: border-box; overflow: hidden; }
  .mc-button, .mc-wide-button, .mc-small-button, .mc-icon-button { display: flex; align-items: center; justify-content: center; }
  .mc-inventoryslot { outline: 1px dashed rgba(0, 0, 0, .35); }
  .mc-inventoryslot[data-action] { cursor: pointer; }
  .mc-item { background-size: contain; }
";

/// The design on screen as an HTML document with its CSS.
pub fn to_html(doc: &Doc) -> String {
    let layout = crate::mcprofile::of_doc(doc).map(|p| crate::mcprofile::layout(doc, p));
    let (w, h) = layout.as_ref().map(|l| l.canvas()).unwrap_or((doc.width, doc.height));
    let mut out = String::new();
    out += "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n";
    out += &format!("<title>{}</title>\n<!-- Lienzo UI: read-only view of the page on screen. Sizes are game pixels. -->\n<style>\n", esc(&doc.title));
    out += CSS;
    out += &format!("  .mc-screen {{ width: {}; height: {}; }}\n</style>\n</head>\n<body>\n", px(w), px(h));
    let screen = crate::mcprofile::screen_id(doc);
    out += &format!("  <div class=\"mc-screen\" data-screen=\"{}\">\n", esc(&screen));
    for e in doc.elements.iter().filter(|e| doc.shown(e.id) && e.kind != Kind::Empty) {
        out += &element_html(e, layout.as_ref());
    }
    out += "  </div>\n</body>\n</html>\n";
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_page_becomes_positioned_boxes_with_slot_data() {
        let mut d = Doc::empty(176.0, 166.0);
        d.title = "Shop <1>".into();
        crate::mcprofile::enable(&mut d, 3);
        let l = crate::mcprofile::layout(&d, &crate::mcprofile::INVENTORY);
        let mut b = crate::mcpieces::palette().into_iter().map(|(_, e)| e).find(|e| crate::mcpieces::marker(e) == Some("button")).unwrap();
        b.x = 10.0;
        b.y = 20.0;
        b.text = "A & B".into();
        d.add(b);
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        crate::mcprofile::place_in_slot(&mut s, &l, 13);
        comp::set(&mut s, "interactive", json!(true));
        comp::set(&mut s, "action", json!("shop.buy:sword"));
        d.add(s);
        let html = to_html(&d);
        assert!(html.contains("<title>Shop &lt;1&gt;</title>"));
        let (cw, ch) = l.canvas();
        assert!(html.contains(&format!("width: {}px; height: {}px", cw as i64, ch as i64)), "{html}");
        assert!(html.contains("class=\"mc-button\""), "{html}");
        assert!(html.contains("left:10px;top:20px;"));
        assert!(html.contains(">A &amp; B</div>"));
        assert!(html.contains("data-slot=\"13\"") && html.contains("data-action=\"shop.buy:sword\""), "{html}");
    }

    #[test]
    fn hidden_elements_and_unsafe_text_do_not_break_the_markup() {
        let mut d = Doc::empty(176.0, 166.0);
        let mut e = Element::new(0, Kind::Text);
        e.text = "<script>alert(1)</script>".into();
        e.name = "x\" onload=\"y".into();
        d.add(e);
        let html = to_html(&d);
        assert!(!html.contains("<script>"));
        assert!(!html.contains("onload=\"y"));
    }
}
