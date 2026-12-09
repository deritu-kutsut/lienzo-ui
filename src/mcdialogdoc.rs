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
pub const PIECES: [(&str, &str, Kind, &str); 8] = [
    ("text", "Dialog text", Kind::Text, "Pick what you need."),
    ("item", "Dialog item", Kind::Button, "Diamond"),
    ("image", "Dialog picture", Kind::Image, ""),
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
    if id == "text" {
        // a text has no box in the game
        e.fill = [0, 0, 0, 0];
        e.stroke_w = 0.0;
    }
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

/// Settings of the whole dialog that the editor keeps.
const SETTINGS: [&str; 11] = ["namespace", "id", "title", "type", "columns", "after", "command", "permission", "escape", "pause", "drawn"];

/// The properties of a piece that go to the model as they are.
fn keys_of(piece: &str) -> &'static [&'static str] {
    match piece {
        "text" => &["width", "if"],
        "item" => &["item", "head", "description", "width", "height", "amount", "model", "custom_model_data", "glow", "if"],
        "input_text" => &["key", "width", "initial", "max_length", "min_length", "required", "pattern", "error", "lines", "height", "if"],
        "toggle" => &["key", "width", "initial", "on_true", "on_false", "if"],
        "slider" => &["key", "width", "min", "max", "step", "initial", "if"],
        "button" => &["tooltip", "width", "permission", "validate", "actions", "if"],
        _ => &["key", "width", "if"],
    }
}

