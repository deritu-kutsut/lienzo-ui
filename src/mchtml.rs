//! The "Code" view of a Minecraft design: the page on screen as HTML and CSS, and the way back. Every element is an
//! absolutely positioned box in game pixels; the pieces carry their class; the slots and items carry the data the runtime
//! reads (`data-slot`, `data-action`, `data-material`...). Each box has `data-id`, the id of its element, so that
//! [`apply`] can read the edited text back into the design.
//!
//! What can be edited: position, size, colours, border, radius, text, font size, alignment, bold, opacity and the
//! `data-*` of slots and items. A box without `data-id` is a new element, a missing box deletes its element. The `<style>`
//! block and anything else are only for reading: they are ignored when applying.

use crate::components as comp;
use crate::mcprofile::Layout;
use crate::model::{Doc, Element, Kind, COORD_LIMIT};
use serde_json::json;
use std::collections::{HashMap, HashSet};

const MAX_HTML_BYTES: usize = 2 * 1024 * 1024;
const MAX_BOXES: usize = 5_000;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\n', "&#10;")
}

fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..end];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => ent.strip_prefix('#').and_then(|n| if let Some(h) = n.strip_prefix(['x', 'X']) { u32::from_str_radix(h, 16).ok() } else { n.parse().ok() }).and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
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
        if e.italic {
            s += "font-style:italic;";
        }
        if e.underline {
            s += "text-decoration:underline;";
        }
    }
    if e.opacity < 1.0 {
        s += &format!("opacity:{:.2};", e.opacity);
    }
    s
}

/// Does the element appear in the code view? (Containers and hidden elements do not.)
fn listed(doc: &Doc, e: &Element) -> bool {
    doc.shown(e.id) && e.kind != Kind::Empty
}

fn slot_of(e: &Element, layout: Option<&Layout>) -> i64 {
    layout.and_then(|l| crate::mcprofile::slot_under(e, l)).or_else(|| comp::get(e, "slot").and_then(|v| v.as_i64())).unwrap_or(0)
}

