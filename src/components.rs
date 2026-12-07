//! Component registry: components that belong to one game target and are not a new `Kind`.
//!
//! A component lives in an ordinary element (its `base` kind: Image, Panel…) plus a marker and its properties in
//! `targets.minecraft`:
//!
//! ```json
//! { "kind": "Panel", "targets": { "minecraft": { "component": "InventorySlot", "slot": 4, "slot_type": "button" } } }
//! ```
//!
//! Why this and not new `Kind` variants: every `match` on `Kind` in the editor and in the exporters would have to learn
//! them, and the exporters of the other engines would receive a kind they do not know. This way an engine that does not
//! know the component exports the base element (a picture or a panel) exactly as before, and the data travels in
//! `targets`, which every version keeps (see docs/FORMAT.md). The registry is data (`COMPONENTS`): adding a component
//! is one entry, no change in the exporters.
//!
//! This module is pure (no UI): the inspector is in `components_ui.rs`; the review and the tests use it directly.
//! Limits that depend on the final target profile (inventory sizes, capabilities) are defined by that profile; the
//! checks here are the ones that hold for the component whatever the profile.

use crate::model::{Doc, Element, Kind};
use crate::review::{Level, Problem};
use serde_json::{json, Map, Value};

/// Key of the target data in `Element::targets`.
pub const TARGET: &str = "minecraft";
/// Key of the marker inside that data.
const MARKER: &str = "component";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropType {
    Text { max: usize },
    Int { min: i64, max: i64 },
    Bool,
    Choice(&'static [&'static str]),
    Lines { max_lines: usize, max_len: usize },
}