/// Copies the properties that are present from the element to the model entry.
fn copy(e: &Element, to: &mut Map<String, Value>, keys: &[&str]) {
    for k in keys {
        if let Some(v) = prop(e, k) {
            let empty = v.is_null() || v.as_str() == Some("") || v.as_array().is_some_and(Vec::is_empty);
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

/// A drawn dialog has its own look and pictures (see `mcdrawn`).
pub fn is_drawn(doc: &Doc) -> bool {
    flag(doc, "drawn") == Some(true)
}

/// The problems of a design, for the kind of dialog it is.
pub fn issues(doc: &Doc) -> Vec<mcdialog::Issue> {
    if is_drawn(doc) {
        return crate::mcdrawn::validate(doc);
    }
    let mut out = mcdialog::validate(&model(doc));
    if doc.elements.iter().any(|e| e.visible && piece_of(e) == Some("image")) {
        out.push(mcdialog::Issue { error: true, code: "image", path: "body".into(), message: "pictures need a drawn dialog (turn it on in the dialog settings)".into() });
    }
    out
}

/// The model of `mcdialog` for a design: the visible dialog elements, in the order of the layers.
pub fn model(doc: &Doc) -> Value {
    let mut out = Map::new();
    if let Some(s) = settings(doc) {
        for k in SETTINGS {
            if let Some(v) = s.get(k).filter(|v| !v.is_null() && v.as_str() != Some("")) {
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
                copy(e, &mut m, keys_of(piece));
                if is_drawn(doc) {
                    copy(e, &mut m, &["style"]);
                }
                if m.is_empty() {
                    body.push(json!(e.text));
                } else {
                    m.insert("text".into(), json!(e.text));
                    body.push(Value::Object(m));
                }
            }
            "image" => body.push(json!({ "image": e.image })),
            "item" => {
                copy(e, &mut m, keys_of(piece));
                // a player head is drawn instead of the item
                if m.contains_key("head") {
                    m.remove("item");
                }
                if !e.text.is_empty() {
                    m.insert("name".into(), json!(e.text));
                }
                body.push(Value::Object(m));
            }
            "input_text" | "options" | "toggle" | "slider" => {
                let ty = if piece == "input_text" { "text" } else { piece };
                m.insert("type".into(), json!(ty));
                m.insert("label".into(), json!(e.text));
                copy(e, &mut m, keys_of(piece));
                if piece == "options" {
                    m.insert("options".into(), Value::Array(options_of(e)));
                }
                inputs.push(Value::Object(m));
            }
            "button" => {
                m.insert("label".into(), json!(e.text));
                copy(e, &mut m, keys_of(piece));
                if is_drawn(doc) {
                    copy(e, &mut m, &["look"]);
                }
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
    if is_drawn(doc) {
        return crate::mcdrawn::compile(doc);
    }
    if let Some(i) = issues(doc).into_iter().find(|i| i.code == "image") {
        return Err(vec![i]);
    }
    mcdialog::compile(&model(doc))
}

/// What the player has chosen in Try it, by input key.
pub type Values = std::collections::BTreeMap<String, String>;

fn text_prop(e: &Element, key: &str) -> String {
    match prop(e, key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(v) => v.to_string(),
    }
}

/// The values the dialog opens with.
pub fn initial_values(doc: &Doc) -> Values {
    let mut out = Values::new();
    for e in doc.elements.iter().filter(|e| e.visible) {
        let value = match piece_of(e) {
            Some("input_text") => text_prop(e, "initial"),
            Some("toggle") => prop(e, "initial").and_then(Value::as_bool).unwrap_or(false).to_string(),
            Some("slider") => prop(e, "initial").or_else(|| prop(e, "min")).and_then(Value::as_f64).unwrap_or(0.0).to_string(),
            Some("options") => {
                let all = options_of(e);
                let first = all.iter().find(|o| o["initial"] == json!(true)).or_else(|| all.first());
                first.and_then(|o| o["id"].as_str()).unwrap_or("").to_string()
            }
            _ => continue,
        };
        out.insert(text_prop(e, "key"), value);
    }
    out
}

/// The text of an input as Try it shows it: its label and the current value.
pub fn shown_text(e: &Element, values: &Values) -> String {
    let value = values.get(&text_prop(e, "key")).cloned().unwrap_or_default();
    match piece_of(e) {
        Some("toggle") => format!("{}: {}", e.text, if value == "true" { "ON" } else { "OFF" }),
        Some("slider") => format!("{}: {value}", e.text),
        Some("options") => format!("{}: {}", e.text, option_text(e, &value)),
        _ => e.text.clone(),
    }
}

fn option_text(e: &Element, id: &str) -> String {
    options_of(e).iter().find(|o| o["id"] == json!(id)).and_then(|o| o["text"].as_str()).unwrap_or(id).to_string()
}

/// Where the handle of a slider is: 0 = minimum, 1 = maximum.
pub fn fraction(e: &Element, values: &Values) -> f32 {
    let num = |k: &str| prop(e, k).and_then(Value::as_f64);
    let (lo, hi) = (num("min").unwrap_or(0.0), num("max").unwrap_or(1.0));
    let now = values.get(&text_prop(e, "key")).and_then(|v| v.parse::<f64>().ok()).unwrap_or(lo);
    if hi > lo {
        ((now - lo) / (hi - lo)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

/// A click on an input: a toggle flips, options go to the next one, a slider jumps to `at` (0 = left end, 1 = right).
pub fn interact(e: &Element, values: &mut Values, at: f32) {
    let key = text_prop(e, "key");
    let now = values.get(&key).cloned().unwrap_or_default();
    let next = match piece_of(e) {
        Some("toggle") => (now != "true").to_string(),
        Some("options") => {
            let ids: Vec<String> = options_of(e).iter().filter_map(|o| o["id"].as_str().map(str::to_string)).collect();
            let i = ids.iter().position(|id| *id == now).map_or(0, |i| i + 1);
            let Some(id) = ids.get(i % ids.len().max(1)) else { return };
            id.clone()
        }
        Some("slider") => {
            let num = |k: &str, d: f64| prop(e, k).and_then(Value::as_f64).unwrap_or(d);
            let (lo, hi, step) = (num("min", 0.0), num("max", 1.0), num("step", 1.0));
            if !(hi > lo && step > 0.0) {
                return;
            }
            (lo + ((hi - lo) * at.clamp(0.0, 1.0) as f64 / step).round() * step).min(hi).to_string()
        }
        _ => return,
    };
    values.insert(key, next);
}

/// The text input that stops a press, as Dialog Engine would: `required` and `min_length` (`pattern` is a Java regex
/// and is only checked by the server). The exit button and a button with `validate: false` skip the checks.
pub fn failed_check(doc: &Doc, button: &Element, values: &Values) -> Option<String> {
    if prop(button, "validate") == Some(&json!(false)) || text_prop(button, "role") == "exit" {
        return None;
    }
    doc.elements.iter().filter(|e| e.visible && piece_of(e) == Some("input_text")).find_map(|e| {
        let value = values.get(&text_prop(e, "key")).map(String::as_str).unwrap_or("");
        let required = prop(e, "required") == Some(&json!(true)) && value.trim().is_empty();
        let short = prop(e, "min_length").and_then(Value::as_u64).is_some_and(|n| (value.chars().count() as u64) < n);
        (required || short).then(|| {
            let error = text_prop(e, "error");
            plain(if error.is_empty() { &e.text } else { &error })
        })
    })
}

/// What a button would run, with `{key}` and `{key.label}` replaced by what the player chose. Nothing is executed.
pub fn button_actions(doc: &Doc, button: &Element, values: &Values) -> Vec<String> {
    let mut lines: Vec<String> = prop(button, "actions").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|l| !l.trim().is_empty()).map(str::to_string).collect();
    for line in &mut lines {
        for e in &doc.elements {
            let key = text_prop(e, "key");
            let Some(value) = values.get(&key).filter(|_| piece_of(e).is_some() && !key.is_empty()) else { continue };
            let label = if piece_of(e) == Some("options") { option_text(e, value) } else { value.clone() };
            *line = line.replace(&format!("{{{key}.label}}"), &label).replace(&format!("{{{key}}}"), value).replace(&format!("{{{key}|raw}}"), value);
        }
    }
    lines
}

/// A design made from a dialog model (what an assistant writes). A model with errors, or with something the editor
/// cannot keep, is refused: nothing is dropped in silence.
pub fn from_model(model: &Value) -> Result<Doc, Vec<String>> {
    let errors: Vec<String> = mcdialog::validate(model).iter().filter(|i| i.error).map(|i| format!("{}: {}", i.path, i.message)).collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    let Some(m) = model.as_object() else { return Err(vec!["The model must be an object".into()]) };
    let mut lost = Vec::new();
    let mut check = |o: &Map<String, Value>, at: &str, known: &[&str]| {
        lost.extend(o.keys().filter(|k| !known.contains(&k.as_str())).map(|k| format!("{at}{k}: the editor does not support it")));
    };
    let mut top = SETTINGS.to_vec();
    top.extend(["body", "inputs", "buttons", "confirm", "cancel", "exit"]);
    check(m, "", &top);

    let mut doc = Doc::empty(WIDTH, HEIGHT);
    enable(&mut doc);
    for k in SETTINGS {
        if let Some(v) = m.get(k) {
            set_setting(&mut doc, k, v.clone());
        }
    }
    let list = |k: &str| m.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    // a new piece with only the properties of the model (the sample ones are removed)
    let make = |piece: &str, text: &str, o: &Map<String, Value>, keys: &[&str]| {
        let mut e = new_element(piece).expect("known piece");
        e.text = text.to_string();
        let mut data = Map::new();
        data.insert(MARKER.into(), json!(piece));
        data.extend(keys.iter().filter_map(|k| o.get(*k).map(|v| ((*k).to_string(), v.clone()))));
        e.targets.insert(TARGET.into(), Value::Object(data));
        e
    };
    let str_of = |o: &Map<String, Value>, k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();

    for (i, b) in list("body").iter().enumerate() {
        let at = format!("body[{i}].");
        match b {
            Value::String(s) => {
                doc.add(make("text", s, &Map::new(), &[]));
            }
            Value::Object(o) if o.contains_key("item") || o.contains_key("head") => {
                let mut known = vec!["name"];
                known.extend_from_slice(keys_of("item"));
                check(o, &at, &known);
                doc.add(make("item", &str_of(o, "name"), o, keys_of("item")));
            }
            Value::Object(o) if o.contains_key("image") => {
                check(o, &at, &["image"]);
                let mut e = make("image", "", o, &[]);
                e.image = str_of(o, "image");
                doc.add(e);
            }
            Value::Object(o) => {
                let mut known = vec!["text", "style"];
                known.extend_from_slice(keys_of("text"));
                check(o, &at, &known);
                let text = match o.get("text") {
                    Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
                    _ => str_of(o, "text"),
                };
                doc.add(make("text", &text, o, &["width", "if", "style"]));
            }
            _ => {}
        }
    }
    for (i, v) in list("inputs").iter().enumerate() {
        let Some(o) = v.as_object() else { continue };
        let at = format!("inputs[{i}].");
        let ty = str_of(o, "type");
        let piece = match ty.as_str() {
            "text" => "input_text",
            "toggle" => "toggle",
            "slider" => "slider",
            _ => "options",
        };
        let keys = keys_of(piece);
        let mut known = vec!["type", "label"];
        known.extend_from_slice(keys);
        if piece == "options" {
            known.push("options");
        }
        check(o, &at, &known);
        let mut e = make(piece, &str_of(o, "label"), o, keys);
        if piece == "options" {
            let mut lines = Vec::new();
            for (j, opt) in o.get("options").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_object).enumerate() {
                check(opt, &format!("{at}options[{j}]."), &["id", "text", "initial"]);
                lines.push(format!("{}={}", str_of(opt, "id"), str_of(opt, "text")));
                if opt.get("initial") == Some(&json!(true)) {
                    crate::components::set(&mut e, "initial", json!(str_of(opt, "id")));
                }
            }
            crate::components::set(&mut e, "options", json!(lines));
        }
        doc.add(e);
    }
    let mut buttons: Vec<(String, &str, Value)> = list("buttons").into_iter().enumerate().map(|(i, v)| (format!("buttons[{i}]."), "button", v)).collect();
    for role in ["confirm", "cancel", "exit"] {
        if let Some(v) = m.get(role) {
            buttons.push((format!("{role}."), role, v.clone()));
        }
    }
    for (at, role, v) in buttons {
        let Some(o) = v.as_object() else { continue };
        let mut keys = keys_of("button").to_vec();
        keys.push("look");
        let mut known = vec!["label"];
        known.extend_from_slice(&keys);
        check(o, &at, &known);
        let mut e = make("button", &str_of(o, "label"), o, &keys);
        crate::components::set(&mut e, "role", json!(role));
        doc.add(e);
    }
    if !lost.is_empty() {
        return Err(lost);
    }
    sync(&mut doc);
    Ok(doc)
}

/// What the command line and the assistants read about a dialog design.
pub fn report(doc: &Doc) -> Value {
    let model = model(doc);
    let issues: Vec<Value> = issues(doc).iter().map(|i| json!({ "error": i.error, "path": i.path, "message": i.message })).collect();
    let compiled = compile(doc).ok();
    json!({ "model": model, "issues": issues, "path": compiled.as_ref().map(|c| &c.path), "open_id": compiled.as_ref().map(|c| &c.open_id), "yaml": compiled.as_ref().map(|c| &c.yaml) })
}

/// Size of the preview in GUI pixels (a 16:9 screen), measured against the vanilla client 1.21.11.
pub const WIDTH: f32 = 427.0;
pub const HEIGHT: f32 = 240.0;
/// Header with the title and footer with the exit button.
const BAND: f32 = 33.0;
const ROW: f32 = 20.0;
/// Between two entries, and between two buttons.
const SPACE: f32 = 10.0;
const GAP: f32 = 4.0;

/// Height of the box of a text input: one line, or a text area with `height` or `lines`.
pub fn input_box_height(e: &Element) -> f32 {
    let num = |k: &str| prop(e, k).and_then(Value::as_f64).map(|n| n as f32).filter(|n| *n > 0.0);
    let area = num("height").or_else(|| num("lines").filter(|n| *n > 1.0).map(|n| n * 9.0 + 8.0));
    area.map_or(ROW, |h| h.clamp(ROW, 512.0))
}

/// Size of a picture on the screen: its own pixels, narrowed to the sheet. Read once per file.
fn picture_size(name: &str) -> (f32, f32) {
    thread_local!(static SIZES: std::cell::RefCell<std::collections::HashMap<String, (f32, f32)>> = Default::default());
    if name.is_empty() {
        return (200.0, 48.0);
    }
    if let Some(s) = SIZES.with(|c| c.borrow().get(name).copied()) {
        return s;
    }
    let path = crate::library::resolve_image(name);
    let Some((w, h)) = (path != crate::library::blocked_path()).then(|| crate::library::image_size(&path)).flatten() else { return (200.0, 48.0) };
    let k = (crate::mcdrawn::CONTENT / w.max(1) as f32).min(1.0);
    let size = (w as f32 * k, h as f32 * k);
    SIZES.with(|c| c.borrow_mut().insert(name.to_string(), size));
    size
}

fn row_height(e: &Element) -> f32 {
    match piece_of(e) {
        // a text keeps its own height (it grows with its lines)
        Some("text") => e.h.max(9.0),
        Some("item") => 16.0,
        Some("image") => picture_size(&e.image).1,
        // the label above the box
        Some("input_text") => input_box_height(e) + 13.0,
        Some("toggle") => 17.0,
        _ => ROW,
    }
}

/// Places the dialog elements as the game does: body, inputs and buttons in columns under the title, the exit button
/// in the footer. Returns the height of the screen. The font differs, so it is close to the game, not identical.
pub fn arrange(doc: &mut Doc) -> f32 {
    let columns = columns(doc) as usize;
    let drawn = is_drawn(doc);
    // 0 = body, 1 = inputs, 2 = buttons
    let group = |e: &Element| match piece_of(e)? {
        "text" | "item" | "image" => Some(0),
        "button" if prop(e, "role").and_then(Value::as_str) == Some("exit") => Some(3),
        "button" => Some(2),
        _ => Some(1),
    };
    let width_of = |e: &Element, in_row: usize| {
        if piece_of(e) == Some("image") {
            return picture_size(&e.image).0;
        }
        // the buttons of a drawn dialog share the width of the sheet
        if drawn && piece_of(e) == Some("button") && prop(e, "role").and_then(Value::as_str) != Some("exit") {
            return (crate::mcdrawn::CONTENT - 12.0 - GAP * (in_row as f32 - 1.0)) / in_row as f32;
        }
        let default = if piece_of(e) == Some("button") { 150.0 } else { 200.0 };
        let w = prop(e, "width").and_then(Value::as_f64).map_or(default, |w| w as f32);
        w.clamp(1.0, (WIDTH - GAP * (in_row as f32 + 1.0)) / in_row as f32)
    };
    let in_group = |doc: &Doc, g: i32| -> Vec<usize> { (0..doc.elements.len()).filter(|&i| doc.elements[i].visible && group(&doc.elements[i]) == Some(g)).collect() };

    // rows from the top of the content, then moved down together
    let mut rows: Vec<(Vec<usize>, f32, f32)> = Vec::new();
    let mut y = 0.0;
    for g in 0..3 {
        let ids = in_group(doc, g);
        let per_row = if g == 2 { columns } else { 1 };
        for row in ids.chunks(per_row) {
            let height = row.iter().map(|&i| row_height(&doc.elements[i])).fold(0.0, f32::max);
            rows.push((row.to_vec(), y, height));
            y += height + if g == 2 { GAP } else { SPACE };
        }
        if g == 2 && !ids.is_empty() {
            y += SPACE - GAP;
        }
    }
    let content = (y - SPACE).max(0.0);
    let screen = (content + 2.0 * BAND + SPACE).max(HEIGHT);
    // the game puts the content a quarter of the way down the free space
    let top = BAND + (screen - 2.0 * BAND - content) * 0.25;
    for &i in &in_group(doc, 3) {
        rows.push((vec![i], screen - top - 27.0, ROW));
    }
    for (row, y, height) in rows {
        let widths: Vec<f32> = row.iter().map(|&i| width_of(&doc.elements[i], row.len())).collect();
        let mut x = (WIDTH - widths.iter().sum::<f32>() - GAP * (row.len() as f32 - 1.0)) / 2.0;
        for (&i, w) in row.iter().zip(widths) {
            let e = &mut doc.elements[i];
            (e.x, e.y, e.w, e.h) = (x, top + y, w, height);
            e.parent = None;
            x += w + GAP;
        }
    }
    screen
}

/// A MiniMessage text as pieces with their colour (`None` = the default). Other tags are removed.
pub fn spans(text: &str) -> Vec<(String, Option<[u8; 3]>)> {
    const NAMES: [(&str, u32); 16] = [
        ("black", 0x000000), ("dark_blue", 0x0000AA), ("dark_green", 0x00AA00), ("dark_aqua", 0x00AAAA), ("dark_red", 0xAA0000), ("dark_purple", 0xAA00AA), ("gold", 0xFFAA00), ("gray", 0xAAAAAA),
        ("dark_gray", 0x555555), ("blue", 0x5555FF), ("green", 0x55FF55), ("aqua", 0x55FFFF), ("red", 0xFF5555), ("light_purple", 0xFF55FF), ("yellow", 0xFFFF55), ("white", 0xFFFFFF),
    ];
    let colour = |name: &str| {
        let hex = name.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
        let n = hex.or_else(|| NAMES.iter().find(|c| c.0 == name).map(|c| c.1))?;
        Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
    };
    let mut out: Vec<(String, Option<[u8; 3]>)> = Vec::new();
    let mut stack: Vec<[u8; 3]> = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(ch) = rest.chars().next() {
        let tag = rest.strip_prefix('<').and_then(|r| r.find('>').map(|end| &r[..end])).filter(|t| t.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '#' | '/' | '!')) && !t.contains('<'));
        let Some(tag) = tag else {
            plain.push(ch);
            rest = &rest[ch.len_utf8()..];
            continue;
        };
        rest = &rest[tag.len() + 2..];
        let before = stack.last().copied();
        if let Some(closed) = tag.strip_prefix('/') {
            if colour(closed).is_some() {
                stack.pop();
            }
        } else if tag == "reset" {
            stack.clear();
        } else if let Some(c) = colour(tag) {
            stack.push(c);
        }
        if stack.last().copied() != before && !plain.is_empty() {
            out.push((std::mem::take(&mut plain), before));
        }
    }
    if !plain.is_empty() {
        out.push((plain, stack.last().copied()));
    }
    out
}

/// The text without its tags.
pub fn plain(text: &str) -> String {
    spans(text).into_iter().map(|s| s.0).collect()
}

/// Keeps a dialog design laid out: called at the end of every frame. Does nothing for other designs.
pub fn sync(doc: &mut Doc) {
    if !is_dialog(doc) {
        return;
    }
    let used = arrange(doc);
    (doc.width, doc.height) = (WIDTH, used);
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

pub fn flag(doc: &Doc, key: &str) -> Option<bool> {
    settings(doc)?.get(key)?.as_bool()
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
    fn a_model_becomes_a_design_and_comes_back_the_same() {
        let m = json!({
            "namespace": "shop", "id": "buy", "title": "Shop", "columns": 1,
            "body": ["Pick", { "item": "diamond", "name": "Diamond" }],
            "inputs": [
                { "type": "slider", "label": "Amount", "key": "amount", "min": 1, "max": 64, "initial": 16 },
                { "type": "options", "label": "Product", "key": "item", "options": [{ "id": "a", "text": "A" }, { "id": "b", "text": "B", "initial": true }] }
            ],
            "buttons": [{ "label": "Buy", "actions": ["[message] {amount} of {item.label}", "[close]"] }],
            "exit": { "label": "Close" }
        });
        let d = from_model(&m).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(model(&d), m);
        let mut bad = m.clone();
        bad["lists"] = json!({});
        bad["body"][1]["for_each"] = json!("x");
        let lost = from_model(&bad).unwrap_err().join(" ");
        assert!(lost.contains("lists") && lost.contains("body[1].for_each"), "{lost}");
    }

    #[test]
    fn try_it_changes_the_values_and_fills_the_actions() {
        let mut d = design(&["slider", "options", "toggle", "button"]);
        d.elements[3].targets.get_mut(TARGET).unwrap()["actions"] = json!(["[message] {amount} {choice.label} {confirm}"]);
        let mut v = initial_values(&d);
        assert_eq!((v["amount"].as_str(), v["choice"].as_str(), v["confirm"].as_str()), ("1", "diamond", "false"));
        interact(&d.elements[0], &mut v, 1.0);
        interact(&d.elements[1], &mut v, 0.0);
        interact(&d.elements[2], &mut v, 0.0);
        assert_eq!(button_actions(&d, &d.elements[3], &v), vec!["[message] 64 Emerald true"]);
        interact(&d.elements[1], &mut v, 0.0);
        assert_eq!(v["choice"], "diamond");
        assert_eq!(shown_text(&d.elements[2], &v), "Confirm: ON");
        assert_eq!(fraction(&d.elements[0], &v), 1.0);
        v.insert("amount".into(), "not a number".into());
        assert_eq!(fraction(&d.elements[0], &v), 0.0);
    }

    #[test]
    fn mini_message_colours_are_read_and_other_tags_removed() {
        assert_eq!(spans("<gold><bold>Shop</gold> now"), vec![("Shop".into(), Some([255, 170, 0])), (" now".into(), None)]);
        assert_eq!(plain("a < b <#00ff00>c<reset> d <3"), "a < b c d <3");
        assert_eq!(spans("<#00ff00>x"), vec![("x".into(), Some([0, 255, 0]))]);
    }

    #[test]
    fn the_optional_keys_of_the_format_survive_the_round_trip() {
        let m = json!({
            "namespace": "a", "id": "b", "title": "T", "columns": 2, "escape": false, "pause": true,
            "body": [{ "text": "x", "if": "perm:a.b" }, { "head": "{player}", "description": "d" }, { "item": "paper", "model": "nexo:ruby", "glow": true, "amount": 3, "custom_model_data": 7 }],
            "inputs": [
                { "type": "text", "label": "Why", "key": "why", "lines": 3, "required": true, "min_length": 4, "error": "<red>Tell us more", "if": "!{muted}" },
                { "type": "toggle", "label": "Ok", "key": "ok", "on_true": "yes", "on_false": "no" }
            ],
            "buttons": [{ "label": "Send", "actions": ["[close]"] }, { "label": "Skip", "validate": false, "actions": ["[close]"] }]
        });
        let d = from_model(&m).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(model(&d), m);
        let yaml = compile(&d).unwrap().yaml;
        for line in ["escape: false", "pause: true", "min-length: 4", "on-true: \"yes\"", "custom-model-data: 7", "validate: false", "head: \"{player}\""] {
            assert!(yaml.contains(line), "{line} in\n{yaml}");
        }
        let button = |text: &str| d.elements.iter().find(|e| e.text == text).unwrap();
        let mut values = initial_values(&d);
        assert_eq!(failed_check(&d, button("Send"), &values).as_deref(), Some("Tell us more"));
        assert_eq!(failed_check(&d, button("Skip"), &values), None);
        values.insert("why".into(), "because".into());
        assert_eq!(failed_check(&d, button("Send"), &values), None);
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