fn element_html(e: &Element, layout: Option<&Layout>) -> String {
    let get = |k: &str| comp::get(e, k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let flag = |k: &str| comp::get(e, k).and_then(|v| v.as_bool()).unwrap_or(false);
    let num = |k: &str| comp::get(e, k).and_then(|v| v.as_i64()).unwrap_or(0);
    let mut attrs = format!("class=\"{}\" style=\"{}\" data-id=\"{}\" data-name=\"{}\"", class_of(e), esc(&style_of(e)), e.id, esc(&e.name));
    match comp::marker(e) {
        Some("InventorySlot") => {
            // the slot is where the element sits on the grid (the same rule as the exporter and Try it)
            attrs += &format!(" data-slot=\"{}\" data-type=\"{}\" data-interactive=\"{}\"", slot_of(e, layout), esc(&get("slot_type")), flag("interactive"));
            if !get("action").is_empty() {
                attrs += &format!(" data-action=\"{}\"", esc(&get("action")));
            }
            for (key, attr) in [("action_right", "data-action-right"), ("action_shift", "data-action-shift"), ("sound", "data-sound")] {
                if !get(key).is_empty() {
                    attrs += &format!(" {attr}=\"{}\"", esc(&get(key)));
                }
            }
            for (key, attr) in [("sound_volume", "data-sound-volume"), ("sound_pitch", "data-sound-pitch")] {
                if !get("sound").is_empty() && comp::get(e, key).and_then(|v| v.as_i64()).is_some_and(|n| n != 100) {
                    attrs += &format!(" {attr}=\"{}\"", comp::get(e, key).and_then(|v| v.as_i64()).unwrap_or(100));
                }
            }
            if num("item") != 0 {
                attrs += &format!(" data-item=\"{}\"", num("item"));
            }
            if flag("allow_place") {
                attrs += " data-allow-place=\"true\"";
            }
        }
        Some("Item") => {
            attrs += &format!(" data-material=\"{}\"", esc(&get("material")));
            if !get("display_name").is_empty() {
                attrs += &format!(" data-display-name=\"{}\" title=\"{}\"", esc(&get("display_name")), esc(&crate::mctry::plain(&get("display_name"))));
            }
            let lore: Vec<&str> = comp::get(e, "lore").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
            if !lore.is_empty() {
                attrs += &format!(" data-lore=\"{}\"", esc(&lore.join("\n")));
            }
            attrs += &format!(" data-amount=\"{}\"", num("amount").max(1));
            if flag("glint") {
                attrs += " data-glint=\"true\"";
            }
            if num("custom_model_data") != 0 {
                attrs += &format!(" data-model=\"{}\"", num("custom_model_data"));
            }
        }
        _ => {}
    }
    format!("    <div {attrs}>{}</div>\n", esc(&e.text))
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
    out += &format!("<title>{}</title>\n<!-- Lienzo UI. Edit the boxes and press Apply: position, size, colours, border, text and the data-* of slots and items are read back. A box without data-id is new; deleting a box deletes its element. -->\n<style>\n", esc(&doc.title));
    out += CSS;
    out += &format!("  .mc-screen {{ width: {}; height: {}; }}\n</style>\n</head>\n<body>\n", px(w), px(h));
    let screen = crate::mcprofile::screen_id(doc);
    out += &format!("  <div class=\"mc-screen\" data-screen=\"{}\">\n", esc(&screen));
    for e in doc.elements.iter().filter(|e| listed(doc, e)) {
        out += &element_html(e, layout.as_ref());
    }
    out += "  </div>\n</body>\n</html>\n";
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Reading the text back
// ---------------------------------------------------------------------------------------------------------------------

/// One box of the edited text.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Boxed {
    pub class: String,
    pub style: HashMap<String, String>,
    pub attrs: HashMap<String, String>,
    pub text: String,
}

/// Properties the editor reads back from a box (inline or from a class rule of the `<style>` block).
const APPLIED: [&str; 16] = [
    "left", "top", "width", "height", "background", "background-color", "border", "border-width", "border-color", "border-style", "border-radius", "color", "font-size", "text-align", "font-weight", "opacity",
];
/// Also read: font-style and text-decoration (italic, underline).
const APPLIED_TEXT: [&str; 2] = ["font-style", "text-decoration"];
/// Properties of the generated `<style>` and of ordinary pages that have no meaning for a Minecraft inventory: ignored without a warning.
const NEUTRAL: [&str; 20] = [
    "position", "box-sizing", "overflow", "display", "align-items", "justify-content", "outline", "cursor", "font-family", "image-rendering", "background-size", "line-height", "margin", "padding", "z-index", "text-shadow", "font-variant", "letter-spacing", "white-space", "pointer-events",
];

fn is_applied(prop: &str) -> bool {
    APPLIED.contains(&prop) || APPLIED_TEXT.contains(&prop)
}

/// The class rules of the `<style>` blocks of the text: `.name { declarations }` (several selectors with commas are fine;
/// later rules win). Other selectors are not applied: they are reported when they carry a property that would matter.
fn read_css(html: &str, warnings: &mut Vec<String>) -> HashMap<String, HashMap<String, String>> {
    let mut rules: HashMap<String, HashMap<String, String>> = HashMap::new();
    let lower = html.to_ascii_lowercase();
    let mut at = 0;
    while let Some(rel) = lower[at..].find("<style") {
        let open = at + rel;
        let Some(gt) = lower[open..].find('>').map(|g| open + g + 1) else { break };
        let Some(end) = lower[gt..].find("</style>").map(|e| gt + e) else { break };
        let mut css = html[gt..end].to_string();
        while let Some(a) = css.find("/*") {
            match css[a..].find("*/") {
                Some(b) => css.replace_range(a..a + b + 2, " "),
                None => css.truncate(a),
            }
        }
        let mut rest = css.as_str();
        while let Some(brace) = rest.find('{') {
            let selectors = rest[..brace].trim().to_string();
            // the matching close brace (at-rules such as @media nest one level)
            let mut depth = 1;
            let mut k = brace + 1;
            let b = rest.as_bytes();
            while k < b.len() && depth > 0 {
                match b[k] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                k += 1;
            }
            let body = &rest[brace + 1..k.saturating_sub(1).max(brace + 1)];
            rest = &rest[k.min(rest.len())..];
            if selectors.starts_with('@') {
                warnings.push(crate::i18n::tf("CSS: '{}' is not supported and was ignored", &[selectors.split_whitespace().next().unwrap_or("@")]));
                continue;
            }
            let decls = parse_style(body);
            for sel in selectors.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()) {
                let simple = sel.strip_prefix('.').filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
                match simple {
                    Some(name) => rules.entry(name.to_string()).or_default().extend(decls.iter().map(|(k, v)| (k.clone(), v.clone()))),
                    None => {
                        if decls.keys().any(|k| is_applied(k)) {
                            warnings.push(crate::i18n::tf("CSS: the selector '{}' is not supported (only .class selectors are applied); its rules were ignored", &[sel]));
                        }
                    }
                }
            }
        }
        at = end + 8;
    }
    rules
}

