//! What the player sees and does in "Try it" for a Minecraft design: the tooltip of the item under the cursor and what
//! a click on a slot does. Pure: the canvas only draws what this module decides.
//!
//! The rules are the runtime's (`Dalytria UI`): a slot reacts only if it is interactive and has an action; only the left
//! click acts; `dui.open:<id>` opens another interface (a page of the same design here).

use crate::components as comp;
use crate::mcprofile::Layout;
use crate::model::Doc;

#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub title: String,
    pub lines: Vec<String>,
    pub amount: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct SlotInfo {
    pub tip: Option<Tip>,
    /// Action of the slot when it reacts to a (left) click.
    pub action: Option<String>,
    /// Action of the right click and of shift + left click.
    pub action_right: Option<String>,
    pub action_shift: Option<String>,
    /// Sound key of the slot (empty = none).
    pub sound: Option<String>,
}

/// Which click the person made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Left,
    Right,
    ShiftLeft,
}

impl SlotInfo {
    /// The action this kind of click runs, if the slot has one.
    pub fn action_for(&self, kind: Kind) -> Option<&String> {
        match kind {
            Kind::Left => self.action.as_ref(),
            Kind::Right => self.action_right.as_ref(),
            Kind::ShiftLeft => self.action_shift.as_ref(),
        }
    }

    /// Does any click do something here?
    pub fn reacts(&self) -> bool {
        self.action.is_some() || self.action_right.is_some() || self.action_shift.is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Click {
    Nothing,
    /// Opens the page with this id.
    Page(String),
    /// Runs an action registered in the server (shown as a message here: nothing runs in the editor).
    Action(String),
    /// `dui.open` to an interface that is not a page of this design.
    MissingPage(String),
}

/// Removes the colour codes (`&a`, `§a`) a name or lore line may carry.
pub fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if (c == '&' || c == '§') && it.peek().is_some_and(|n| n.is_ascii_alphanumeric()) {
            it.next();
        } else {
            out.push(c);
        }
    }
    out
}

fn pretty_material(m: &str) -> String {
    let m = m.trim().trim_start_matches("minecraft:").to_lowercase().replace('_', " ");
    let mut chars = m.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The item and the action that sit on `slot`.
pub fn slot_info(doc: &Doc, l: &Layout, slot: i64) -> SlotInfo {
    let mut info = SlotInfo::default();
    for e in doc.elements.iter().filter(|e| doc.shown(e.id)) {
        if crate::mcprofile::slot_under(e, l) != Some(slot) {
            continue;
        }
        match comp::marker(e) {
            Some("Item") => {
                let text = |k: &str| comp::get(e, k).and_then(|v| v.as_str()).unwrap_or("").to_string();
                let name = plain(&text("display_name"));
                let title = if name.trim().is_empty() { pretty_material(&text("material")) } else { name };
                let lines = comp::get(e, "lore").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).map(plain).collect()).unwrap_or_default();
                let amount = comp::get(e, "amount").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 64);
                info.tip = Some(Tip { title, lines, amount });
            }
            Some("InventorySlot") => {
                let interactive = comp::get(e, "interactive").and_then(|v| v.as_bool()).unwrap_or(false);
                let text = |k: &str| comp::get(e, k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                if interactive {
                    let some = |s: String| (!s.is_empty()).then_some(s);
                    info.action = some(text("action"));
                    info.action_right = some(text("action_right"));
                    info.action_shift = some(text("action_shift"));
                    info.sound = some(text("sound"));
                }
            }
            _ => {}
        }
    }
    info
}

