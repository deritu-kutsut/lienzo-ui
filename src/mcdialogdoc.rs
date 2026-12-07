//! Target profile `minecraft.dialog`: a design as a Minecraft dialog.
//!
//! A dialog has no free positions, so the order of the elements (the layers panel) is the order on screen. The design
//! stores its settings in `Doc.targets["minecraft"]` (`{ "profile": "dialog", "namespace": "lienzo", "id": "dialog",
//! "title": "Shop", "columns": 2, "type": "confirmation" }`) and each element says what it is in
//! `targets.minecraft.dialog`. The key is not `component`, so the inventory component registry ignores these elements.
//! [`model`] builds the JSON model of `mcdialog`, which checks it and writes the YAML; [`arrange`] places the elements
//! the way the preview shows them. Pure functions, no UI.

use crate::mcdialog;
use crate::model::{Doc, Element, Kind};
use serde_json::{json, Map, Value};

const TARGET: &str = crate::components::TARGET;
const MARKER: &str = "dialog";
pub const PROFILE_KEY: &str = "dialog";

/// The pieces of a dialog: id, label in the palette, base kind (what other engines export) and default text.
pub const PIECES: [(&str, &str, Kind, &str); 7] = [
    ("text", "Dialog text", Kind::Text, "Pick what you need."),
    ("item", "Dialog item", Kind::Button, "Diamond"),
    ("input_text", "Dialog text input", Kind::Button, "Name"),
    ("options", "Dialog options", Kind::Button, "Product"),
    ("toggle", "Dialog toggle", Kind::Button, "Confirm"),
    ("slider", "Dialog slider", Kind::Button, "Amount"),
    ("button", "Dialog button", Kind::Button, "Close"),
];

fn settings(doc: &Doc) -> Option<&Map<String, Value>> {
    doc.targets.get(TARGET)?.as_object()
}

pub fn is_dialog(doc: &Doc) -> bool {
    settings(doc).and_then(|s| s.get("profile")).and_then(Value::as_str) == Some(PROFILE_KEY)
}

/// Turns the profile on, keeping any other key of `targets.minecraft`.
pub fn enable(doc: &mut Doc) {
    // the darkened world behind a dialog, so its white text is readable
    doc.background = [32, 32, 32, 255];
    let entry = doc.targets.entry(TARGET.into()).or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(m) = entry.as_object_mut() {
        m.insert("profile".into(), json!(PROFILE_KEY));
        for (k, v) in [("namespace", "lienzo"), ("id", "dialog"), ("title", "Dialog")] {
            m.entry(k).or_insert_with(|| json!(v));
        }
        // written to the file, so the preview and the game agree
        m.entry("columns").or_insert_with(|| json!(2));
    }
}

/// What the element is in a dialog, if anything.
pub fn piece_of(e: &Element) -> Option<&str> {
    e.targets.get(TARGET)?.get(MARKER)?.as_str()
}

fn prop<'a>(e: &'a Element, key: &str) -> Option<&'a Value> {
    e.targets.get(TARGET)?.get(key)
}

/// A new element of a piece, with the properties that make it valid.
pub fn new_element(id: &str) -> Option<Element> {
    let &(id, label, kind, text) = PIECES.iter().find(|p| p.0 == id)?;
    let mut e = Element::new(0, kind);
    e.name = label.into();
    e.text = text.into();
    // GUI pixels, like the game: white text on grey controls
    (e.w, e.h) = (if id == "button" { 150.0 } else { 200.0 }, ROW);
    e.font_size = 8.0;
    e.text_color = [255, 255, 255, 255];
    e.radius = 0.0;
    e.stroke_w = 1.0;
    e.stroke = [0, 0, 0, 255];
    e.fill = if id == "button" { [111, 111, 111, 255] } else { [40, 40, 40, 255] };
    let data = match id {
        "item" => json!({ "item": "diamond" }),
        "input_text" => json!({ "key": "name", "max_length": 32 }),
        "options" => json!({ "key": "choice", "options": ["diamond=Diamond", "emerald=Emerald"] }),
        "toggle" => json!({ "key": "confirm", "initial": false }),
        "slider" => json!({ "key": "amount", "min": 1, "max": 64, "step": 1, "initial": 1 }),
        "button" => json!({ "role": "button", "actions": ["[close]"] }),
        _ => json!({}),
    };
    let mut m = data.as_object().cloned().unwrap_or_default();
    m.insert(MARKER.into(), json!(id));
    e.targets.insert(TARGET.into(), Value::Object(m));
    Some(e)
}