/// Value of a property that was never set.
#[derive(Clone, Copy, Debug)]
pub enum Init {
    Str(&'static str),
    Int(i64),
    Bool(bool),
    Lines,
}

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub ty: PropType,
    pub init: Init,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentDef {
    pub id: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    /// What other engines export it as.
    pub base: Kind,
    /// Size of a new one, in design pixels.
    pub size: [f32; 2],
    pub props: &'static [PropDef],
}

const fn p(key: &'static str, label: &'static str, help: &'static str, ty: PropType, init: Init) -> PropDef {
    PropDef { key, label, help, ty, init }
}

const SLOT_TYPES: &[&str] = &["display", "button", "product", "input", "locked"];

const ITEM_PROPS: &[PropDef] = &[
    p("material", "Material", "Bukkit material (STONE) or item id (minecraft:stone)", PropType::Text { max: 64 }, Init::Str("STONE")),
    p("amount", "Amount", "Stack size shown on the item", PropType::Int { min: 1, max: 64 }, Init::Int(1)),
    p("display_name", "Display name", "Name shown in the tooltip. Empty = the item's own name", PropType::Text { max: 128 }, Init::Str("")),
    p("lore", "Lore", "One tooltip line per row", PropType::Lines { max_lines: 20, max_len: 128 }, Init::Lines),
    p("glint", "Enchanted glint", "Shows the enchantment shine without real enchantments", PropType::Bool, Init::Bool(false)),
    p("custom_model_data", "Custom model data", "Number of the model in the resource pack. 0 = none", PropType::Int { min: 0, max: 2_147_483_647 }, Init::Int(0)),
];

const GLYPH_PROPS: &[PropDef] = &[
    p("namespace", "Namespace", "Resource pack namespace (lowercase letters, digits, _ . -)", PropType::Text { max: 32 }, Init::Str("dalytria")),
    p("key", "Identifier", "Name of the glyph inside the namespace", PropType::Text { max: 64 }, Init::Str("")),
    p("texture", "Texture", "Path inside the resource pack, for example textures/ui/icon.png", PropType::Text { max: 128 }, Init::Str("")),
    p("font", "Font", "Font that holds the glyph, namespace:name", PropType::Text { max: 64 }, Init::Str("dalytria:glyphs")),
    p("unicode", "Character", "U+E000 form. Empty = assigned when the resource pack is generated", PropType::Text { max: 8 }, Init::Str("")),
    p("ascent", "Ascent", "Pixels above the text baseline", PropType::Int { min: -256, max: 256 }, Init::Int(8)),
    p("height", "Height", "Height of the glyph in pixels", PropType::Int { min: 1, max: 256 }, Init::Int(8)),
];

const SLOT_PROPS: &[PropDef] = &[
    p("slot", "Slot", "Position in the inventory, from 0 (top left)", PropType::Int { min: 0, max: crate::mcprofile::MAX_SLOTS - 1 }, Init::Int(0)),
    p("slot_type", "Slot type", "display, button, product, input or locked", PropType::Choice(SLOT_TYPES), Init::Str("display")),
    p("item", "Item (element id)", "Id of the Item element shown here. 0 = none", PropType::Int { min: 0, max: 4_503_599_627_370_496 }, Init::Int(0)),
    p("interactive", "Interactive", "The player can click it", PropType::Bool, Init::Bool(false)),
    p("action", "Action", "Name of an action registered in the server (letters, digits, _ . : -). Never code", PropType::Text { max: 64 }, Init::Str("")),
    p("action_right", "Right-click action", "Action of the right click (same rules as Action). Empty = the right click does nothing", PropType::Text { max: 64 }, Init::Str("")),
    p("action_shift", "Shift-click action", "Action of shift + left click (same rules as Action). Empty = it does nothing", PropType::Text { max: 64 }, Init::Str("")),
    p("sound", "Click sound", "Sound the player hears when the slot reacts, such as ui.button.click or minecraft:block.note_block.pling. Empty = none", PropType::Text { max: 80 }, Init::Str("")),
    p("sound_volume", "Sound volume (%)", "Volume of the click sound, 100 = normal", PropType::Int { min: 0, max: 200 }, Init::Int(100)),
    p("sound_pitch", "Sound pitch (%)", "Pitch of the click sound, 100 = normal", PropType::Int { min: 50, max: 200 }, Init::Int(100)),
    p("allow_place", "Player may place items", "Only for input slots", PropType::Bool, Init::Bool(false)),
];

/// Every registered component.
pub static COMPONENTS: &[ComponentDef] = &[
    ComponentDef { id: "Item", label: "Minecraft item", help: "An item stack. Other engines export it as a picture.", base: Kind::Image, size: [72.0, 72.0], props: ITEM_PROPS },
    ComponentDef { id: "Glyph", label: "Minecraft glyph", help: "An icon drawn with a resource pack font. Other engines export it as a picture.", base: Kind::Image, size: [64.0, 64.0], props: GLYPH_PROPS },
    ComponentDef { id: "InventorySlot", label: "Inventory slot", help: "A position of an inventory. Other engines export it as a panel.", base: Kind::Panel, size: [72.0, 72.0], props: SLOT_PROPS },
];

pub fn find(id: &str) -> Option<&'static ComponentDef> {
    COMPONENTS.iter().find(|c| c.id == id)
}

fn data(e: &Element) -> Option<&Map<String, Value>> {
    e.targets.get(TARGET)?.as_object()
}

/// The component id written in the element, registered or not.
pub fn marker(e: &Element) -> Option<&str> {
    data(e)?.get(MARKER)?.as_str()
}

/// The registered component of an element.
pub fn of(e: &Element) -> Option<&'static ComponentDef> {
    find(marker(e)?)
}

pub fn get<'a>(e: &'a Element, key: &str) -> Option<&'a Value> {
    data(e)?.get(key)
}

/// Writes one property (creates the data when needed; other targets and unknown keys are untouched).
pub fn set(e: &mut Element, key: &str, v: Value) {
    let entry = e.targets.entry(TARGET.to_string()).or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(m) = entry.as_object_mut() {
        m.insert(key.to_string(), v);
    }
}

