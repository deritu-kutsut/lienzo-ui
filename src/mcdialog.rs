//! Minecraft dialogs (the native screens of Minecraft 1.21.6+ that the plugin Dialog Engine opens): the model, its checks
//! and the YAML that Dialog Engine reads. Port of `packages/standard-dialog` of the project ai-interface-designer (the
//! "Standard Dialog" model and compiler), so both projects describe a dialog the same way: a JSON model, checked here, and
//! a compiler that writes the file. Nobody writes the YAML by hand.
//!
//! The schema is derived from the AI guide of Dialog Engine 0.9.0; it is not an official schema. Pure functions, no UI.

use serde_json::{Map, Value};

/// A problem found in a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub error: bool,
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

/// The result of compiling a model.
#[derive(Clone, Debug)]
pub struct Compiled {
    pub yaml: String,
    /// Where the file goes, relative to the server folder.
    pub path: String,
    /// What `/de open` takes: `namespace:id`.
    pub open_id: String,
    pub warnings: Vec<Issue>,
}

const AFTER: [&str; 4] = ["seamless", "wait", "close", "none"];
const TYPES: [&str; 4] = ["notice", "confirmation", "multi_action", "links"];
const INPUT_TYPES: [&str; 4] = ["text", "options", "toggle", "slider"];
const ACTION_TAGS: [&str; 20] = ["player", "console", "message", "broadcast", "actionbar", "title", "sound", "open", "back", "refresh", "page", "set", "clear", "close", "delay", "if", "permission", "url", "copy", "suggest"];
const LEAVING_TAGS: [&str; 6] = ["close", "open", "back", "url", "copy", "suggest"];
const RISKY: [&str; 12] = ["eco", "economy", "give", "clear", "pay", "money", "lp", "luckperms", "op", "deop", "ban", "kick"];
const KNOWN_KEYS: [&str; 19] = ["player", "player_uuid", "player_display", "player_world", "player_x", "player_y", "player_z", "player_health", "player_level", "player_gamemode", "online", "max_players", "dialog", "error", "page", "pages", "has_next", "has_prev", "item"];

fn id_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'))
}

fn key_ok(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `[tag] rest` → (tag, rest, implicit). Without a tag the line is a command of the player.
pub fn parse_action(line: &str) -> (String, String, bool) {
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            return (rest[..end].to_lowercase(), rest[end + 1..].trim_start().to_string(), false);
        }
    }
    ("player".to_string(), line.trim().to_string(), true)
}

/// The names between braces of a text: `{amount}`, `{item.label}`, `{target|raw}` → (name, modifier).
fn placeholders(t: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        rest = &rest[i + 1..];
        let Some(end) = rest.find('}') else { break };
        let inner = &rest[..end];
        let name_len = inner.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').count();
        let name = &inner[..name_len];
        if key_ok(name) {
            let tail = &inner[name_len..];
            if tail.is_empty() || tail.starts_with(['.', '?', '|']) {
                out.push((name.to_string(), tail.to_string()));
            }
        }
        rest = &rest[end + 1..];
    }
    out
}