/// Reads the boxes (`<div>` with their attributes) of the text and the warnings of the reading; the `mc-screen` frame itself
/// is skipped. The style of a box is the rules of its classes in the `<style>` block with its own `style` over them.
/// Tolerant with whitespace, comments and quote styles; strict about size and about unclosed tags.
pub fn read(html: &str) -> Result<(Vec<Boxed>, Vec<String>), String> {
    if html.len() > MAX_HTML_BYTES {
        return Err(crate::i18n::t("the text is too large"));
    }
    let mut warnings = Vec::new();
    let rules = read_css(html, &mut warnings);
    let mut out = Vec::new();
    let mut i = 0;
    let b = html.as_bytes();
    while let Some(rel) = html[i..].find('<') {
        let start = i + rel;
        if html[start..].starts_with("<!--") {
            i = html[start..].find("-->").map(|e| start + e + 3).ok_or_else(|| crate::i18n::t("a comment is not closed"))?;
            continue;
        }
        // the <style> and <script> blocks are not boxes (the style was read above)
        let lower4 = html.get(start..start + 6).map(|t| t.to_ascii_lowercase()).unwrap_or_default();
        if lower4.starts_with("<style") || lower4 == "<scrip" {
            let tag = if lower4.starts_with("<style") { "</style>" } else { "</script>" };
            i = html[start..].to_ascii_lowercase().find(tag).map(|e| start + e + tag.len()).unwrap_or(html.len());
            continue;
        }
        let is_div = html.get(start..start + 4).is_some_and(|t| t.eq_ignore_ascii_case("<div")) && html[start + 4..].starts_with(|c: char| c.is_whitespace() || c == '>');
        if !is_div {
            i = start + 1;
            continue;
        }
        // the end of the opening tag, skipping quoted values
        let mut j = start + 4;
        let mut quote: Option<u8> = None;
        while j < b.len() {
            match (quote, b[j]) {
                (None, b'>') => break,
                (None, q @ (b'"' | b'\'')) => quote = Some(q),
                (Some(q), c) if c == q => quote = None,
                _ => {}
            }
            j += 1;
        }
        if j >= b.len() {
            return Err(crate::i18n::t("a <div> tag is not closed"));
        }
        let attrs = parse_attrs(&html[start + 4..j])?;
        let class = attrs.get("class").cloned().unwrap_or_default();
        if class.split_whitespace().any(|c| c == "mc-screen") {
            i = j + 1;
            continue;
        }
        let close = html[j + 1..].find("</div>").map(|e| j + 1 + e).ok_or_else(|| crate::i18n::t("a <div> has no </div>"))?;
        let inner = &html[j + 1..close];
        if inner.contains('<') {
            return Err(crate::i18n::t("a box has tags inside it: only text is supported"));
        }
        // the cascade: class rules first, the inline style over them
        let mut style: HashMap<String, String> = HashMap::new();
        for token in class.split_whitespace() {
            if let Some(r) = rules.get(token) {
                style.extend(r.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
        if let Some(inline) = attrs.get("style") {
            style.extend(parse_style(inline));
        }
        out.push(Boxed { class, style, attrs, text: unesc(inner) });
        if out.len() > MAX_BOXES {
            return Err(crate::i18n::tf("more than {} boxes", &[&MAX_BOXES.to_string()]));
        }
        i = close + 6;
    }
    Ok((out, warnings))
}

/// The boxes of the text (see [`read`]).
#[cfg(test)]
pub fn parse(html: &str) -> Result<Vec<Boxed>, String> {
    read(html).map(|r| r.0)
}

fn parse_attrs(s: &str) -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        while i < c.len() && (c[i].is_whitespace() || c[i] == '/') {
            i += 1;
        }
        let ns = i;
        while i < c.len() && !c[i].is_whitespace() && c[i] != '=' && c[i] != '/' {
            i += 1;
        }
        if ns == i {
            break;
        }
        let name: String = c[ns..i].iter().collect::<String>().to_ascii_lowercase();
        while i < c.len() && c[i].is_whitespace() {
            i += 1;
        }
        let mut val = String::new();
        if i < c.len() && c[i] == '=' {
            i += 1;
            while i < c.len() && c[i].is_whitespace() {
                i += 1;
            }
            if i < c.len() && (c[i] == '"' || c[i] == '\'') {
                let q = c[i];
                i += 1;
                let vs = i;
                while i < c.len() && c[i] != q {
                    i += 1;
                }
                if i >= c.len() {
                    return Err(crate::i18n::tf("the value of {} is not closed", &[&name]));
                }
                val = c[vs..i].iter().collect();
                i += 1;
            } else {
                let vs = i;
                while i < c.len() && !c[i].is_whitespace() {
                    i += 1;
                }
                val = c[vs..i].iter().collect();
            }
        }
        map.insert(name, unesc(&val));
    }
    Ok(map)
}

fn parse_style(s: &str) -> HashMap<String, String> {
    s.split(';').filter_map(|d| d.split_once(':')).map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())).filter(|(k, _)| !k.is_empty()).collect()
}

/// A length in pixels. `None` when it is not a number; a unit that is not `px` is reported by `length`.
fn num(v: &str) -> Option<f32> {
    let n: f32 = v.trim().trim_end_matches("px").trim().parse().ok()?;
    n.is_finite().then_some(n)
}

/// A length of the property `prop` of a box, in pixels; reports (once) units and values that cannot be applied.
fn length(prop: &str, v: &str, name: &str, report: &mut Report) -> Option<f32> {
    let t = v.trim();
    if let Some(n) = num(t) {
        return Some(n);
    }
    warn(report, crate::i18n::tf("{}: {}: {} is not supported (use a number of px)", &[name, prop, t]));
    None
}

fn warn(report: &mut Report, msg: String) {
    if !report.warnings.contains(&msg) {
        report.warnings.push(msg);
    }
}

/// The colour names of CSS that are worth using in a menu, and `transparent`.
fn named_color(v: &str) -> Option<[u8; 4]> {
    Some(match v {
        "transparent" => [0, 0, 0, 0],
        "black" => [0, 0, 0, 255],
        "white" => [255, 255, 255, 255],
        "red" => [255, 0, 0, 255],
        "green" => [0, 128, 0, 255],
        "lime" => [0, 255, 0, 255],
        "blue" => [0, 0, 255, 255],
        "yellow" => [255, 255, 0, 255],
        "orange" => [255, 165, 0, 255],
        "purple" => [128, 0, 128, 255],
        "gray" | "grey" => [128, 128, 128, 255],
        "silver" => [192, 192, 192, 255],
        "maroon" => [128, 0, 0, 255],
        "navy" => [0, 0, 128, 255],
        "teal" => [0, 128, 128, 255],
        "aqua" | "cyan" => [0, 255, 255, 255],
        "fuchsia" | "magenta" => [255, 0, 255, 255],
        "pink" => [255, 192, 203, 255],
        "brown" => [165, 42, 42, 255],
        "gold" => [255, 215, 0, 255],
        _ => return None,
    })
}