/// Copies the properties that are present from the element to the model entry.
fn copy(e: &Element, to: &mut Map<String, Value>, keys: &[&str]) {
    for k in keys {
        if let Some(v) = prop(e, k) {
            let empty = v.as_str() == Some("") || v.as_array().is_some_and(Vec::is_empty);
            if !empty {
                to.insert((*k).into(), v.clone());
            }
        }
    }
}

/// `id=Text` lines → the options of the model. A line without `=` is both id and text, in lowercase for the id.
fn options_of(e: &Element) -> Vec<Value> {
    let initial = prop(e, "initial").and_then(Value::as_str);
    prop(e, "options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (id, text) = match line.split_once('=') {
                Some((id, text)) => (id.trim().to_string(), text.trim().to_string()),
                None => (line.trim().to_lowercase().replace(' ', "_"), line.trim().to_string()),
            };
            let mut o = json!({ "id": id, "text": text });
            if initial == Some(id.as_str()) {
                o["initial"] = json!(true);
            }
            o
        })
        .collect()
}

/// The model of `mcdialog` for a design: the visible dialog elements, in the order of the layers.
pub fn model(doc: &Doc) -> Value {
    let mut out = Map::new();
    if let Some(s) = settings(doc) {
        for k in ["namespace", "id", "title", "type", "columns", "after", "command", "permission"] {
            if let Some(v) = s.get(k).filter(|v| v.as_str() != Some("")) {
                out.insert(k.into(), v.clone());
            }
        }
    }
    let (mut body, mut inputs, mut buttons) = (Vec::new(), Vec::new(), Vec::new());
    for e in doc.elements.iter().filter(|e| e.visible) {
        let Some(piece) = piece_of(e) else { continue };
        let mut m = Map::new();
        match piece {
            "text" => {
                copy(e, &mut m, &["width"]);
                if m.is_empty() {
                    body.push(json!(e.text));
                } else {
                    m.insert("text".into(), json!(e.text));
                    body.push(Value::Object(m));
                }
            }
            "item" => {
                copy(e, &mut m, &["item", "description", "width", "height"]);
                if !e.text.is_empty() {
                    m.insert("name".into(), json!(e.text));
                }
                body.push(Value::Object(m));
            }
            "input_text" | "options" | "toggle" | "slider" => {
                let ty = if piece == "input_text" { "text" } else { piece };
                m.insert("type".into(), json!(ty));
                m.insert("label".into(), json!(e.text));
                copy(e, &mut m, &["key", "width"]);
                match piece {
                    "input_text" => copy(e, &mut m, &["initial", "max_length", "required", "pattern"]),
                    "options" => {
                        m.insert("options".into(), Value::Array(options_of(e)));
                    }
                    "toggle" => copy(e, &mut m, &["initial"]),
                    _ => copy(e, &mut m, &["min", "max", "step", "initial"]),
                }
                inputs.push(Value::Object(m));
            }
            "button" => {
                m.insert("label".into(), json!(e.text));
                copy(e, &mut m, &["tooltip", "width", "permission", "actions"]);
                match prop(e, "role").and_then(Value::as_str) {
                    Some(role @ ("confirm" | "cancel" | "exit")) => {
                        out.insert(role.into(), Value::Object(m));
                    }
                    _ => buttons.push(Value::Object(m)),
                }
            }
            _ => {}
        }
    }
    for (k, list) in [("body", body), ("inputs", inputs), ("buttons", buttons)] {
        if !list.is_empty() {
            out.insert(k.into(), Value::Array(list));
        }
    }
    Value::Object(out)
}