fn str_of(v: &Value) -> Option<&str> {
    v.as_str()
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

struct Checker {
    issues: Vec<Issue>,
}

impl Checker {
    fn add(&mut self, error: bool, code: &'static str, path: &str, message: String) {
        self.issues.push(Issue { error, code, path: path.to_string(), message });
    }
    fn err(&mut self, code: &'static str, path: &str, message: &str) {
        self.add(true, code, path, message.to_string());
    }
    fn warn(&mut self, code: &'static str, path: &str, message: &str) {
        self.add(false, code, path, message.to_string());
    }
}

/// Checks a model. Errors block the export; warnings do not.
pub fn validate(model: &Value) -> Vec<Issue> {
    let mut c = Checker { issues: Vec::new() };
    let Some(m) = model.as_object() else {
        c.err("model", "", "The model must be an object");
        return c.issues;
    };
    let get_str = |k: &str| m.get(k).and_then(str_of);
    // the namespace is a folder of the server: "." and ".." would write somewhere else
    if !id_ok(get_str("namespace").unwrap_or("")) || get_str("namespace").is_some_and(|n| n.starts_with('.')) {
        c.err("namespace", "namespace", "namespace in lowercase (a-z 0-9 _ . -)");
    }
    if !id_ok(get_str("id").unwrap_or("")) {
        c.err("id", "id", "id in lowercase (a-z 0-9 _ . -)");
    }
    match get_str("title") {
        Some(t) if !t.trim().is_empty() => {
            if matches!(t.trim().to_lowercase().as_str(), "minimessage" | "opcional" | "texto") {
                c.err("placeholder-value", "title", "title is an example value copied from the schema; write a real title");
            }
        }
        _ => c.err("title", "title", "title is required"),
    }
    if let Some(cmd) = get_str("command") {
        if matches!(cmd.to_lowercase().as_str(), "opcional" | "nodo") {
            c.err("placeholder-value", "command", "command is an example value; leave it out or write a real one");
        } else if cmd.is_empty() || !cmd.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '-')) {
            c.err("command", "command", "command without \"/\" or spaces, in lowercase");
        }
    }
    let ty = get_str("type");
    if let Some(t) = ty {
        if !TYPES.contains(&t) {
            c.err("type", "type", &format!("type must be {}", TYPES.join("|")));
        }
    }
    if let Some(a) = get_str("after") {
        if !AFTER.contains(&a) {
            c.err("after", "after", &format!("after must be {}", AFTER.join("|")));
        }
    }
    if let Some(cols) = m.get("columns") {
        if !cols.as_i64().is_some_and(|n| (1..=4).contains(&n)) {
            c.warn("columns", "columns", "columns between 1 and 4 reads better");
        }
    }
    let buttons_len = m.get("buttons").and_then(|b| b.as_array()).map_or(0, |a| a.len());
    if ty == Some("notice") && buttons_len > 1 {
        c.warn("notice-buttons", "type", "a notice with several buttons: leave type out");
    }

    // names a text may use between braces
    let mut keys: Vec<String> = KNOWN_KEYS.iter().map(|s| s.to_string()).collect();
    for a in m.get("args").and_then(|a| a.as_array()).into_iter().flatten().filter_map(str_of) {
        keys.push(a.to_string());
    }
    if let Some(d) = m.get("defaults").and_then(|d| d.as_object()) {
        keys.extend(d.keys().cloned());
    }
    let mut free_text: Vec<String> = Vec::new();

    // inputs
    let mut seen: Vec<String> = Vec::new();
    for (i, inp) in m.get("inputs").and_then(|a| a.as_array()).into_iter().flatten().enumerate() {
        let p = format!("inputs[{i}]");
        let Some(o) = inp.as_object() else {
            c.err("input", &p, "invalid input");
            continue;
        };
        let key = o.get("key").and_then(str_of).unwrap_or("");
        if !key_ok(key) {
            c.err("input-key", &format!("{p}.key"), "key is required (letters, digits, _)");
        } else if seen.iter().any(|s| s == key) {
            c.err("input-dup", &format!("{p}.key"), &format!("duplicate key: {key}"));
        } else {
            seen.push(key.to_string());
            keys.push(key.to_string());
        }
        let ity = o.get("type").and_then(str_of).unwrap_or("");
        if !INPUT_TYPES.contains(&ity) {
            c.err("input-type", &format!("{p}.type"), &format!("type must be {}", INPUT_TYPES.join("|")));
            continue;
        }
        let num = |k: &str| o.get(k).and_then(|v| v.as_f64());
        match ity {
            "slider" => {
                match (num("min"), num("max")) {
                    (Some(lo), Some(hi)) if lo < hi => {
                        if let Some(init) = num("initial") {
                            if init < lo || init > hi {
                                c.err("slider-initial", &format!("{p}.initial"), "initial outside min..max");
                            }
                        }
                    }
                    _ => c.err("slider", &p, "a slider needs numeric min < max"),
                }
                if num("step").is_some_and(|s| s <= 0.0) {
                    c.err("slider-step", &format!("{p}.step"), "step > 0");
                }
            }
            "options" => match o.get("options").and_then(|v| v.as_array()) {
                Some(list) if !list.is_empty() => {
                    let mut ids: Vec<&str> = Vec::new();
                    for (j, opt) in list.iter().enumerate() {
                        let id = opt.get("id").and_then(str_of).filter(|s| !s.is_empty());
                        let text = opt.get("text").and_then(str_of).filter(|s| !s.is_empty());
                        match (id, text) {
                            (Some(id), Some(_)) => {
                                if ids.contains(&id) {
                                    c.err("option-dup", &format!("{p}.options[{j}]"), &format!("duplicate id {id}"));
                                }
                                ids.push(id);
                            }
                            _ => c.err("option", &format!("{p}.options[{j}]"), "each option needs id and text"),
                        }
                    }
                    if list.iter().filter(|o| o.get("initial").and_then(|v| v.as_bool()).unwrap_or(false)).count() > 1 {
                        c.warn("option-initial", &p, "more than one initial option");
                    }
                }
                _ => c.err("options", &format!("{p}.options"), "options cannot be empty"),
            },
            _ => {}
        }
        if ity == "text" {
            free_text.push(key.to_string());
            if o.get("pattern").and_then(str_of).is_some_and(|pat| pat.is_empty()) {
                c.err("pattern", &format!("{p}.pattern"), "invalid pattern");
            }
            if num("max_length").is_some_and(|n| n <= 0.0) {
                c.err("max-length", &p, "max-length > 0");
            }
        } else if o.contains_key("pattern") || o.contains_key("required") || o.contains_key("min_length") {
            c.warn("check-type", &p, "required/pattern/min-length only apply to text");
        }
        if !o.contains_key("label") {
            c.warn("label", &p, "input without a label");
        }
        if let Some(w) = o.get("width") {
            width_check(&mut c, w, &format!("{p}.width"));
        }
    }

    // texts: MiniMessage, no & codes, known placeholders
    let text_checks = |c: &mut Checker, t: &str, p: &str, keys: &[String]| {
        let b = t.as_bytes();
        if b.windows(2).any(|w| w[0] == b'&' && (w[1].is_ascii_digit() || matches!(w[1].to_ascii_lowercase(), b'a'..=b'f' | b'k'..=b'o' | b'r'))) {
            c.warn("amp-codes", p, "The & codes do not work: use MiniMessage (<gold>)");
        }
        for (name, _) in placeholders(t) {
            if !keys.contains(&name) {
                c.warn("placeholder", p, &format!("{{{name}}} is not an input, an argument or a known placeholder"));
            }
        }
    };

    // body
    for (i, b) in m.get("body").and_then(|a| a.as_array()).into_iter().flatten().enumerate() {
        let p = format!("body[{i}]");
        if let Some(t) = b.as_str() {
            text_checks(&mut c, t, &p, &keys);
            continue;
        }
        let Some(o) = b.as_object() else {
            c.err("body", &p, "invalid body entry");
            continue;
        };
        if !o.contains_key("text") && !o.contains_key("item") && !o.contains_key("head") && !o.contains_key("image") {
            c.err("body", &p, "needs text, item or head");
        }
        match o.get("text") {
            Some(Value::String(t)) => text_checks(&mut c, t, &format!("{p}.text"), &keys),
            Some(Value::Array(a)) => text_checks(&mut c, &a.iter().filter_map(str_of).collect::<Vec<_>>().join("\n"), &format!("{p}.text"), &keys),
            _ => {}
        }
        if let Some(d) = o.get("description").and_then(str_of) {
            text_checks(&mut c, d, &format!("{p}.description"), &keys);
        }
        if let Some(item) = o.get("item").and_then(str_of) {
            if item.is_empty() || !item.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | ':' | '.' | '/' | '-')) {
                c.err("item", &format!("{p}.item"), "invalid item id (lowercase)");
            }
        }
        for k in ["width", "height"] {
            if let Some(v) = o.get(k).and_then(|v| v.as_f64()) {
                let max = if o.contains_key("item") { 256.0 } else { 1024.0 };
                if !(1.0..=max).contains(&v) {
                    c.err("size", &format!("{p}.{k}"), &format!("{k} out of range"));
                }
            }
        }
    }

    // buttons
    let confirmation = ty == Some("confirmation");
    let mut all: Vec<(&Value, String)> = Vec::new();
    if confirmation {
        match (m.get("confirm").filter(|v| v.is_object()), m.get("cancel").filter(|v| v.is_object())) {
            (Some(a), Some(b)) => {
                all.push((a, "confirm".into()));
                all.push((b, "cancel".into()));
            }
            _ => c.err("confirmation", "type", "a confirmation needs confirm and cancel"),
        }
        if buttons_len > 0 {
            c.warn("confirmation-buttons", "buttons", "in a confirmation confirm/cancel are used, buttons is ignored");
        }
    } else {
        for (i, b) in m.get("buttons").and_then(|a| a.as_array()).into_iter().flatten().enumerate() {
            all.push((b, format!("buttons[{i}]")));
        }
        if all.is_empty() && ty != Some("links") {
            c.warn("no-buttons", "buttons", "a dialog without buttons: it can only be closed with Escape");
        }
    }
    if let Some(e) = m.get("exit") {
        all.push((e, "exit".into()));
    }
    for (b, p) in all {
        let Some(o) = b.as_object() else { continue };
        match o.get("label").and_then(str_of) {
            Some(l) if !l.trim().is_empty() => {
                text_checks(&mut c, l, &format!("{p}.label"), &keys);
                if strip_tags(l).chars().count() > 24 {
                    c.warn("label-long", &format!("{p}.label"), "label long for 150 px");
                }
            }
            _ => c.err("button-label", &format!("{p}.label"), "label is required"),
        }
        if let Some(w) = o.get("width") {
            width_check(&mut c, w, &format!("{p}.width"));
        }
        if let Some(t) = o.get("tooltip").and_then(str_of) {
            text_checks(&mut c, t, &format!("{p}.tooltip"), &keys);
        }
        let acts = match o.get("actions") {
            None => Vec::new(),
            Some(Value::Array(a)) => a.clone(),
            Some(_) => {
                c.err("actions", &format!("{p}.actions"), "actions must be a list");
                continue;
            }
        };
        let (mut guarded, mut leaves, mut uses_console) = (false, false, false);
        let mut last = String::new();
        for (j, a) in acts.iter().enumerate() {
            let ap = format!("{p}.actions[{j}]");
            let Some(line) = a.as_str() else {
                c.err("action", &ap, "each action is a string");
                continue;
            };
            let (tag, rest, implicit) = parse_action(line);
            if !implicit && !ACTION_TAGS.contains(&tag.as_str()) && !tag.contains(':') {
                c.err("action-tag", &ap, &format!("unknown tag [{tag}]"));
            }
            if tag == "if" || tag == "permission" {
                guarded = true;
            }
            if LEAVING_TAGS.contains(&tag.as_str()) {
                leaves = true;
            }
            last = tag.clone();
            let rest_t = rest.trim();
            match tag.as_str() {
                "if" => {
                    if rest_t.is_empty() {
                        c.err("if-empty", &ap, "[if] without a condition");
                    } else if rest_t.contains('[') && rest_t.contains(']') {
                        c.err("if-inline", &ap, "[if] goes on its own line (the condition alone); the next action goes on another line");
                    }
                }
                "open" => {
                    if rest_t.is_empty() {
                        c.err("open-empty", &ap, "[open] without an id");
                    } else if !open_id_ok(rest_t) {
                        c.err("open-id", &ap, "[open] needs an id \"namespace:id\" (no URLs; for links use [url])");
                    }
                }
                "url" => {
                    if !(rest_t.starts_with("http://") || rest_t.starts_with("https://")) {
                        c.err("url", &ap, "[url] needs http(s)://");
                    }
                }
                "close" => {
                    if !rest_t.is_empty() {
                        c.warn("close-args", &ap, "[close] takes no arguments");
                    }
                }
                "console" => uses_console = true,
                "delay" => {
                    if rest_t.is_empty() || !rest_t.chars().all(|ch| ch.is_ascii_digit()) {
                        c.err("delay", &ap, "[delay] needs whole ticks");
                    }
                }
                "sound" => {
                    if !sound_ok(rest_t) {
                        c.warn("sound", &ap, "format [sound] id [volume] [pitch]");
                    }
                }
                _ => {}
            }
            if tag == "player" || tag == "console" || implicit {
                if rest_t.starts_with('/') {
                    c.warn("slash", &ap, "commands go without \"/\"");
                }
                if tag == "console" && is_risky(rest_t) && !guarded {
                    c.warn("unguarded-risky", &ap, "a command that moves money, items or state without [if]/[permission] before it");
                }
                for (name, modifier) in placeholders(&rest) {
                    if free_text.contains(&name) && !modifier.starts_with('|') {
                        c.warn("unsafe-value", &ap, &format!("{{{name}}} is free text: it only passes if it is letters/digits/_.-; for free text use {{{name}|raw}}"));
                    }
                    if modifier == "|raw" && tag == "console" && ["say", "msg", "tell", "tellraw", "me", "title"].iter().any(|v| rest_t.split_whitespace().next() == Some(v)) {
                        c.err("raw-vanilla", &ap, "{|raw} must not be used with vanilla commands that read @a");
                    }
                }
            }
            text_checks(&mut c, &rest, &ap, &keys);
        }
        if uses_console && !o.contains_key("permission") && p != "confirm" {
            c.warn("console-no-permission", &p, "a button with [console] and no permission: anybody can press it");
        }
        let model_after = m.get("after").and_then(str_of);
        if !acts.is_empty() && !leaves && p != "exit" && model_after != Some("none") && last != "refresh" {
            c.warn("no-close", &p, "the button does not end in [close]/[open]/[back]: the screen stays open");
        }
        if acts.is_empty() && p != "exit" && !o.contains_key("command") && !o.contains_key("close") && !o.contains_key("back") {
            c.warn("button-noop", &p, "a button without actions");
        }
    }
    c.issues
}