fn color(v: &str) -> Option<[u8; 4]> {
    let v = v.trim().to_ascii_lowercase();
    if let Some(c) = named_color(&v) {
        return Some(c);
    }
    if let Some(h) = v.strip_prefix('#') {
        let hex = |s: &str| u8::from_str_radix(s, 16).ok();
        if !h.is_ascii() {
            return None;
        }
        return match h.len() {
            6 => Some([hex(&h[0..2])?, hex(&h[2..4])?, hex(&h[4..6])?, 255]),
            8 => Some([hex(&h[0..2])?, hex(&h[2..4])?, hex(&h[4..6])?, hex(&h[6..8])?]),
            3 => Some([hex(&h[0..1])? * 17, hex(&h[1..2])? * 17, hex(&h[2..3])? * 17, 255]),
            _ => None,
        };
    }
    let inner = v.strip_prefix("rgba(").or_else(|| v.strip_prefix("rgb("))?.strip_suffix(')')?;
    let p: Vec<&str> = inner.split(',').map(|x| x.trim()).collect();
    if p.len() < 3 {
        return None;
    }
    let ch = |s: &str| s.parse::<f32>().ok().map(|n| n.clamp(0.0, 255.0).round() as u8);
    let a = match p.get(3) {
        Some(a) => (a.parse::<f32>().ok()?.clamp(0.0, 1.0) * 255.0).round() as u8,
        None => 255,
    };
    Some([ch(p[0])?, ch(p[1])?, ch(p[2])?, a])
}

/// What [`apply`] did.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Report {
    pub updated: usize,
    pub added: usize,
    pub removed: usize,
    pub warnings: Vec<String>,
}

fn set_f(slot: &mut f32, v: f32) -> bool {
    if (*slot - v).abs() > 0.011 {
        *slot = v;
        true
    } else {
        false
    }
}

/// Applies the style of one box to its element. Returns true when something changed.
fn apply_box(e: &mut Element, bx: &Boxed, report: &mut Report) -> bool {
    let mut changed = false;
    let st = &bx.style;
    let name = e.name.clone();
    // properties that are neither read nor known to be harmless
    for k in st.keys() {
        if !is_applied(k) && !NEUTRAL.contains(&k.as_str()) && !k.starts_with("--") {
            warn(report, crate::i18n::tf("{}: the property '{}' is not supported and was ignored", &[&name, k]));
        }
    }
    let len = |k: &str, report: &mut Report| st.get(k).and_then(|v| length(k, v, &name, report));
    if let Some(v) = len("left", report) {
        changed |= set_f(&mut e.x, v.clamp(-COORD_LIMIT, COORD_LIMIT));
    }
    if let Some(v) = len("top", report) {
        changed |= set_f(&mut e.y, v.clamp(-COORD_LIMIT, COORD_LIMIT));
    }
    if let Some(v) = len("width", report) {
        changed |= set_f(&mut e.w, v.clamp(0.0, COORD_LIMIT));
    }
    if let Some(v) = len("height", report) {
        changed |= set_f(&mut e.h, v.clamp(0.0, COORD_LIMIT));
    }
    if e.kind != Kind::Text {
        let bg = st.get("background").or_else(|| st.get("background-color"));
        match bg.map(|v| (v, color(v))) {
            Some((_, Some(c))) => {
                if e.fill != c {
                    e.fill = c;
                    changed = true;
                }
            }
            Some((v, None)) => warn(report, crate::i18n::tf("{}: the background '{}' is not a colour and was ignored", &[&name, v])),
            None => {
                if e.fill[3] > 0 {
                    e.fill[3] = 0;
                    changed = true;
                }
            }
        }
        // the border: the `border` shorthand (any order of width, style and colour, or none) and the longhands over it
        let mut width: Option<f32> = None;
        let mut colour: Option<[u8; 4]> = None;
        let mut has_border = false;
        if let Some(b) = st.get("border") {
            has_border = true;
            let t = b.trim().to_ascii_lowercase();
            if t == "none" || t == "0" || t == "0px" {
                width = Some(0.0);
            } else {
                let toks: Vec<&str> = t.split_whitespace().collect();
                width = toks.iter().find(|p| p.ends_with("px") || p.parse::<f32>().is_ok()).and_then(|p| num(p));
                let non_len: Vec<&str> = toks.iter().copied().filter(|p| !(p.ends_with("px") || p.parse::<f32>().is_ok()) && !["solid", "dashed", "dotted", "double", "groove", "ridge", "inset", "outset", "none", "hidden"].contains(p)).collect();
                colour = color(&non_len.join(" "));
                if width.is_none() || (colour.is_none() && !non_len.is_empty()) {
                    warn(report, crate::i18n::tf("{}: the border '{}' was not understood (use '1px solid #000000')", &[&name, b]));
                    width = None;
                    colour = None;
                }
            }
        }
        if let Some(w) = st.get("border-width") {
            has_border = true;
            width = length("border-width", w, &name, report).or(width);
        }
        if let Some(c) = st.get("border-color") {
            has_border = true;
            colour = color(c).or(colour);
        }
        if st.get("border-style").is_some_and(|s| s.trim() == "none") {
            has_border = true;
            width = Some(0.0);
        }
        if has_border {
            if let Some(w) = width {
                changed |= set_f(&mut e.stroke_w, w.clamp(0.0, 1000.0));
            }
            if let Some(c) = colour {
                if e.stroke != c {
                    e.stroke = c;
                    changed = true;
                }
            }
        } else if e.stroke_w > 0.0 {
            e.stroke_w = 0.0;
            changed = true;
        }
    }
    match len("border-radius", report) {
        Some(r) => changed |= set_f(&mut e.radius, r.clamp(0.0, 10_000.0)),
        None => {
            if e.radius > 0.0 && !st.contains_key("border-radius") {
                e.radius = 0.0;
                changed = true;
            }
        }
    }
    if !bx.text.is_empty() || !e.text.is_empty() {
        if e.text != bx.text {
            e.text = bx.text.clone();
            changed = true;
        }
        if let Some(v) = st.get("color") {
            match color(v) {
                Some(c) if e.text_color != c => {
                    e.text_color = c;
                    changed = true;
                }
                Some(_) => {}
                None => warn(report, crate::i18n::tf("{}: the colour '{}' was not understood and was ignored", &[&name, v])),
            }
        }
        if let Some(v) = len("font-size", report) {
            changed |= set_f(&mut e.font_size, v.clamp(1.0, 1000.0));
        }
        if let Some(v) = st.get("text-align") {
            // start and end are left and right for a left-to-right text
            let v = match v.as_str() {
                "start" => "left",
                "end" => "right",
                o => o,
            };
            if let Some(a) = ["left", "center", "right"].iter().position(|x| *x == v) {
                if e.align != a as u8 {
                    e.align = a as u8;
                    changed = true;
                }
            }
        }
        let bold = st.get("font-weight").is_some_and(|v| v == "bold" || v == "bolder" || v.parse::<u32>().is_ok_and(|n| n >= 600));
        if e.bold != bold {
            e.bold = bold;
            changed = true;
        }
        let italic = st.get("font-style").is_some_and(|v| v == "italic" || v == "oblique");
        if e.italic != italic {
            e.italic = italic;
            changed = true;
        }
        let underline = st.get("text-decoration").is_some_and(|v| v.split_whitespace().any(|x| x == "underline"));
        if e.underline != underline {
            e.underline = underline;
            changed = true;
        }
    }
    let op = st.get("opacity").and_then(|v| num(v)).map(|v| v.clamp(0.0, 1.0)).unwrap_or(1.0);
    changed |= set_f(&mut e.opacity, op);
    changed
}