fn init_value(i: Init) -> Value {
    match i {
        Init::Str(s) => json!(s),
        Init::Int(n) => json!(n),
        Init::Bool(b) => json!(b),
        Init::Lines => json!([]),
    }
}

/// The value of a property, or its default when it was never set.
pub fn value_or_default(e: &Element, def: &PropDef) -> Value {
    get(e, def.key).cloned().unwrap_or_else(|| init_value(def.init))
}

/// A new element of a component, with every property at its default.
pub fn new_element(def: &ComponentDef) -> Element {
    let mut e = Element::new(0, def.base);
    e.name = def.label.into();
    e.w = def.size[0];
    e.h = def.size[1];
    match def.id {
        "InventorySlot" => {
            e.fill = [139, 139, 139, 255];
            e.stroke = [55, 55, 55, 255];
            e.stroke_w = 2.0;
            e.radius = 0.0;
        }
        _ => {
            e.fill = [198, 198, 198, 255];
            e.radius = 0.0;
        }
    }
    let mut m = Map::new();
    m.insert(MARKER.into(), json!(def.id));
    for pd in def.props {
        m.insert(pd.key.into(), init_value(pd.init));
    }
    e.targets.insert(TARGET.into(), Value::Object(m));
    e
}

/// The components as palette tiles: label and a new element.
pub fn palette() -> Vec<(&'static str, Element)> {
    COMPONENTS.iter().map(|c| (c.label, new_element(c))).collect()
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

/// A problem of a component. `template` is an English text with `{}` gaps (translated when shown).
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub error: bool,
    pub key: Option<&'static str>,
    pub template: &'static str,
    pub args: Vec<String>,
}

impl Issue {
    pub fn message(&self) -> String {
        let args: Vec<&str> = self.args.iter().map(|s| s.as_str()).collect();
        crate::i18n::tf(self.template, &args)
    }
}

fn err(key: &'static str, template: &'static str, args: Vec<String>) -> Issue {
    Issue { error: true, key: Some(key), template, args }
}

fn warn(key: &'static str, template: &'static str, args: Vec<String>) -> Issue {
    Issue { error: false, key: Some(key), template, args }
}

/// Lowercase letters, digits and the characters of `extra`; not empty.
fn is_id(s: &str, extra: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(c))
}

fn is_material(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "_:./-".contains(c))
}

/// `U+E000` form: 4 to 6 hex digits of a real, printable character.
pub fn parse_unicode(s: &str) -> Option<char> {
    let hex = s.strip_prefix("U+").or_else(|| s.strip_prefix("u+"))?;
    if !(4..=6).contains(&hex.len()) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    char::from_u32(u32::from_str_radix(hex, 16).ok()?).filter(|c| !c.is_control())
}

fn texture_ok(s: &str) -> bool {
    !s.starts_with('/') && !s.contains("..") && !s.contains('\\') && !s.contains(':') && s.ends_with(".png") && s.len() > 4 && is_id(&s.replace('/', "").replace('.', ""), "_-")
}