fn width_check(c: &mut Checker, w: &Value, path: &str) {
    if !w.as_i64().is_some_and(|n| (1..=1024).contains(&n)) {
        c.err("width", path, "width must be a whole number 1-1024");
    }
}

fn open_id_ok(s: &str) -> bool {
    let mut parts = s.split_whitespace();
    let Some(id) = parts.next() else { return false };
    let Some((ns, name)) = id.split_once(':') else { return false };
    id_ok(ns) && id_ok(name) && parts.all(|p| p.split_once('=').is_some_and(|(k, v)| !k.is_empty() && !v.is_empty()))
}

fn sound_ok(s: &str) -> bool {
    let mut parts = s.split_whitespace();
    let Some(id) = parts.next() else { return false };
    id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | ':' | '-')) && parts.clone().count() <= 2 && parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

fn is_risky(cmd: &str) -> bool {
    let first = cmd.split_whitespace().next().unwrap_or("").to_lowercase();
    RISKY.contains(&first.as_str()) || matches!(first.as_str(), "kill" | "stop" | "execute")
}

// ------------------------------------------------------------------------------------------------------------------
// YAML
// ------------------------------------------------------------------------------------------------------------------

const ORDER: [&str; 20] = ["command", "aliases", "permission", "title", "type", "columns", "escape", "pause", "after", "args", "defaults", "if_missing", "body", "inputs", "buttons", "confirm", "cancel", "exit", "quick_action", "lists"];
/// Keys of the entries of body, inputs and buttons in the order the guide shows them; the others follow in alphabetical order.
const ENTRY_ORDER: [&str; 36] = [
    "key", "id", "type", "label", "text", "if", "item", "head", "name", "description", "width", "height", "tooltip", "min", "max", "step", "initial", "options", "on_true", "on_false", "max_length", "min_length", "lines", "pattern", "required", "error", "validate", "permission", "command", "close", "back", "actions", "columns", "size", "scale", "show_decorations",
];