/// Checks and compiles the design with the rules of `mcdialog`.
pub fn compile(doc: &Doc) -> Result<mcdialog::Compiled, Vec<mcdialog::Issue>> {
    mcdialog::compile(&model(doc))
}

/// Width of the preview and sizes of its rows, in GUI pixels.
pub const WIDTH: f32 = 320.0;
const ROW: f32 = 20.0;
const GAP: f32 = 4.0;

/// Places the dialog elements as the preview shows them: body, then inputs, then the buttons in columns, the exit
/// button last. Returns the height used. It is an approximation of the vanilla screen, not a copy of it.
pub fn arrange(doc: &mut Doc) -> f32 {
    let columns = settings(doc).and_then(|s| s.get("columns")).and_then(Value::as_i64).unwrap_or(2).clamp(1, 4) as usize;
    // 0 = body, 1 = inputs, 2 = buttons, 3 = exit
    let group = |e: &Element| match piece_of(e)? {
        "text" | "item" => Some(0),
        "button" if prop(e, "role").and_then(Value::as_str) == Some("exit") => Some(3),
        "button" => Some(2),
        _ => Some(1),
    };
    let mut y = 28.0; // under the title
    for g in 0..4 {
        let ids: Vec<usize> = (0..doc.elements.len()).filter(|&i| doc.elements[i].visible && group(&doc.elements[i]) == Some(g)).collect();
        let per_row = if g == 2 { columns } else { 1 };
        for row in ids.chunks(per_row) {
            // a text keeps its own height (it grows with its lines)
            let height = row.iter().map(|&i| if piece_of(&doc.elements[i]) == Some("text") { doc.elements[i].h.max(8.0) } else { ROW }).fold(8.0, f32::max);
            let widths: Vec<f32> = row
                .iter()
                .map(|&i| {
                    let default = if g >= 2 { 150.0 } else { 200.0 };
                    let w = prop(&doc.elements[i], "width").and_then(Value::as_f64).map_or(default, |w| w as f32);
                    w.clamp(1.0, (WIDTH - GAP * (row.len() as f32 + 1.0)) / row.len() as f32)
                })
                .collect();
            let mut x = (WIDTH - widths.iter().sum::<f32>() - GAP * (row.len() as f32 - 1.0)) / 2.0;
            for (&i, w) in row.iter().zip(widths) {
                let e = &mut doc.elements[i];
                (e.x, e.y, e.w, e.h) = (x, y, w, height);
                e.parent = None;
                x += w + GAP;
            }
            y += height + GAP;
        }
    }
    y
}

/// Keeps a dialog design laid out: called at the end of every frame. Does nothing for other designs.
pub fn sync(doc: &mut Doc) {
    if !is_dialog(doc) {
        return;
    }
    let used = arrange(doc);
    (doc.width, doc.height) = (WIDTH, (used + 8.0).max(180.0));
}

/// The pieces as palette tiles: label and a new element.
pub fn palette() -> Vec<(&'static str, Element)> {
    PIECES.iter().filter_map(|p| new_element(p.0).map(|e| (p.1, e))).collect()
}

/// A setting of the dialog as text (empty when absent).
pub fn setting(doc: &Doc, key: &str) -> String {
    settings(doc).and_then(|s| s.get(key)).and_then(Value::as_str).unwrap_or("").to_string()
}

pub fn columns(doc: &Doc) -> i64 {
    settings(doc).and_then(|s| s.get("columns")).and_then(Value::as_i64).unwrap_or(2).clamp(1, 4)
}