/// What a left click on a slot with this info does.
pub fn click(doc: &Doc, info: &SlotInfo, kind: Kind) -> Click {
    let Some(a) = info.action_for(kind) else { return Click::Nothing };
    match a.strip_prefix("dui.open:") {
        Some(id) => match crate::mcpages::page_for_interface(doc, id) {
            Some(page) => Click::Page(page),
            None => Click::MissingPage(id.to_string()),
        },
        None => Click::Action(a.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Element, Kind};
    use serde_json::json;

    fn doc() -> (Doc, &'static crate::mcprofile::Profile) {
        let mut d = Doc::empty(176.0, 166.0);
        d.title = "Shop".into();
        crate::mcprofile::enable(&mut d, 3);
        (d, &crate::mcprofile::INVENTORY)
    }

    /// Adds a component on a slot the way the editor does (position and `slot` property); returns its element id.
    fn put(d: &mut Doc, l: &Layout, slot: i64, id: &str, set: &[(&str, serde_json::Value)]) -> u64 {
        let mut e = comp::new_element(comp::find(id).unwrap());
        crate::mcprofile::place_in_slot(&mut e, l, slot);
        if id == "InventorySlot" {
            comp::set(&mut e, "slot", json!(slot));
        }
        for (k, v) in set {
            comp::set(&mut e, k, v.clone());
        }
        d.add(e)
    }

    #[test]
    fn the_tip_shows_the_name_the_lore_and_the_amount_of_the_item() {
        let (mut d, p) = doc();
        let l = crate::mcprofile::layout(&d, p);
        put(&mut d, &l, 4, "Item", &[("material", json!("DIAMOND_SWORD")), ("amount", json!(3)), ("lore", json!(["&7Sharp", "Price: 5"]))]);
        let t = slot_info(&d, &l, 4).tip.unwrap();
        assert_eq!((t.title.as_str(), t.amount), ("Diamond sword", 3));
        assert_eq!(t.lines, vec!["Sharp", "Price: 5"]);
        put(&mut d, &l, 5, "Item", &[("material", json!("STONE")), ("display_name", json!("&6Rock"))]);
        assert_eq!(slot_info(&d, &l, 5).tip.unwrap().title, "Rock");
        assert!(slot_info(&d, &l, 6).tip.is_none());
    }

    #[test]
    fn only_an_interactive_slot_with_an_action_reacts() {
        let (mut d, p) = doc();
        let l = crate::mcprofile::layout(&d, p);
        put(&mut d, &l, 1, "InventorySlot", &[("interactive", json!(true)), ("action", json!("shop.buy:sword"))]);
        put(&mut d, &l, 2, "InventorySlot", &[("interactive", json!(false)), ("action", json!("shop.buy:sword"))]);
        put(&mut d, &l, 3, "InventorySlot", &[("interactive", json!(true)), ("action", json!(""))]);
        assert_eq!(click(&d, &slot_info(&d, &l, 1), super::Kind::Left), Click::Action("shop.buy:sword".into()));
        assert_eq!(click(&d, &slot_info(&d, &l, 2), super::Kind::Left), Click::Nothing);
        assert_eq!(click(&d, &slot_info(&d, &l, 3), super::Kind::Left), Click::Nothing);
        assert_eq!(click(&d, &slot_info(&d, &l, 9), super::Kind::Left), Click::Nothing);
    }

    #[test]
    fn each_kind_of_click_runs_its_own_action_and_the_sound_follows() {
        use super::Kind::{Left, Right, ShiftLeft};
        let (mut d, p) = doc();
        let l = crate::mcprofile::layout(&d, p);
        put(&mut d, &l, 5, "InventorySlot", &[("interactive", json!(true)), ("action_right", json!("shop.sell:sword")), ("action_shift", json!("shop.info")), ("sound", json!("ui.button.click"))]);
        let info = slot_info(&d, &l, 5);
        assert!(info.reacts());
        assert_eq!(click(&d, &info, Left), Click::Nothing, "no left action: the left click does nothing");
        assert_eq!(click(&d, &info, Right), Click::Action("shop.sell:sword".into()));
        assert_eq!(click(&d, &info, ShiftLeft), Click::Action("shop.info".into()));
        assert_eq!(info.sound.as_deref(), Some("ui.button.click"));
        // a slot that is not interactive ignores every click and has no sound
        put(&mut d, &l, 6, "InventorySlot", &[("interactive", json!(false)), ("action_right", json!("x.y")), ("sound", json!("ui.button.click"))]);
        let off = slot_info(&d, &l, 6);
        assert!(!off.reacts() && click(&d, &off, Right) == Click::Nothing && off.sound.is_none());
    }

    #[test]
    fn dui_open_goes_to_the_page_that_exports_with_that_id() {
        let (mut d, p) = doc();
        let crates = crate::mcpages::add(&mut d, "Crates").unwrap();
        let l = crate::mcprofile::layout(&d, p);
        let to_crates = crate::mcpages::open_action(&d, &crates);
        let to_main = crate::mcpages::open_action(&d, "main");
        put(&mut d, &l, 0, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_crates))]);
        put(&mut d, &l, 1, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_main))]);
        put(&mut d, &l, 2, "InventorySlot", &[("interactive", json!(true)), ("action", json!("dui.open:nowhere"))]);
        assert_eq!(click(&d, &slot_info(&d, &l, 0), super::Kind::Left), Click::Page(crates));
        assert_eq!(click(&d, &slot_info(&d, &l, 1), super::Kind::Left), Click::Page("main".into()));
        assert_eq!(click(&d, &slot_info(&d, &l, 2), super::Kind::Left), Click::MissingPage("nowhere".into()));
        let _ = Element::new(0, Kind::Panel);
    }

    /// Writes a two-page design into a server folder to try `dui.open` with a real server:
    /// `LIENZO_PAGES_ROOT=<server folder> cargo test write_pages_into_a_server -- --ignored`.
    #[test]
    #[ignore]
    fn write_pages_into_a_server() {
        let Some(root) = std::env::var_os("LIENZO_PAGES_ROOT") else { return };
        let (mut d, p) = doc();
        d.title = "paginas".into();
        let l = crate::mcprofile::layout(&d, p);
        let crates = crate::mcpages::add(&mut d, "Crates").unwrap();
        let to_crates = crate::mcpages::open_action(&d, &crates);
        let to_main = crate::mcpages::open_action(&d, "main");
        let chest = put(&mut d, &l, 13, "Item", &[("material", json!("CHEST")), ("display_name", json!("&6Crates"))]);
        put(&mut d, &l, 13, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_crates)), ("item", json!(chest))]);
        crate::mcpages::switch(&mut d, &crates);
        let arrow = put(&mut d, &l, 13, "Item", &[("material", json!("ARROW")), ("display_name", json!("Back"))]);
        put(&mut d, &l, 13, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_main)), ("item", json!(arrow))]);
        let diamond = put(&mut d, &l, 4, "Item", &[("material", json!("DIAMOND")), ("display_name", json!("A diamond"))]);
        put(&mut d, &l, 4, "InventorySlot", &[("item", json!(diamond))]);
        crate::mcpages::switch(&mut d, "main");
        let plan = crate::export::minecraft::write_minecraft_package_plan(&d, std::path::Path::new(&root), false).unwrap();
        for (f, c) in plan {
            println!("{f}: {c:?}");
        }
    }

    /// A slot that answers the left, the right and the shift click and plays a sound, written into a server folder:
    /// `LIENZO_PAGES_ROOT=<server folder> cargo test write_clicks_into_a_server -- --ignored`.
    #[test]
    #[ignore]
    fn write_clicks_into_a_server() {
        let Some(root) = std::env::var_os("LIENZO_PAGES_ROOT") else { return };
        let (mut d, p) = doc();
        d.title = "clicks".into();
        let l = crate::mcprofile::layout(&d, p);
        let item = put(&mut d, &l, 13, "Item", &[("material", json!("DIAMOND")), ("display_name", json!("Three clicks"))]);
        put(&mut d, &l, 13, "InventorySlot", &[("interactive", json!(true)), ("action", json!("shop.next")), ("action_right", json!("shop.prev")), ("action_shift", json!("shop.buy:sword")), ("sound", json!("minecraft:entity.experience_orb.pickup")), ("sound_volume", json!(80)), ("sound_pitch", json!(120)), ("item", json!(item))]);
        let plan = crate::export::minecraft::write_minecraft_package_plan(&d, std::path::Path::new(&root), false).unwrap();
        for (f, c) in plan {
            println!("{f}: {c:?}");
        }
    }

    /// The shop example with a second page, for looking at Try it:
    /// `LIENZO_WRITE_PAGES_DESIGN=<file> cargo test write_the_pages_design -- --ignored`.
    #[test]
    #[ignore]
    fn write_the_pages_design() {
        let Some(path) = std::env::var_os("LIENZO_WRITE_PAGES_DESIGN") else { return };
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "tienda".into();
        crate::mcprofile::add_shop_example(&mut d);
        (d.width, d.height) = crate::mcprofile::INVENTORY.chest(3).canvas();
        let l = crate::mcprofile::layout(&d, &crate::mcprofile::INVENTORY);
        let crates = crate::mcpages::add(&mut d, "Crates").unwrap();
        let to_crates = crate::mcpages::open_action(&d, &crates);
        let to_main = crate::mcpages::open_action(&d, "main");
        let key = put(&mut d, &l, 22, "Item", &[("material", json!("TRIPWIRE_HOOK")), ("display_name", json!("&6Open crates")), ("lore", json!(["&7Click to see the crates"]))]);
        put(&mut d, &l, 22, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_crates)), ("item", json!(key))]);
        crate::mcpages::switch(&mut d, &crates);
        let back = put(&mut d, &l, 22, "Item", &[("material", json!("ARROW")), ("display_name", json!("Back to the shop"))]);
        put(&mut d, &l, 22, "InventorySlot", &[("interactive", json!(true)), ("action", json!(to_main)), ("item", json!(back))]);
        crate::mcpages::switch(&mut d, "main");
        std::fs::write(path, serde_json::to_string_pretty(&d).unwrap()).unwrap();
    }

    #[test]
    fn colour_codes_are_removed() {
        assert_eq!(plain("&a&lHello §cworld & co"), "Hello world & co");
    }
}