fn quote(s: &str) -> String {
    // a JSON string is a valid double-quoted YAML scalar
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => quote(s),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

fn kebab(k: &str) -> String {
    k.replace('_', "-")
}

fn kebab_keys(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(kebab_keys).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (kebab(k), kebab_keys(v))).collect()),
        other => other.clone(),
    }
}

/// Keys of an object in the order they are written: the known ones first (in the order of `ENTRY_ORDER`, with the dashes
/// already in place), then the rest alphabetically.
fn ordered_keys(o: &Map<String, Value>, nested: bool) -> Vec<&String> {
    let rank = |k: &str| {
        let plain = k.replace('-', "_");
        ENTRY_ORDER.iter().position(|e| *e == plain).unwrap_or(usize::MAX)
    };
    let mut keys: Vec<&String> = o.keys().collect();
    if nested {
        keys.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    }
    keys
}

fn emit(v: &Value, indent: usize, nested: bool) -> String {
    let pad = " ".repeat(indent);
    match v {
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Object(_) => {
                    let text = emit(x, indent + 2, nested);
                    let mut lines: Vec<String> = text.split('\n').map(|l| l.to_string()).collect();
                    lines[0] = format!("{pad}- {}", lines[0].trim_start());
                    lines.join("\n")
                }
                other => format!("{pad}- {}", scalar(other)),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(o) => ordered_keys(o, nested)
            .into_iter()
            .filter(|k| !o[*k].is_null())
            .map(|k| match &o[k] {
                Value::Array(a) if a.is_empty() => format!("{pad}{k}: []"),
                Value::Array(_) => format!("{pad}{k}:\n{}", emit(&o[k], indent + 2, true)),
                Value::Object(_) => format!("{pad}{k}:\n{}", emit(&o[k], indent + 2, true)),
                other => format!("{pad}{k}: {}", scalar(other)),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        other => format!("{pad}{}", scalar(other)),
    }
}

/// Compiles a model to the YAML of Dialog Engine. It refuses a model with errors: the model is checked first, the compiler writes the file.
pub fn compile(model: &Value) -> Result<Compiled, Vec<Issue>> {
    let issues = validate(model);
    if issues.iter().any(|i| i.error) {
        return Err(issues.into_iter().filter(|i| i.error).collect());
    }
    let m = model.as_object().expect("validated");
    let mut out = Map::new();
    for k in ORDER {
        if let Some(v) = m.get(k) {
            let raw = matches!(k, "defaults" | "lists");
            out.insert(kebab(k), if raw { v.clone() } else { kebab_keys(v) });
        }
    }
    // the top-level keys follow ORDER (the guide's order), not the alphabet
    let mut body = String::new();
    let id = m.get("id").and_then(str_of).unwrap_or("dialog");
    body.push_str(&format!("{id}:\n"));
    for k in ORDER {
        let key = kebab(k);
        if let Some(v) = out.get(&key) {
            if v.is_null() {
                continue;
            }
            let one: Map<String, Value> = [(key.clone(), v.clone())].into_iter().collect();
            let nested = !matches!(k, "defaults" | "lists");
            body.push_str(&emit(&Value::Object(one), 2, nested));
            body.push('\n');
        }
    }
    let namespace = m.get("namespace").and_then(str_of).unwrap_or("");
    let file = m.get("file").and_then(str_of).unwrap_or(id);
    Ok(Compiled {
        yaml: format!("# Generated by Lienzo UI (Minecraft dialog)\n{body}"),
        path: format!("plugins/DialogEngine/dialogs/{namespace}/{file}.yml"),
        open_id: format!("{namespace}:{id}"),
        warnings: issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn shop() -> Value {
        json!({
            "namespace": "aidgen", "id": "shop", "command": "aidshop", "title": "<gold><bold>Shop", "columns": 1, "after": "seamless",
            "body": ["<gray>Pick what to buy.", { "if": "{item} == diamond", "item": "diamond", "name": "<aqua>Diamond", "description": "<gray>1 coin each" }],
            "inputs": [
                { "key": "amount", "type": "slider", "label": "Amount", "min": 1, "max": 64, "step": 1, "initial": 16 },
                { "key": "item", "type": "options", "label": "Product", "options": [{ "id": "diamond", "text": "Diamond", "initial": true }, { "id": "emerald", "text": "Emerald" }] }
            ],
            "buttons": [
                { "label": "<green>Buy", "tooltip": "Buy {amount} of {item.label}", "actions": ["[message] <green>Bought {amount} of {item.label}.", "[sound] entity.experience_orb.pickup 1 1.4", "[close]"] },
                { "label": "<red>Cancel", "actions": ["[close]"] }
            ],
            "exit": { "label": "Close" }
        })
    }

    fn codes(issues: &[Issue]) -> Vec<&'static str> {
        issues.iter().map(|i| i.code).collect()
    }

    #[test]
    fn a_good_model_has_no_errors_and_compiles_in_the_order_of_the_guide() {
        let m = shop();
        assert!(!validate(&m).iter().any(|i| i.error), "{:?}", validate(&m));
        let c = compile(&m).unwrap();
        assert_eq!(c.open_id, "aidgen:shop");
        assert_eq!(c.path, "plugins/DialogEngine/dialogs/aidgen/shop.yml");
        let lines: Vec<&str> = c.yaml.lines().collect();
        assert_eq!(lines[0], "# Generated by Lienzo UI (Minecraft dialog)");
        assert_eq!(lines[1], "shop:");
        let pos = |needle: &str| lines.iter().position(|l| l.starts_with(&format!("  {needle}:"))).unwrap_or_else(|| panic!("no {needle} in\n{}", c.yaml));
        assert!(pos("command") < pos("title") && pos("title") < pos("columns") && pos("columns") < pos("after") && pos("after") < pos("body") && pos("body") < pos("inputs") && pos("inputs") < pos("buttons") && pos("buttons") < pos("exit"));
        assert!(c.yaml.contains("  title: \"<gold><bold>Shop\""));
        assert!(c.yaml.contains("    - item: \"diamond\"") || c.yaml.contains("    - if: \"{item} == diamond\""), "{}", c.yaml);
        // the keys of a button follow the guide: label, tooltip, actions
        let label = lines.iter().position(|l| l.contains("label: \"<green>Buy\"")).unwrap();
        assert!(lines[label + 1].contains("tooltip:") && lines[label + 2].contains("actions:"), "{}", c.yaml);
        // the dashes of the keys: max_length -> max-length
        let mut with_text = shop();
        with_text["inputs"] = json!([{ "key": "name", "type": "text", "label": "Name", "max_length": 16 }]);
        assert!(compile(&with_text).unwrap().yaml.contains("max-length: 16"));
    }

    #[test]
    fn a_model_that_does_not_validate_is_not_compiled() {
        let mut m = shop();
        m["namespace"] = json!("Bad NS");
        m["title"] = json!("   ");
        m["buttons"][0]["actions"] = json!(["[frobnicate] x"]);
        let errs = compile(&m).unwrap_err();
        let c = codes(&errs);
        assert!(c.contains(&"namespace") && c.contains(&"title") && c.contains(&"action-tag"), "{c:?}");
        assert!(compile(&json!(5)).is_err());
        let mut up = shop();
        up["namespace"] = json!("..");
        assert!(codes(&compile(&up).unwrap_err()).contains(&"namespace"));
    }

    #[test]
    fn the_rules_of_the_guide_are_checked() {
        let mut m = shop();
        m["inputs"] = json!([
            { "key": "a", "type": "slider", "label": "A", "min": 5, "max": 1 },
            { "key": "a", "type": "text", "label": "dup" },
            { "key": "o", "type": "options", "label": "O", "options": [] },
            { "key": "t", "type": "text" }
        ]);
        let c = codes(&validate(&m));
        for want in ["slider", "input-dup", "options", "label"] {
            assert!(c.contains(&want), "{want} in {c:?}");
        }
        // actions
        let mut m = shop();
        m["buttons"] = json!([{ "label": "x", "actions": ["[if]", "[open] https://x.y", "[url] ftp://a", "[delay] soon", "/spawn"] }, { "label": "y", "actions": ["[console] eco take {player} 5"] }]);
        let issues = validate(&m);
        let c = codes(&issues);
        for want in ["if-empty", "open-id", "url", "delay", "slash", "unguarded-risky", "console-no-permission", "no-close"] {
            assert!(c.contains(&want), "{want} in {c:?}");
        }
        // a guarded risky command is fine, an unknown placeholder is a warning, & codes are a warning
        let mut m = shop();
        m["buttons"] = json!([{ "label": "&aBuy {nobody}", "permission": "x.y", "actions": ["[if]", "{amount} > 0", "[console] eco take {player} 5", "[close]"] }]);
        let c = codes(&validate(&m));
        assert!(!c.contains(&"unguarded-risky") && c.contains(&"amp-codes") && c.contains(&"placeholder"), "{c:?}");
    }

    #[test]
    fn free_text_in_a_command_is_flagged_and_raw_is_checked() {
        let mut m = shop();
        m["inputs"] = json!([{ "key": "who", "type": "text", "label": "Who" }]);
        m["buttons"] = json!([{ "label": "Go", "permission": "p", "actions": ["[console] kick {who}", "[console] say {who|raw}", "[close]"] }]);
        let c = codes(&validate(&m));
        assert!(c.contains(&"unsafe-value") && c.contains(&"raw-vanilla"), "{c:?}");
        let errs: Vec<_> = validate(&m).into_iter().filter(|i| i.error).collect();
        assert_eq!(codes(&errs), vec!["raw-vanilla"], "raw with a vanilla command is the only error");
    }

    /// Compiles model files into a folder (to try them on a server with Dialog Engine):
    /// `LIENZO_DIALOG_MODELS=<folder with *.model.json> LIENZO_DIALOG_OUT=<server folder> cargo test compile_dialog_models -- --ignored`.
    #[test]
    #[ignore]
    fn compile_dialog_models() {
        let (Some(from), Some(to)) = (std::env::var_os("LIENZO_DIALOG_MODELS"), std::env::var_os("LIENZO_DIALOG_OUT")) else { return };
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if !e.file_name().to_string_lossy().ends_with(".model.json") {
                continue;
            }
            let model: Value = serde_json::from_slice(&std::fs::read(e.path()).unwrap()).unwrap();
            match compile(&model) {
                Ok(c) => {
                    let path = std::path::Path::new(&to).join(&c.path);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(&path, c.yaml).unwrap();
                    println!("wrote {} ({} warnings)", c.path, c.warnings.len());
                }
                Err(errs) => println!("{}: {} errors: {:?}", e.file_name().to_string_lossy(), errs.len(), errs.iter().map(|i| i.code).collect::<Vec<_>>()),
            }
        }
    }

    #[test]
    fn a_confirmation_needs_confirm_and_cancel() {
        let m = json!({ "namespace": "a", "id": "c", "type": "confirmation", "title": "Sure?", "body": ["x"] });
        assert!(codes(&validate(&m)).contains(&"confirmation"));
        let ok = json!({ "namespace": "a", "id": "c", "type": "confirmation", "title": "Sure?", "body": ["x"],
            "confirm": { "label": "Yes", "actions": ["[close]"] }, "cancel": { "label": "No", "actions": ["[close]"] } });
        let c = compile(&ok).unwrap();
        assert!(c.yaml.contains("type: \"confirmation\"") && c.yaml.contains("  confirm:\n") && c.yaml.contains("  cancel:\n"), "{}", c.yaml);
    }

    #[test]
    fn placeholders_and_actions_are_read_like_the_original() {
        assert_eq!(placeholders("{a} x {b.label} {c|raw} {1x} {d?e}"), vec![("a".into(), "".into()), ("b".into(), ".label".into()), ("c".into(), "|raw".into()), ("d".into(), "?e".into())]);
        assert_eq!(parse_action("[Console] say hi"), ("console".into(), "say hi".into(), false));
        assert_eq!(parse_action("spawn"), ("player".into(), "spawn".into(), true));
        assert!(open_id_ok("shop:main page=2") && !open_id_ok("https://x") && !open_id_ok("Shop:main"));
        assert!(sound_ok("entity.experience_orb.pickup 1 1.4") && !sound_ok("Bad Sound") && !sound_ok("a 1 2 3"));
    }
}