pub fn set_setting(doc: &mut Doc, key: &str, v: Value) {
    if let Some(m) = doc.targets.get_mut(TARGET).and_then(Value::as_object_mut) {
        m.insert(key.into(), v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn design(pieces: &[&str]) -> Doc {
        let mut d = Doc::empty(WIDTH, 240.0);
        enable(&mut d);
        for p in pieces {
            d.add(new_element(p).unwrap());
        }
        d
    }

    /// Writes an example design and exports it into a server folder:
    /// `LIENZO_DIALOG_EXAMPLE=<file> LIENZO_DIALOG_OUT=<server folder> cargo test write_the_dialog_example -- --ignored`.
    #[test]
    #[ignore]
    fn write_the_dialog_example() {
        let (Some(file), Some(server)) = (std::env::var_os("LIENZO_DIALOG_EXAMPLE"), std::env::var_os("LIENZO_DIALOG_OUT")) else { return };
        let mut d = design(&["text", "item", "input_text", "options", "toggle", "slider", "button", "button", "button"]);
        d.elements[6].text = "Buy".into();
        d.elements[7].text = "Cancel".into();
        d.elements[8].targets.get_mut(TARGET).unwrap()["role"] = json!("exit");
        sync(&mut d);
        std::fs::write(file, serde_json::to_string_pretty(&d).unwrap()).unwrap();
        let plan = crate::export::minecraft::write_minecraft_package_plan(&d, std::path::Path::new(&server), false).unwrap();
        println!("{:?}", plan.iter().map(|(p, _)| p).collect::<Vec<_>>());
    }

    #[test]
    fn every_piece_compiles_as_it_is_added() {
        let d = design(&["text", "item", "input_text", "options", "toggle", "slider", "button"]);
        let c = compile(&d).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(c.open_id, "lienzo:dialog");
        let m = model(&d);
        assert_eq!(m["body"].as_array().unwrap().len(), 2);
        assert_eq!(m["inputs"].as_array().unwrap().len(), 4);
        assert_eq!(m["inputs"][0]["type"], "text");
        assert_eq!(m["buttons"][0]["label"], "Close");
    }

    #[test]
    fn the_order_of_the_layers_is_the_order_of_the_dialog() {
        let mut d = design(&["text", "text"]);
        d.elements[0].text = "first".into();
        d.elements[1].text = "second".into();
        assert_eq!(model(&d)["body"], json!(["first", "second"]));
        d.elements.swap(0, 1);
        assert_eq!(model(&d)["body"], json!(["second", "first"]));
        d.elements[0].visible = false;
        assert_eq!(model(&d)["body"], json!(["first"]));
    }

    #[test]
    fn roles_make_a_confirmation() {
        let mut d = design(&["button", "button"]);
        d.targets.get_mut(TARGET).unwrap()["type"] = json!("confirmation");
        d.elements[0].targets.get_mut(TARGET).unwrap()["role"] = json!("confirm");
        d.elements[1].targets.get_mut(TARGET).unwrap()["role"] = json!("cancel");
        let m = model(&d);
        assert!(m["confirm"].is_object() && m["cancel"].is_object() && m.get("buttons").is_none());
        assert!(compile(&d).is_ok());
    }

    #[test]
    fn buttons_are_arranged_in_columns_and_the_exit_goes_last() {
        let mut d = design(&["button", "button", "button", "text"]);
        d.elements[0].targets.get_mut(TARGET).unwrap()["role"] = json!("exit");
        arrange(&mut d);
        let (exit, a, b, text) = (&d.elements[0], &d.elements[1], &d.elements[2], &d.elements[3]);
        assert!(text.y < a.y && a.y == b.y && a.x < b.x && exit.y > a.y);
        assert!(b.x + b.w <= WIDTH && a.x >= 0.0);
    }

    #[test]
    fn dialog_pieces_are_not_inventory_components() {
        for p in PIECES {
            let e = new_element(p.0).unwrap();
            assert_eq!(piece_of(&e), Some(p.0));
            assert!(crate::components::marker(&e).is_none());
        }
        let d = design(&["button"]);
        assert!(is_dialog(&d) && crate::mcprofile::of_doc(&d).is_none());
    }
}