/// The problems of one element's component (none when it has no component). Never panics on any data.
pub fn validate(e: &Element) -> Vec<Issue> {
    let Some(id) = marker(e) else { return Vec::new() };
    let Some(def) = find(id) else {
        return vec![Issue { error: false, key: None, template: "Unknown component “{}”: its data is kept, but nothing uses it", args: vec![id.to_string()] }];
    };
    let mut out = Vec::new();
    // types and ranges
    for pd in def.props {
        let Some(v) = get(e, pd.key) else { continue };
        match pd.ty {
            PropType::Text { max } => match v.as_str() {
                Some(s) if s.chars().count() <= max => {}
                Some(_) => out.push(err(pd.key, "{} is longer than {} characters", vec![pd.label.into(), max.to_string()])),
                None => out.push(err(pd.key, "{} must be text", vec![pd.label.into()])),
            },
            PropType::Int { min, max } => match v.as_i64() {
                Some(n) if (min..=max).contains(&n) => {}
                _ => out.push(err(pd.key, "{} must be a whole number from {} to {}", vec![pd.label.into(), min.to_string(), max.to_string()])),
            },
            PropType::Bool => {
                if !v.is_boolean() {
                    out.push(err(pd.key, "{} must be true or false", vec![pd.label.into()]));
                }
            }
            PropType::Choice(list) => {
                if !v.as_str().is_some_and(|s| list.contains(&s)) {
                    out.push(err(pd.key, "{} must be one of: {}", vec![pd.label.into(), list.join(", ")]));
                }
            }
            PropType::Lines { max_lines, max_len } => match v.as_array() {
                Some(a) if a.len() <= max_lines && a.iter().all(|x| x.as_str().is_some_and(|s| s.chars().count() <= max_len)) => {}
                _ => out.push(err(pd.key, "{} must be at most {} lines of up to {} characters", vec![pd.label.into(), max_lines.to_string(), max_len.to_string()])),
            },
        }
    }
    if !out.is_empty() {
        return out; // the rules below assume the right types
    }
    let text = |k: &str| value_or_default(e, def.props.iter().find(|x| x.key == k).unwrap()).as_str().unwrap_or("").to_string();
    let int = |k: &str| value_or_default(e, def.props.iter().find(|x| x.key == k).unwrap()).as_i64().unwrap_or(0);
    let flag = |k: &str| value_or_default(e, def.props.iter().find(|x| x.key == k).unwrap()).as_bool().unwrap_or(false);
    match def.id {
        "Item" => {
            if !is_material(&text("material")) {
                out.push(err("material", "Material must be a name such as STONE or minecraft:stone", vec![]));
            }
        }
        "Glyph" => {
            if !is_id(&text("namespace"), "_.-") {
                out.push(err("namespace", "Namespace must use lowercase letters, digits, _ . -", vec![]));
            }
            if !is_id(&text("key"), "_.-/") {
                out.push(err("key", "A glyph needs an identifier (lowercase letters, digits, _ . - /)", vec![]));
            }
            let tex = text("texture");
            if !tex.is_empty() && !texture_ok(&tex) {
                out.push(err("texture", "Texture must be a relative .png path inside the pack (no “..”, no drive or leading /)", vec![]));
            }
            let font = text("font");
            let font_ok = font.split_once(':').is_some_and(|(n, f)| is_id(n, "_.-") && is_id(f, "_.-/"));
            if !font_ok {
                out.push(err("font", "Font must look like namespace:name", vec![]));
            }
            let u = text("unicode");
            if !u.is_empty() && parse_unicode(&u).is_none() {
                out.push(err("unicode", "Character must look like U+E000 (a real, printable character)", vec![]));
            }
            if int("ascent") > int("height") {
                out.push(err("ascent", "Ascent cannot be greater than the height", vec![]));
            }
        }
        "InventorySlot" => {
            let action = text("action");
            let mut any_action = !action.is_empty();
            for key in ["action", "action_right", "action_shift"] {
                let a = text(key);
                any_action |= !a.is_empty();
                if !a.is_empty() && !is_id(&a, "_.:-") {
                    out.push(err(key, "Action must be a name (lowercase letters, digits, _ . : -), never code", vec![]));
                }
            }
            if flag("interactive") && !any_action {
                out.push(warn("action", "An interactive slot has no action: clicking it will do nothing", vec![]));
            }
            let sound = text("sound");
            if !sound.is_empty() && !is_id(&sound, "_.:-/") {
                out.push(err("sound", "Sound must be a key such as ui.button.click (lowercase letters, digits, _ . : - /)", vec![]));
            }
            if flag("allow_place") && text("slot_type") != "input" {
                out.push(warn("allow_place", "Only input slots can let the player place items", vec![]));
            }
            if text("slot_type") == "locked" && flag("interactive") {
                out.push(warn("interactive", "A locked slot cannot be interactive", vec![]));
            }
        }
        _ => {}
    }
    out
}