fn apply_data(e: &mut Element, bx: &Boxed, layout: Option<&Layout>, old_slot: i64, report: &mut Report) -> bool {
    let before = e.targets.clone();
    let a = &bx.attrs;
    match comp::marker(e) {
        Some("InventorySlot") => {
            if let Some(n) = a.get("data-slot").and_then(|v| v.trim().parse::<i64>().ok()) {
                // an edited slot number moves the element onto that cell; an unchanged one leaves the position as it was edited
                if n != old_slot {
                    match layout {
                        Some(l) if (0..l.slot_count()).contains(&n) => crate::mcprofile::place_in_slot(e, l, n),
                        _ => report.warnings.push(crate::i18n::tf("{}: slot {} does not exist in this screen", &[&e.name, &n.to_string()])),
                    }
                }
                comp::set(e, "slot", json!(layout.and_then(|l| crate::mcprofile::slot_under(e, l)).unwrap_or(n)));
            }
            if let Some(v) = a.get("data-type") {
                comp::set(e, "slot_type", json!(v));
            }
            comp::set(e, "interactive", json!(a.get("data-interactive").is_some_and(|v| v == "true")));
            comp::set(e, "action", json!(a.get("data-action").cloned().unwrap_or_default()));
            comp::set(e, "action_right", json!(a.get("data-action-right").cloned().unwrap_or_default()));
            comp::set(e, "action_shift", json!(a.get("data-action-shift").cloned().unwrap_or_default()));
            comp::set(e, "sound", json!(a.get("data-sound").cloned().unwrap_or_default()));
            let pct = |k: &str, lo: i64, hi: i64| a.get(k).and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(100).clamp(lo, hi);
            comp::set(e, "sound_volume", json!(pct("data-sound-volume", 0, 200)));
            comp::set(e, "sound_pitch", json!(pct("data-sound-pitch", 50, 200)));
            comp::set(e, "item", json!(a.get("data-item").and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0)));
            comp::set(e, "allow_place", json!(a.get("data-allow-place").is_some_and(|v| v == "true")));
        }
        Some("Item") => {
            if let Some(v) = a.get("data-material") {
                comp::set(e, "material", json!(v));
            }
            comp::set(e, "display_name", json!(a.get("data-display-name").cloned().unwrap_or_default()));
            let lore: Vec<String> = a.get("data-lore").map(|v| v.split('\n').map(|s| s.to_string()).collect()).unwrap_or_default();
            comp::set(e, "lore", json!(lore));
            comp::set(e, "amount", json!(a.get("data-amount").and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(1).clamp(1, 64)));
            comp::set(e, "glint", json!(a.get("data-glint").is_some_and(|v| v == "true")));
            comp::set(e, "custom_model_data", json!(a.get("data-model").and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(0).max(0)));
        }
        _ => {}
    }
    e.targets != before
}