/// Problems of the components of a design: each element's own plus the rules between elements.
pub fn validate_doc(doc: &Doc) -> Vec<(u64, String, Issue)> {
    let mut out = Vec::new();
    let mut slots: std::collections::HashMap<i64, (u64, String)> = std::collections::HashMap::new();
    for e in &doc.elements {
        for i in validate(e) {
            out.push((e.id, e.name.clone(), i));
        }
        if marker(e) == Some("InventorySlot") {
            let slot = get(e, "slot").and_then(|v| v.as_i64()).unwrap_or(0);
            match slots.get(&slot) {
                Some((_, other)) => out.push((e.id, e.name.clone(), err("slot", "Slot {} is already used by “{}”", vec![slot.to_string(), other.clone()]))),
                None => {
                    slots.insert(slot, (e.id, e.name.clone()));
                }
            }
            let item = get(e, "item").and_then(|v| v.as_i64()).unwrap_or(0);
            if item > 0 {
                let ok = doc.elements.iter().any(|o| o.id as i64 == item && marker(o) == Some("Item"));
                if !ok {
                    out.push((e.id, e.name.clone(), err("item", "Item points to element {}, which is not an Item component", vec![item.to_string()])));
                }
            }
        }
    }
    out
}

/// Review entries: a warning for each component (other engines export the base element) and its problems.
pub fn review_problems(doc: &Doc) -> Vec<Problem> {
    let mut out = Vec::new();
    for e in &doc.elements {
        let Some(id) = marker(e) else { continue };
        if let Some(def) = find(id) {
            out.push(Problem {
                level: Level::Warning,
                id: e.id,
                element: e.name.clone(),
                template: "Minecraft component {}: other engines export it as a plain {}",
                data: vec![def.id.to_string(), def.base.label().to_string()],
                fix: None,
                portrait: false,
            });
        }
    }
    for (id, name, issue) in validate_doc(doc) {
        out.push(Problem { level: if issue.error { Level::Error } else { Level::Warning }, id, element: name, template: "{}", data: vec![issue.message()], fix: None, portrait: false });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn slot(n: i64) -> Element {
        let mut e = new_element(find("InventorySlot").unwrap());
        set(&mut e, "slot", json!(n));
        e
    }

    fn messages(e: &Element) -> Vec<String> {
        validate(e).iter().map(|i| i.message()).collect()
    }

    #[test]
    fn registry_is_consistent() {
        let mut ids = std::collections::HashSet::new();
        for c in COMPONENTS {
            assert!(ids.insert(c.id), "duplicate component {}", c.id);
            let mut keys = std::collections::HashSet::new();
            for pd in c.props {
                assert!(keys.insert(pd.key), "{}: duplicate property {}", c.id, pd.key);
                assert!(!pd.key.is_empty() && pd.key != MARKER);
            }
            assert!(c.size[0] > 0.0 && c.size[1] > 0.0);
            assert_eq!(find(c.id).map(|x| x.id), Some(c.id));
        }
        assert_eq!(COMPONENTS.len(), 3);
        assert!(find("Nope").is_none());
    }

    #[test]
    fn the_three_components_of_the_first_milestone_exist() {
        for (id, base) in [("Item", Kind::Image), ("Glyph", Kind::Image), ("InventorySlot", Kind::Panel)] {
            let def = find(id).unwrap_or_else(|| panic!("{id} is not registered"));
            assert_eq!(def.base, base);
        }
        assert_eq!(palette().len(), 3);
    }

    #[test]
    fn a_new_element_has_every_property_and_a_valid_state() {
        for c in COMPONENTS {
            let e = new_element(c);
            assert_eq!(e.kind, c.base);
            assert_eq!(marker(&e), Some(c.id));
            assert_eq!(of(&e).map(|d| d.id), Some(c.id));
            for pd in c.props {
                assert!(get(&e, pd.key).is_some(), "{}: {} missing", c.id, pd.key);
            }
        }
        assert!(validate(&new_element(find("Item").unwrap())).is_empty());
        assert!(validate(&new_element(find("InventorySlot").unwrap())).is_empty());
        // a glyph still needs its identifier
        let g = messages(&new_element(find("Glyph").unwrap()));
        assert_eq!(g.len(), 1, "{g:?}");
        assert!(g[0].contains("identifier"));
    }

    #[test]
    fn plain_elements_have_no_component() {
        let e = Element::new(1, Kind::Panel);
        assert!(marker(&e).is_none() && of(&e).is_none() && validate(&e).is_empty());
        // data of another target is not a component
        let mut o = Element::new(1, Kind::Panel);
        o.targets.insert("unity".into(), json!({"component": "Item"}));
        assert!(of(&o).is_none());
    }

    #[test]
    fn validation_catches_wrong_values() {
        let mut e = new_element(find("Item").unwrap());
        set(&mut e, "material", json!("ST ONE"));
        assert!(messages(&e).iter().any(|m| m.contains("Material")));
        set(&mut e, "material", json!("minecraft:diamond_sword"));
        set(&mut e, "amount", json!(65));
        assert!(messages(&e).iter().any(|m| m.contains("Amount")));
        set(&mut e, "amount", json!("many"));
        assert!(messages(&e).iter().any(|m| m.contains("Amount")));
        set(&mut e, "amount", json!(16));
        set(&mut e, "lore", json!(["a", 5]));
        assert!(messages(&e).iter().any(|m| m.contains("Lore")));
        set(&mut e, "lore", json!(["a", "b"]));
        set(&mut e, "glint", json!("yes"));
        assert!(messages(&e).iter().any(|m| m.contains("Enchanted glint")));
        set(&mut e, "glint", json!(true));
        assert!(validate(&e).is_empty(), "{:?}", messages(&e));
    }

    #[test]
    fn glyph_rules() {
        let mut g = new_element(find("Glyph").unwrap());
        set(&mut g, "key", json!("shop_icon"));
        assert!(validate(&g).is_empty(), "{:?}", messages(&g));
        for bad in ["../x.png", "/x.png", "C:/x.png", "a\\b.png", "icon.jpg", "Textures/A.png", ".png"] {
            set(&mut g, "texture", json!(bad));
            assert!(messages(&g).iter().any(|m| m.contains("Texture")), "{bad} was accepted");
        }
        set(&mut g, "texture", json!("textures/ui/shop_icon.png"));
        for bad in ["E000", "U+12", "U+D800", "U+110000", "U+0007", "U+ZZZZ"] {
            set(&mut g, "unicode", json!(bad));
            assert!(messages(&g).iter().any(|m| m.contains("Character")), "{bad} was accepted");
        }
        set(&mut g, "unicode", json!("U+E000"));
        assert_eq!(parse_unicode("U+E000"), Some('\u{E000}'));
        set(&mut g, "ascent", json!(12));
        set(&mut g, "height", json!(8));
        assert!(messages(&g).iter().any(|m| m.contains("Ascent")));
        set(&mut g, "ascent", json!(8));
        set(&mut g, "font", json!("nocolon"));
        assert!(messages(&g).iter().any(|m| m.contains("Font")));
        set(&mut g, "font", json!("dalytria:glyphs"));
        set(&mut g, "namespace", json!("Bad Space"));
        assert!(messages(&g).iter().any(|m| m.contains("Namespace")));
        set(&mut g, "namespace", json!("farmrush"));
        assert!(validate(&g).is_empty(), "{:?}", messages(&g));
    }

    #[test]
    fn slot_rules_and_actions_are_never_code() {
        let mut s = slot(3);
        for bad in ["rm -rf /; x", "give @a diamond", "a b", "Buy()", "x;y", "$(cmd)"] {
            set(&mut s, "action", json!(bad));
            assert!(messages(&s).iter().any(|m| m.contains("never code")), "{bad:?} was accepted as an action");
        }
        set(&mut s, "action", json!("shop.buy:sword-1"));
        set(&mut s, "interactive", json!(true));
        assert!(validate(&s).is_empty(), "{:?}", messages(&s));
        set(&mut s, "action", json!(""));
        assert!(messages(&s).iter().any(|m| m.contains("no action")));
        assert!(validate(&s).iter().all(|i| !i.error), "a missing action is a warning, not an error");
        set(&mut s, "slot", json!(54));
        assert!(messages(&s).iter().any(|m| m.contains("Slot must be")));
        set(&mut s, "slot", json!(-1));
        assert!(messages(&s).iter().any(|m| m.contains("Slot must be")));
        set(&mut s, "slot", json!(5));
        set(&mut s, "slot_type", json!("weird"));
        assert!(messages(&s).iter().any(|m| m.contains("Slot type")));
        set(&mut s, "slot_type", json!("display"));
        set(&mut s, "allow_place", json!(true));
        set(&mut s, "interactive", json!(false));
        assert!(messages(&s).iter().any(|m| m.contains("input slots")));
    }

    #[test]
    fn hostile_data_does_not_panic() {
        let mut e = Element::new(1, Kind::Panel);
        for data in [json!(5), json!("x"), json!([1]), json!(null), json!({"component": 7}), json!({"component": {"a": 1}}), json!({"component": "InventorySlot", "slot": 1e300, "item": -1, "action": {"x": 1}}), json!({"component": "Glyph", "unicode": "U+", "font": ":", "texture": "é.png"}), json!({"component": "Item", "lore": "x".repeat(100_000)})] {
            e.targets.insert(TARGET.into(), data);
            let _ = validate(&e);
            let _ = of(&e);
            let _ = marker(&e);
        }
        // set() over a non-object replaces it instead of panicking
        e.targets.insert(TARGET.into(), json!(5));
        set(&mut e, "slot", json!(1));
        assert_eq!(get(&e, "slot"), Some(&json!(1)));
    }

    #[test]
    fn unknown_component_is_kept_and_reported() {
        let mut e = Element::new(1, Kind::Panel);
        e.targets.insert(TARGET.into(), json!({"component": "FutureThing", "x": 1}));
        assert!(of(&e).is_none());
        assert_eq!(marker(&e), Some("FutureThing"));
        let m = messages(&e);
        assert_eq!(m.len(), 1);
        assert!(m[0].contains("FutureThing"));
        assert_eq!(get(&e, "x"), Some(&json!(1)));
    }

    #[test]
    fn set_keeps_other_targets_and_unknown_keys() {
        let mut e = new_element(find("Item").unwrap());
        e.targets.insert("other".into(), json!({"k": [1, 2]}));
        set(&mut e, MARKER, json!("Item"));
        set(&mut e, "future_key", json!({"deep": true}));
        set(&mut e, "amount", json!(3));
        assert_eq!(e.targets["other"], json!({"k": [1, 2]}));
        assert_eq!(get(&e, "future_key"), Some(&json!({"deep": true})));
        assert_eq!(get(&e, "amount"), Some(&json!(3)));
    }

    #[test]
    fn cross_element_rules() {
        let mut d = Doc::empty(800.0, 600.0);
        let item = d.add(new_element(find("Item").unwrap()));
        let mut a = slot(4);
        set(&mut a, "item", json!(item));
        let a_id = d.add(a);
        let mut b = slot(4);
        b.name = "Second".into();
        let b_id = d.add(b);
        let mut c = slot(5);
        set(&mut c, "item", json!(9999));
        let c_id = d.add(c);
        let issues = validate_doc(&d);
        let on = |id: u64| issues.iter().filter(|(i, _, _)| *i == id).map(|(_, _, x)| x.message()).collect::<Vec<_>>();
        assert!(on(a_id).is_empty(), "{:?}", on(a_id));
        assert!(on(b_id).iter().any(|m| m.contains("already used")), "{:?}", on(b_id));
        assert!(on(c_id).iter().any(|m| m.contains("not an Item")), "{:?}", on(c_id));
        // an Item reference to a non-Item element is an error too
        let plain = d.add(Element::new(0, Kind::Panel));
        let mut e = slot(6);
        set(&mut e, "item", json!(plain));
        let e_id = d.add(e);
        assert!(validate_doc(&d).iter().any(|(i, _, x)| *i == e_id && x.error));
    }

    #[test]
    fn components_survive_save_load_and_copy() {
        let mut d = Doc::empty(800.0, 600.0);
        let mut it = new_element(find("Item").unwrap());
        set(&mut it, "material", json!("DIAMOND_SWORD"));
        set(&mut it, "lore", json!(["First", "Second"]));
        d.add(it);
        d.add(slot(10));
        let text = serde_json::to_string_pretty(&d).unwrap();
        let back = Doc::from_json_str(&text).unwrap();
        assert_eq!(back.elements[0].targets, d.elements[0].targets);
        assert_eq!(of(&back.elements[0]).unwrap().id, "Item");
        assert_eq!(serde_json::to_string_pretty(&back).unwrap(), text);
        // sanitising a loaded design and inserting a library copy keep the data
        let mut s = back.clone();
        s.sanitize();
        assert_eq!(s.elements[0].targets, d.elements[0].targets);
        let copy = crate::library::sanitize_items(&d.elements[..1]);
        assert_eq!(copy[0].targets, d.elements[0].targets);
    }

    #[test]
    fn other_engines_export_the_base_element_unchanged() {
        let mut with = Doc::empty(800.0, 600.0);
        let mut plain = Doc::empty(800.0, 600.0);
        for c in COMPONENTS {
            let e = new_element(c);
            let mut bare = Element::new(0, c.base);
            bare.name = e.name.clone();
            bare.w = e.w;
            bare.h = e.h;
            bare.fill = e.fill;
            bare.stroke = e.stroke;
            bare.stroke_w = e.stroke_w;
            bare.radius = e.radius;
            with.add(e);
            plain.add(bare);
        }
        assert_eq!(crate::export::ugui::json(&with, true), crate::export::ugui::json(&plain, true));
        assert_eq!(crate::export::uitk::uxml(&with), crate::export::uitk::uxml(&plain));
        assert_eq!(crate::export::godot::tscn(&with), crate::export::godot::tscn(&plain));
        assert_eq!(crate::export::roblox::rbxmx(&with), crate::export::roblox::rbxmx(&plain));
        assert_eq!(crate::export::fortnite::verse(&with), crate::export::fortnite::verse(&plain));
        let u = crate::export::ugui::json(&with, true);
        assert!(!u.contains("InventorySlot") && !u.contains("dalytria") && !u.contains("slot_type"), "Minecraft data leaked into the Unity export");
    }

    #[test]
    fn the_review_flags_components_for_other_engines() {
        let mut d = Doc::empty(800.0, 600.0);
        assert!(review_problems(&d).is_empty());
        d.add(new_element(find("Item").unwrap()));
        let r = review_problems(&d);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].level, Level::Warning);
        assert!(crate::review::describe(&r[0]).contains("other engines"));
        // and the normal review includes them
        assert!(crate::review::review(&d).iter().any(|p| p.template.starts_with("Minecraft component")));
        // the example designs have none
        for f in std::fs::read_dir("designs").unwrap().flatten() {
            if f.path().extension().is_some_and(|e| e == "json") {
                let doc = Doc::from_json_str(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
                assert!(review_problems(&doc).is_empty(), "{:?}", f.path());
            }
        }
        // an error issue is an Error in the review
        let mut bad = new_element(find("Item").unwrap());
        set(&mut bad, "amount", json!(0));
        d.add(bad);
        assert!(review_problems(&d).iter().any(|p| p.level == Level::Error));
    }
}