/// Reads the edited text back into the design: boxes with a known `data-id` update their element, boxes without one are
/// new elements, and the elements that were listed but have no box any more are deleted. Elements that are not listed
/// (containers, hidden ones) are never touched. On a text that cannot be read, nothing changes.
pub fn apply(doc: &mut Doc, html: &str) -> Result<Report, String> {
    let (boxes, css_warnings) = read(html)?;
    let layout = crate::mcprofile::of_doc(doc).map(|p| crate::mcprofile::layout(doc, p));
    let mut report = Report { warnings: css_warnings, ..Default::default() };
    let listed_ids: HashSet<u64> = doc.elements.iter().filter(|e| listed(doc, e)).map(|e| e.id).collect();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut new_boxes = Vec::new();
    let mut work: Vec<(u64, Boxed)> = Vec::new();
    for bx in boxes {
        match bx.attrs.get("data-id").and_then(|v| v.trim().parse::<u64>().ok()) {
            Some(id) if listed_ids.contains(&id) && seen.insert(id) => work.push((id, bx)),
            _ => new_boxes.push(bx),
        }
    }
    if doc.elements.len() + new_boxes.len() > crate::model::MAX_ELEMENTS {
        return Err(crate::i18n::t("too many elements"));
    }
    for (id, bx) in &work {
        let Some(e) = doc.get_mut(*id) else { continue };
        let old_slot = slot_of(e, layout.as_ref());
        let mut changed = apply_box(e, bx, &mut report);
        if let Some(n) = bx.attrs.get("data-name") {
            if e.name != *n && !n.is_empty() {
                e.name = n.clone();
                changed = true;
            }
        }
        changed |= apply_data(e, bx, layout.as_ref(), old_slot, &mut report);
        if changed {
            report.updated += 1;
        }
    }
    let removed: Vec<u64> = listed_ids.iter().copied().filter(|id| !seen.contains(id)).collect();
    if !removed.is_empty() {
        doc.remove_subtrees(&removed);
        report.removed = removed.len();
    }
    for bx in new_boxes {
        let class = bx.class.to_ascii_lowercase();
        let has = |c: &str| class.split_whitespace().any(|x| x == c);
        let mut e = if has("mc-item") {
            comp::new_element(comp::find("Item").unwrap())
        } else if has("mc-inventoryslot") {
            comp::new_element(comp::find("InventorySlot").unwrap())
        } else if has("mc-text") {
            let mut t = Element::new(0, Kind::Text);
            t.name = "Text".into();
            t
        } else {
            let mut p = Element::new(0, Kind::Panel);
            p.name = "Box".into();
            p.fill = [0, 0, 0, 0];
            p
        };
        if let Some(n) = bx.attrs.get("data-name").filter(|n| !n.is_empty()) {
            e.name = n.clone();
        }
        apply_box(&mut e, &bx, &mut report);
        let slot = slot_of(&e, layout.as_ref());
        apply_data(&mut e, &bx, layout.as_ref(), slot, &mut report);
        doc.add(e);
        report.added += 1;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The warnings are translated: the tests that read them take the language lock and use English.
    fn english() -> std::sync::MutexGuard<'static, ()> {
        let g = crate::i18n::test_lock();
        crate::i18n::set("en");
        g
    }

    fn design() -> Doc {
        let mut d = Doc::empty(176.0, 166.0);
        d.title = "Shop <1>".into();
        crate::mcprofile::enable(&mut d, 3);
        let l = crate::mcprofile::layout(&d, &crate::mcprofile::INVENTORY);
        let mut b = crate::mcpieces::palette().into_iter().map(|(_, e)| e).find(|e| crate::mcpieces::marker(e) == Some("button")).unwrap();
        b.x = 10.0;
        b.y = 20.0;
        b.text = "A & B\nline 2".into();
        d.add(b);
        let mut item = comp::new_element(comp::find("Item").unwrap());
        crate::mcprofile::place_in_slot(&mut item, &l, 13);
        comp::set(&mut item, "material", json!("DIAMOND_SWORD"));
        comp::set(&mut item, "display_name", json!("&6Sword \"x\""));
        comp::set(&mut item, "lore", json!(["&7Sharp", "Price: 5"]));
        comp::set(&mut item, "amount", json!(3));
        let item_id = d.add(item);
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        crate::mcprofile::place_in_slot(&mut s, &l, 13);
        comp::set(&mut s, "slot", json!(13));
        comp::set(&mut s, "interactive", json!(true));
        comp::set(&mut s, "action", json!("shop.buy:sword"));
        comp::set(&mut s, "action_right", json!("shop.info"));
        comp::set(&mut s, "sound", json!("ui.button.click"));
        comp::set(&mut s, "sound_pitch", json!(150));
        comp::set(&mut s, "item", json!(item_id));
        d.add(s);
        d
    }

    fn named(d: &Doc, name: &str) -> Element {
        d.elements.iter().find(|e| e.name == name).cloned().unwrap_or_else(|| panic!("no element {name}"))
    }

    #[test]
    fn the_page_becomes_boxes_with_ids_and_slot_data() {
        let d = design();
        let html = to_html(&d);
        assert!(html.contains("<title>Shop &lt;1&gt;</title>"));
        assert!(html.contains("class=\"mc-button\"") && html.contains("left:10px;top:20px;"));
        assert!(html.contains(">A &amp; B&#10;line 2</div>"));
        assert!(html.contains("data-slot=\"13\"") && html.contains("data-action=\"shop.buy:sword\"") && html.contains("data-interactive=\"true\""));
        assert!(html.contains("data-material=\"DIAMOND_SWORD\"") && html.contains("data-amount=\"3\""));
        assert!(html.contains("data-id=\""));
    }

    #[test]
    fn unsafe_text_does_not_break_the_markup() {
        let mut d = Doc::empty(176.0, 166.0);
        let mut e = Element::new(0, Kind::Text);
        e.text = "<script>alert(1)</script>".into();
        e.name = "x\" onload=\"y".into();
        d.add(e);
        let html = to_html(&d);
        assert!(!html.contains("<script>") && !html.contains("onload=\"y"));
        // and it comes back as it was
        let r = apply(&mut d, &html).unwrap();
        assert_eq!(r, Report::default());
        assert_eq!(d.elements[0].text, "<script>alert(1)</script>");
        assert_eq!(d.elements[0].name, "x\" onload=\"y");
    }

    #[test]
    fn applying_the_text_as_it_is_changes_nothing() {
        let mut d = design();
        let before = d.clone();
        let html = to_html(&d);
        let r = apply(&mut d, &html).unwrap();
        assert_eq!(r, Report::default(), "nothing updated, added or removed");
        assert_eq!(d, before, "the design is exactly as it was");
    }

    #[test]
    fn editing_styles_text_and_data_updates_the_elements() {
        let mut d = design();
        let html = to_html(&d)
            .replace("left:10px;top:20px;", "left:30px;top:44.5px;")
            .replace("A &amp; B&#10;line 2", "Buy it")
            .replace("background:#707070", "background:rgba(10, 20, 30, 0.50)")
            .replace("data-amount=\"3\"", "data-amount=\"5\"")
            .replace("&#10;Price: 5", "&#10;Price: 9")
            .replace("shop.buy:sword", "shop.buy:axe");
        let r = apply(&mut d, &html).unwrap();
        assert_eq!((r.updated, r.added, r.removed), (3, 0, 0), "{r:?}");
        let b = named(&d, "Button");
        assert_eq!((b.x, b.y, b.text.as_str(), b.fill), (30.0, 44.5, "Buy it", [10, 20, 30, 128]));
        let item = d.elements.iter().find(|e| comp::marker(e) == Some("Item")).unwrap();
        assert_eq!(comp::get(item, "amount").unwrap(), &json!(5));
        assert_eq!(comp::get(item, "lore").unwrap(), &json!(["&7Sharp", "Price: 9"]));
        let slot = d.elements.iter().find(|e| comp::marker(e) == Some("InventorySlot")).unwrap();
        assert_eq!(comp::get(slot, "action").unwrap(), &json!("shop.buy:axe"));
    }

    #[test]
    fn changing_the_slot_number_moves_the_element_to_that_cell() {
        let _l = english();
        let mut d = design();
        let html = to_html(&d).replace("data-slot=\"13\"", "data-slot=\"4\"");
        apply(&mut d, &html).unwrap();
        let l = crate::mcprofile::layout(&d, &crate::mcprofile::INVENTORY);
        let slot = d.elements.iter().find(|e| comp::marker(e) == Some("InventorySlot")).unwrap();
        assert_eq!(crate::mcprofile::slot_under(slot, &l), Some(4));
        assert_eq!(comp::get(slot, "slot").unwrap(), &json!(4));
        // a slot that does not exist is reported and nothing moves
        let html = to_html(&d).replace("data-slot=\"4\"", "data-slot=\"99\"");
        let r = apply(&mut d, &html).unwrap();
        assert!(r.warnings.iter().any(|w| w.contains("slot 99")));
    }

    #[test]
    fn a_new_box_is_a_new_element_and_a_missing_box_deletes_its_element() {
        let mut d = design();
        let n = d.elements.len();
        let extra = "    <div class=\"mc-text\" style=\"left:5px;top:6px;width:80px;height:12px;color:#ff0000;font-size:8px;\" data-name=\"Hello\">Hi</div>\n    <div class=\"mc-item\" style=\"left:1px;top:2px;width:16px;height:16px;\" data-material=\"STONE\"></div>\n  </div>\n</body>";
        let html = to_html(&d).replace("  </div>\n</body>", extra);
        let r = apply(&mut d, &html).unwrap();
        assert_eq!((r.added, r.removed), (2, 0));
        assert_eq!(d.elements.len(), n + 2);
        let t = named(&d, "Hello");
        assert_eq!((t.kind, t.text.as_str(), t.text_color), (Kind::Text, "Hi", [255, 0, 0, 255]));
        assert!(d.elements.iter().any(|e| comp::marker(e) == Some("Item") && comp::get(e, "material") == Some(&json!("STONE"))));
        // delete the button: remove its line
        let html: String = to_html(&d).lines().filter(|l| !l.contains("class=\"mc-button\"")).collect::<Vec<_>>().join("\n");
        let r = apply(&mut d, &html).unwrap();
        assert_eq!(r.removed, 1);
        assert!(d.elements.iter().all(|e| e.name != "Button"));
    }

    #[test]
    fn elements_that_are_not_listed_are_never_touched() {
        let mut d = design();
        let mut hidden = Element::new(0, Kind::Panel);
        hidden.name = "hidden".into();
        hidden.visible = false;
        d.add(hidden);
        let mut group = Element::new(0, Kind::Empty);
        group.name = "group".into();
        d.add(group);
        let html = to_html(&d);
        let r = apply(&mut d, &html).unwrap();
        assert_eq!(r, Report::default());
        assert!(d.elements.iter().any(|e| e.name == "hidden") && d.elements.iter().any(|e| e.name == "group"));
    }

    #[test]
    fn a_text_that_cannot_be_read_changes_nothing() {
        let mut d = design();
        let before = d.clone();
        for bad in ["<div class=\"mc-box\" style=\"left:1px", "<div class=\"a\">no end", "<div class=\"a\"><b>tags</b></div>", "<!-- open"] {
            assert!(apply(&mut d, bad).is_err(), "{bad}");
            assert_eq!(d, before);
        }
        // hostile values are clamped, not trusted
        let html = to_html(&d).replace("left:10px;", "left:99999999px;").replace("font-size:8px", "font-size:-5px");
        apply(&mut d, &html).unwrap();
        let b = named(&d, "Button");
        assert!(b.x <= COORD_LIMIT && b.font_size >= 1.0);
    }

    fn first_style(d: &mut Doc, html: &str) -> Report {
        apply(d, html).unwrap()
    }

    #[test]
    fn the_style_block_applies_to_every_box_of_a_class_and_the_inline_style_wins() {
        let mut d = design();
        let extra = "    <div class=\"mc-button\" style=\"left:1px;top:60px;width:50px;height:12px;\" data-name=\"Second\">x</div>\n  </div>\n</body>";
        let html = to_html(&d).replace("  </div>\n</body>", extra).replace("</style>", "  .mc-button { color: red; border-radius: 3px; font-style: italic }\n  .mc-button { text-decoration: underline }\n</style>");
        let r = first_style(&mut d, &html);
        assert_eq!(r.added, 1);
        for name in ["Button", "Second"] {
            let b = named(&d, name);
            assert_eq!((b.radius, b.italic, b.underline), (3.0, true, true), "{name}");
        }
        // the inline colour of the first button wins over the rule; the new one has no inline colour and takes the rule's
        assert_eq!(named(&d, "Button").text_color, [255, 255, 255, 255]);
        assert_eq!(named(&d, "Second").text_color, [255, 0, 0, 255]);
        // nothing else was changed by the rule
        assert_eq!(named(&d, "Button").fill, [112, 112, 112, 255]);
    }

    #[test]
    fn unsupported_css_is_reported_not_silently_dropped() {
        let _l = english();
        let mut d = design();
        let html = to_html(&d).replace("</style>", "  .mc-button > span { color: red }\n  @media (max-width: 1px) { .a { color: red } }\n  .mc-button { transform: rotate(3deg); border-radius: 50% }\n</style>");
        let r = first_style(&mut d, &html);
        let all = r.warnings.join(" | ");
        assert!(all.contains("selector '.mc-button > span'"), "{all}");
        assert!(all.contains("@media"), "{all}");
        assert!(all.contains("'transform'"), "{all}");
        assert!(all.contains("border-radius: 50%"), "{all}");
        // the generated style block alone is silent
        let mut d = design();
        let html = to_html(&d);
        assert!(first_style(&mut d, &html).warnings.is_empty());
    }

    #[test]
    fn border_shorthand_in_any_order_and_the_longhands_are_understood() {
        let mut d = design();
        let html = to_html(&d).replace("border:1px solid #000000", "border:solid red 3px");
        first_style(&mut d, &html);
        let b = named(&d, "Button");
        assert_eq!((b.stroke_w, b.stroke), (3.0, [255, 0, 0, 255]));
        let html = to_html(&d).replace("border:3px solid #ff0000", "border-width:2px;border-color:#00ff00");
        first_style(&mut d, &html);
        let b = named(&d, "Button");
        assert_eq!((b.stroke_w, b.stroke), (2.0, [0, 255, 0, 255]));
        let html = to_html(&d).replace("border:2px solid #00ff00", "border:none").replace("border-width:2px;border-color:#00ff00", "border:none");
        first_style(&mut d, &html);
        assert_eq!(named(&d, "Button").stroke_w, 0.0);
    }

    #[test]
    fn colours_entities_and_attributes_are_read_like_html() {
        assert_eq!(color("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(color("#ff000080"), Some([255, 0, 0, 128]));
        assert_eq!(color("rgb(1, 2, 3)"), Some([1, 2, 3, 255]));
        assert_eq!(color("red"), Some([255, 0, 0, 255]));
        assert_eq!(color("transparent"), Some([0, 0, 0, 0]));
        assert_eq!(color("notacolour"), None);
        assert_eq!(unesc("a &amp;&lt;&#65;&#x42;&bogus; &"), "a &<AB&bogus; &");
        let b = parse("<div class='mc-box' STYLE=\"left : 4px ; top:5px\" data-x=y>t</div>").unwrap();
        assert_eq!(b[0].style["left"], "4px");
        assert_eq!(b[0].attrs["data-x"], "y");
    }
}
