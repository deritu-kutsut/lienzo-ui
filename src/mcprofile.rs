//! Target profile `minecraft.inventory` (Paper 1.20.1, vanilla client, chest-style inventories).
//!
//! One contract for everybody: the editor reads it (canvas size, slot grid, available components), the exporter validates
//! against it and `contract_json` gives the same data to the server renderer. Nothing about World UI or HUD lives here.
//! The design stores only which profile it uses and its inventory settings, in `Doc.targets["minecraft"]`:
//! `{ "profile": "inventory", "version": "1.20.1", "server": "paper", "rows": 3, "title": "Shop" }`.

use crate::model::{Doc, Element};
use crate::review::{Level, Problem};
use serde_json::{json, Map, Value};

pub const TARGET: &str = "minecraft";
/// Value of `targets.minecraft.profile` for this profile (full id: `minecraft.inventory`).
pub const PROFILE_KEY: &str = "inventory";

/// Availability of a click kind. `only_on` limits it to slot types (empty = every interactive slot).
pub struct Interaction {
    pub id: &'static str,
    pub label: &'static str,
    pub available: bool,
    pub only_on: &'static [&'static str],
}

pub struct Profile {
    pub id: &'static str,
    pub platform: &'static str,
    pub version: &'static str,
    pub server: &'static str,
    pub java: u32,
    pub runtime: &'static str,
    pub renderer: &'static str,
    pub client: &'static str,
    /// When a resource pack is needed.
    pub resource_pack: &'static str,
    /// `pack_format` of the resource pack (15 = Minecraft 1.20.1).
    pub pack_format: u32,
    pub columns: i64,
    pub min_rows: i64,
    pub max_rows: i64,
    pub default_rows: i64,
    pub max_title: usize,
    /// Vanilla chest screen: width, height without rows, row height and the slot grid origin and pitch (all in GUI pixels).
    pub screen_w: f32,
    pub screen_h_base: f32,
    pub slot_pitch: f32,
    pub grid_origin: [f32; 2],
    pub components: &'static [&'static str],
    pub interactions: &'static [Interaction],
    pub restrictions: &'static [&'static str],
}

/// One vanilla screen of the profile: how big it is, where its slots and its title are. Coordinates are GUI pixels of the
/// vanilla texture (checked against the textures of the 1.20.1 client). `chest_rows` screens (the chest) have 1 to 6
/// rows of 9 slots instead of a fixed list.
pub struct Screen {
    /// Value of `targets.minecraft.screen` and of `inventory.type` in the DUI-IR (the Bukkit `InventoryType`, lower case).
    pub id: &'static str,
    /// English name shown in the menu.
    pub label: &'static str,
    pub width: f32,
    pub height: f32,
    /// Top-left corner of each slot (the slot is 16 x 16), in the order of the Bukkit inventory.
    pub slots: &'static [[f32; 2]],
    /// Top of the player's inventory (three rows; the hotbar is 58 px lower). Chests compute it from their rows.
    pub player_y: f32,
    /// Where the vanilla title starts: x, y. With `centered` the title is centred and `x` is ignored.
    pub title: [f32; 2],
    pub centered: bool,
    pub chest_rows: bool,
}

const fn grid<const N: usize>(x: f32, y: f32, cols: usize, pitch: f32) -> [[f32; 2]; N] {
    let mut out = [[0.0; 2]; N];
    let mut i = 0;
    while i < N {
        out[i] = [x + (i % cols) as f32 * pitch, y + (i / cols) as f32 * pitch];
        i += 1;
    }
    out
}

static CHEST9: [[f32; 2]; 27] = grid::<27>(8.0, 18.0, 9, 18.0);
static GRID3X3: [[f32; 2]; 9] = grid::<9>(62.0, 17.0, 3, 18.0);
static HOPPER: [[f32; 2]; 5] = grid::<5>(44.0, 20.0, 5, 18.0);
static CRAFTING: [[f32; 2]; 10] = [[124.0, 35.0], [30.0, 17.0], [48.0, 17.0], [66.0, 17.0], [30.0, 35.0], [48.0, 35.0], [66.0, 35.0], [30.0, 53.0], [48.0, 53.0], [66.0, 53.0]];
static ANVIL: [[f32; 2]; 3] = [[27.0, 47.0], [76.0, 47.0], [134.0, 47.0]];
static GRINDSTONE: [[f32; 2]; 3] = [[49.0, 19.0], [49.0, 40.0], [129.0, 34.0]];
static FURNACE: [[f32; 2]; 3] = [[56.0, 17.0], [56.0, 53.0], [116.0, 35.0]];
static BREWING: [[f32; 2]; 5] = [[56.0, 51.0], [79.0, 58.0], [102.0, 51.0], [79.0, 17.0], [17.0, 17.0]];
static ENCHANTING: [[f32; 2]; 2] = [[15.0, 47.0], [35.0, 47.0]];
static LOOM: [[f32; 2]; 4] = [[13.0, 26.0], [33.0, 26.0], [23.0, 45.0], [143.0, 57.0]];
static CARTOGRAPHY: [[f32; 2]; 3] = [[15.0, 15.0], [15.0, 52.0], [143.0, 57.0]];
static STONECUTTER: [[f32; 2]; 2] = [[20.0, 33.0], [143.0, 33.0]];
static SMITHING: [[f32; 2]; 4] = [[8.0, 48.0], [26.0, 48.0], [44.0, 48.0], [98.0, 48.0]];

const fn screen(id: &'static str, label: &'static str, height: f32, slots: &'static [[f32; 2]], title: [f32; 2], centered: bool) -> Screen {
    Screen { id, label, width: 176.0, height, slots, player_y: height - 82.0, title, centered, chest_rows: false }
}

/// Every screen the editor can design, the chest first (the default).
pub static SCREENS: [Screen; 19] = [
    Screen { id: "chest", label: "Chest", width: 176.0, height: 0.0, slots: &[], player_y: 0.0, title: [8.0, 6.0], centered: false, chest_rows: true },
    screen("barrel", "Barrel", 166.0, &CHEST9, [8.0, 6.0], false),
    screen("shulker_box", "Shulker box", 166.0, &CHEST9, [8.0, 6.0], false),
    screen("ender_chest", "Ender chest", 166.0, &CHEST9, [8.0, 6.0], false),
    screen("dispenser", "Dispenser", 166.0, &GRID3X3, [8.0, 6.0], false),
    screen("dropper", "Dropper", 166.0, &GRID3X3, [8.0, 6.0], false),
    screen("hopper", "Hopper", 133.0, &HOPPER, [8.0, 6.0], false),
    screen("workbench", "Crafting table", 166.0, &CRAFTING, [29.0, 6.0], false),
    screen("anvil", "Anvil", 166.0, &ANVIL, [60.0, 6.0], false),
    screen("grindstone", "Grindstone", 166.0, &GRINDSTONE, [8.0, 6.0], false),
    screen("loom", "Loom", 166.0, &LOOM, [8.0, 6.0], false),
    screen("cartography", "Cartography table", 166.0, &CARTOGRAPHY, [8.0, 6.0], false),
    screen("stonecutter", "Stonecutter", 166.0, &STONECUTTER, [8.0, 6.0], false),
    screen("smithing", "Smithing table", 166.0, &SMITHING, [44.0, 15.0], false),
    screen("furnace", "Furnace", 166.0, &FURNACE, [0.0, 6.0], true),
    screen("blast_furnace", "Blast furnace", 166.0, &FURNACE, [0.0, 6.0], true),
    screen("smoker", "Smoker", 166.0, &FURNACE, [0.0, 6.0], true),
    screen("brewing", "Brewing stand", 166.0, &BREWING, [0.0, 6.0], true),
    screen("enchanting", "Enchanting table", 166.0, &ENCHANTING, [12.0, 5.0], false),
];

pub fn screen_by_id(id: &str) -> Option<&'static Screen> {
    SCREENS.iter().find(|s| s.id == id)
}

/// The geometry of the screen a design uses, with its rows resolved: what the canvas, the exporter and the slot
/// components read. Built by [`layout`].
pub struct Layout {
    pub screen: &'static Screen,
    /// Rows of the chest (1 for the other screens, which have no rows).
    pub rows: i64,
    pub width: f32,
    pub height: f32,
    pub slots: Vec<[f32; 4]>,
    pub player_y: f32,
}

impl Layout {
    pub fn slot_count(&self) -> i64 {
        self.slots.len() as i64
    }
    pub fn canvas(&self) -> (f32, f32) {
        (self.width, self.height)
    }
    /// Top-left corner of `slot` in canvas pixels, and its size.
    pub fn slot_rect(&self, slot: i64) -> [f32; 4] {
        self.slots.get(slot.max(0) as usize).copied().unwrap_or([0.0, 0.0, 16.0, 16.0])
    }
    /// Slot whose 18 x 18 cell contains the canvas point.
    pub fn slot_at(&self, x: f32, y: f32) -> Option<i64> {
        self.slots.iter().position(|r| x >= r[0] - 1.0 && x < r[0] + r[2] + 1.0 && y >= r[1] - 1.0 && y < r[1] + r[3] + 1.0).map(|i| i as i64)
    }
    /// Where the vanilla title is drawn: left x, top y; `None` x when it is centred.
    pub fn title_origin(&self) -> (Option<f32>, f32) {
        (if self.screen.centered { None } else { Some(self.screen.title[0]) }, self.screen.title[1])
    }
}

pub const INVENTORY: Profile = Profile {
    id: "minecraft.inventory",
    platform: "Minecraft Java Edition",
    version: "1.20.1",
    server: "paper",
    java: 17,
    runtime: "Dalytria UI",
    renderer: "inventory",
    client: "vanilla",
    resource_pack: "when a Glyph, a texture or a custom model is used",
    pack_format: 15,
    columns: 9,
    min_rows: 1,
    max_rows: 6,
    default_rows: 3,
    max_title: 64,
    screen_w: 176.0,
    screen_h_base: 114.0,
    slot_pitch: 18.0,
    grid_origin: [8.0, 18.0],
    components: &["Item", "Glyph", "InventorySlot"],
    interactions: &[
        Interaction { id: "click_left", label: "Left click", available: true, only_on: &[] },
        Interaction { id: "click_right", label: "Right click", available: true, only_on: &[] },
        Interaction { id: "shift_click", label: "Shift-click", available: true, only_on: &[] },
        Interaction { id: "number_key", label: "Number key", available: true, only_on: &[] },
        Interaction { id: "drag", label: "Drag and drop", available: true, only_on: &["input"] },
        Interaction { id: "place_items", label: "Place items", available: true, only_on: &["input"] },
    ],
    restrictions: &[
        "Chest inventories of 1 to 6 rows of 9 slots",
        "Slot indices must be inside the inventory",
        "Only the components of this profile are drawn",
        "Glyphs need a compatible resource pack",
        "The server validates every action; nothing the client sends is trusted",
        "No arbitrary screen overlays",
        "No display entities or World UI transforms",
        "No ActionBar, BossBar or Scoreboard in place of inventory elements",
        "No client mod required",
    ],
};

/// Upper bound of any inventory (6 rows); the component registry uses it for its slot range.
pub const MAX_SLOTS: i64 = INVENTORY.columns * INVENTORY.max_rows;

pub fn by_id(id: &str) -> Option<&'static Profile> {
    (id == INVENTORY.id).then_some(&INVENTORY)
}

impl Profile {
    pub fn allows_component(&self, id: &str) -> bool {
        self.components.contains(&id)
    }
    pub fn interaction(&self, id: &str) -> Option<&Interaction> {
        self.interactions.iter().find(|i| i.id == id)
    }
    /// Geometry of the chest with `rows` rows (the player inventory below is included).
    pub fn chest(&self, rows: i64) -> Layout {
        let rows = rows.clamp(self.min_rows, self.max_rows);
        let slots = (0..self.columns * rows)
            .map(|n| {
                let (c, r) = (n % self.columns, n / self.columns);
                [self.grid_origin[0] + c as f32 * self.slot_pitch, self.grid_origin[1] + r as f32 * self.slot_pitch, self.slot_pitch - 2.0, self.slot_pitch - 2.0]
            })
            .collect();
        Layout {
            screen: &SCREENS[0],
            rows,
            width: self.screen_w,
            height: self.screen_h_base + self.slot_pitch * rows as f32,
            slots,
            player_y: self.grid_origin[1] + rows as f32 * self.slot_pitch + 13.0,
        }
    }
}

/// The machine-readable contract given to the server renderer and to tools.
pub fn contract_json(p: &Profile) -> Value {
    json!({
        "id": p.id, "platform": p.platform, "version": p.version, "server": p.server, "java": p.java,
        "runtime": p.runtime, "renderer": p.renderer, "client": p.client, "resource_pack": p.resource_pack, "pack_format": p.pack_format,
        "inventory": { "columns": p.columns, "min_rows": p.min_rows, "max_rows": p.max_rows, "default_rows": p.default_rows, "max_title": p.max_title, "max_slots": p.columns * p.max_rows },
        "components": p.components,
        "interactions": p.interactions.iter().map(|i| json!({ "id": i.id, "available": i.available, "only_on": i.only_on })).collect::<Vec<_>>(),
        "restrictions": p.restrictions,
    })
}

fn settings(doc: &Doc) -> Option<&Map<String, Value>> {
    doc.targets.get(TARGET)?.as_object()
}

/// The profile the design uses, if any.
pub fn of_doc(doc: &Doc) -> Option<&'static Profile> {
    let id = settings(doc)?.get("profile")?.as_str()?;
    by_id(&format!("{TARGET}.{id}"))
}

/// Id of the screen of the design (`chest` when absent; `validate` reports an unknown one).
pub fn screen_id(doc: &Doc) -> String {
    settings(doc).and_then(|s| s.get("screen")).and_then(|v| v.as_str()).unwrap_or("chest").to_string()
}

/// The geometry of the design's screen (an unknown screen falls back to the chest, and `validate` says so).
pub fn layout(doc: &Doc, p: &Profile) -> Layout {
    match screen_by_id(&screen_id(doc)) {
        Some(s) if !s.chest_rows => Layout {
            screen: s,
            rows: 1,
            width: s.width,
            height: s.height,
            slots: s.slots.iter().map(|q| [q[0], q[1], 16.0, 16.0]).collect(),
            player_y: s.player_y,
        },
        _ => p.chest(rows(doc, p)),
    }
}

/// Changes the screen of a design (keeps the other settings). A chest keeps its rows.
pub fn set_screen(doc: &mut Doc, screen: &str) {
    if let Some(Value::Object(m)) = doc.targets.get_mut(TARGET) {
        if screen == "chest" {
            m.remove("screen");
        } else {
            m.insert("screen".into(), json!(screen));
        }
    }
}

/// Rows of the inventory (default when absent or not a number; `validate` reports a wrong value).
pub fn rows(doc: &Doc, p: &Profile) -> i64 {
    settings(doc).and_then(|s| s.get("rows")).and_then(|v| v.as_i64()).unwrap_or(p.default_rows)
}

pub fn title(doc: &Doc) -> String {
    settings(doc).and_then(|s| s.get("title")).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

/// Turns the profile on (or changes the rows) keeping any other key of `targets.minecraft`.
pub fn enable(doc: &mut Doc, rows: i64) {
    let p = &INVENTORY;
    let entry = doc.targets.entry(TARGET.into()).or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    let m = entry.as_object_mut().unwrap();
    m.insert("profile".into(), json!(PROFILE_KEY));
    m.insert("version".into(), json!(p.version));
    m.insert("server".into(), json!(p.server));
    m.insert("rows".into(), json!(rows.clamp(p.min_rows, p.max_rows)));
}

/// Does the editor show the game world behind the container? (menu Minecraft > World behind the container). It is a setting
/// of the design (`targets.minecraft.world`), so it is saved with the file and an assistant can change it through the MCP.
pub fn world(doc: &Doc) -> bool {
    settings(doc).and_then(|s| s.get("world")).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Turns the world behind the container on or off. Off removes the key, so a design that never used it stays as it was.
pub fn set_world(doc: &mut Doc, on: bool) {
    if on {
        let entry = doc.targets.entry(TARGET.into()).or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        if let Some(m) = entry.as_object_mut() {
            m.insert("world".into(), json!(true));
        }
    } else if let Some(m) = doc.targets.get_mut(TARGET).and_then(|v| v.as_object_mut()) {
        m.remove("world");
        if m.is_empty() {
            doc.targets.remove(TARGET);
        }
    }
}

/// The settings of the design the assistants and the command line can read: profile on or off, screen, rows, title and world.
pub fn settings_json(doc: &Doc) -> Value {
    let on = of_doc(doc);
    json!({
        "profile": on.is_some(),
        "screen": screen_id(doc),
        "rows": on.map(|p| rows(doc, p)),
        "title": title(doc),
        "world": world(doc),
    })
}

/// Applies one `key=value` setting written as text (`world=true`); `show` only reads. Returns whether the design changed.
pub fn apply_setting(doc: &mut Doc, spec: &str) -> Result<bool, String> {
    let spec = spec.trim();
    if spec == "show" {
        return Ok(false);
    }
    let (key, value) = spec.split_once('=').ok_or_else(|| format!("'{spec}' is not key=value (for example world=true) or show"))?;
    match key.trim() {
        "world" => {
            let on = match value.trim().to_ascii_lowercase().as_str() {
                "true" | "on" | "1" | "yes" => true,
                "false" | "off" | "0" | "no" => false,
                other => return Err(format!("world must be true or false, not '{other}'")),
            };
            if of_doc(doc).is_none() {
                return Err("the design does not use the Minecraft profile (menu Minecraft)".into());
            }
            let changed = world(doc) != on;
            set_world(doc, on);
            Ok(changed)
        }
        other => Err(format!("unknown setting '{other}': use world")),
    }
}

/// Turns the profile off; other keys stay.
pub fn disable(doc: &mut Doc) {
    if let Some(m) = doc.targets.get_mut(TARGET).and_then(|v| v.as_object_mut()) {
        for k in ["profile", "version", "server", "rows", "screen"] {
            m.remove(k);
        }
        if m.is_empty() {
            doc.targets.remove(TARGET);
        }
    }
}

pub struct Finding {
    pub error: bool,
    pub element: Option<(u64, String)>,
    pub template: &'static str,
    pub args: Vec<String>,
}

impl Finding {
    pub fn message(&self) -> String {
        let args: Vec<&str> = self.args.iter().map(|s| s.as_str()).collect();
        crate::i18n::tf(self.template, &args)
    }
}

fn doc_finding(error: bool, template: &'static str, args: Vec<String>) -> Finding {
    Finding { error, element: None, template, args }
}
fn el_finding(error: bool, e: &Element, template: &'static str, args: Vec<String>) -> Finding {
    Finding { error, element: Some((e.id, e.name.clone())), template, args }
}

/// Everything the profile says about a design. Empty when the design does not use the profile. The exporter treats
/// `error` findings as blocking and the rest as warnings.
pub fn validate(doc: &Doc) -> Vec<Finding> {
    let mut out = Vec::new();
    let Some(p) = of_doc(doc) else { return out };
    let s = settings(doc).cloned().unwrap_or_default();
    if s.get("version").and_then(|v| v.as_str()) != Some(p.version) {
        out.push(doc_finding(true, "The profile {} supports only Minecraft {}", vec![p.id.into(), p.version.into()]));
    }
    if s.get("server").and_then(|v| v.as_str()) != Some(p.server) {
        out.push(doc_finding(true, "The profile {} supports only the server {}", vec![p.id.into(), p.server.into()]));
    }
    let screen = screen_id(doc);
    if screen_by_id(&screen).is_none() {
        out.push(doc_finding(true, "The screen {} does not exist in this profile", vec![screen.clone()]));
    }
    let chest = screen_by_id(&screen).map_or(true, |s| s.chest_rows);
    if chest {
        if let Some(v) = s.get("rows") {
            if !v.as_i64().is_some_and(|n| (p.min_rows..=p.max_rows).contains(&n)) {
                out.push(doc_finding(true, "The inventory must have {} to {} rows", vec![p.min_rows.to_string(), p.max_rows.to_string()]));
            }
        }
    }
    match s.get("title") {
        None => {}
        Some(Value::String(t)) if t.chars().count() <= p.max_title => {}
        _ => out.push(doc_finding(true, "The inventory title must be text of at most {} characters", vec![p.max_title.to_string()])),
    }
    let slots = layout(doc, p).slot_count();
    let mut needs_pack = false;
    let mut ignored = 0usize;
    let mut decor = 0usize;
    for e in &doc.elements {
        let comp = crate::components::marker(e);
        match comp {
            None if is_background_kind(e) => decor += 1,
            None => ignored += 1,
            Some(id) if !p.allows_component(id) => out.push(el_finding(true, e, "Component {} is not available in the profile {}", vec![id.into(), p.id.into()])),
            Some(id) => {
                let get = |k: &str| crate::components::get(e, k);
                if id == "InventorySlot" {
                    if let Some(n) = get("slot").and_then(|v| v.as_i64()) {
                        if n >= slots {
                            out.push(el_finding(true, e, "Slot {} does not exist: this inventory has {} slots", vec![n.to_string(), slots.to_string()]));
                        }
                    }
                    let ty = get("slot_type").and_then(|v| v.as_str()).unwrap_or("display");
                    // a click on it would do nothing: the server logs it when the interface loads
                    let no_action = ["action", "action_right", "action_shift"].iter().all(|k| get(k).and_then(|v| v.as_str()).unwrap_or("").trim().is_empty());
                    if get("interactive").and_then(|v| v.as_bool()).unwrap_or(false) && no_action {
                        out.push(el_finding(false, e, "This slot is interactive but has no action: clicking it does nothing", vec![]));
                    }
                    let wants_place = get("allow_place").and_then(|v| v.as_bool()).unwrap_or(false);
                    if wants_place {
                        match p.interaction("place_items") {
                            Some(i) if i.available && (i.only_on.is_empty() || i.only_on.contains(&ty)) => {}
                            _ => out.push(el_finding(true, e, "Placing items is not available on {} slots in this profile", vec![ty.into()])),
                        }
                    }
                }
                if id == "Glyph" || get("custom_model_data").and_then(|v| v.as_i64()).unwrap_or(0) > 0 {
                    needs_pack = true;
                }
            }
        }
    }
    if ignored > 0 {
        out.push(doc_finding(false, "{} elements are not Minecraft components: the inventory renderer does not draw them", vec![ignored.to_string()]));
    }
    if decor > 0 {
        needs_pack = true;
        out.push(doc_finding(false, "{} elements become one background picture in the resource pack (the title of the inventory draws it)", vec![decor.to_string()]));
    }
    if needs_pack {
        out.push(doc_finding(false, "This design needs a resource pack (Glyphs or custom models)", vec![]));
    }
    out
}

pub fn review_problems(doc: &Doc) -> Vec<Problem> {
    validate(doc)
        .into_iter()
        .map(|f| {
            let (id, element) = f.element.unwrap_or((0, String::new()));
            Problem { level: if f.error { Level::Error } else { Level::Warning }, id, element, template: f.template, data: f.args, fix: None, portrait: false }
        })
        .collect()
}

/// Puts an element exactly on the cell of `slot` (the size of a vanilla slot).
pub fn place_in_slot(e: &mut Element, l: &Layout, slot: i64) {
    let r = l.slot_rect(slot);
    e.x = r[0];
    e.y = r[1];
    e.w = r[2];
    e.h = r[3];
    e.rot = 0.0;
}

/// The slot whose cell is under the centre of the element, if any.
/// Plain pictures, shapes and texts are baked into the background glyph of the interface; text and widgets are not.
pub fn is_background_kind(e: &Element) -> bool {
    use crate::model::Kind;
    matches!(e.kind, Kind::Panel | Kind::Ellipse | Kind::Image | Kind::Empty | Kind::Text | Kind::Button)
}

/// Where the cells of the container sit in the stacking order of the design: just before the first Item or
/// InventorySlot component (elements before it are under the cells, elements after it are over them). Without
/// components the cells are on top, as when the design is new.
pub fn cells_level(doc: &Doc) -> usize {
    doc.elements.iter().position(|e| matches!(crate::components::marker(e), Some("Item") | Some("InventorySlot"))).unwrap_or(doc.elements.len())
}

pub fn slot_under(e: &Element, l: &Layout) -> Option<i64> {
    l.slot_at(e.x + e.w / 2.0, e.y + e.h / 2.0)
}

/// Adds a small shop to the design (and turns the profile on with 3 rows): background, title, three products with their
/// icons, prices in the lore and purchase actions, and two navigation buttons. Everything is an ordinary element.
pub fn add_shop_example(doc: &mut Doc) {
    use crate::components as comp;
    use crate::model::Kind;
    let p = &INVENTORY;
    enable(doc, 3);
    if let Some(Value::Object(m)) = doc.targets.get_mut(TARGET) {
        m.insert("title".into(), json!("Shop"));
    }
    let layout = p.chest(3);
    let (w, h) = layout.canvas();
    let mut bg = Element::new(0, Kind::Panel);
    bg.name = "Background".into();
    (bg.x, bg.y, bg.w, bg.h) = (0.0, 0.0, w, h);
    bg.fill = [198, 198, 198, 255];
    bg.stroke = [55, 55, 55, 255];
    bg.stroke_w = 2.0;
    bg.radius = 0.0;
    doc.add(bg);
    let products: [(&str, &str, i64, i64, &str); 3] = [
        ("DIAMOND_SWORD", "Diamond sword", 11, 250, "sword"),
        ("GOLDEN_APPLE", "Golden apple", 13, 40, "apple"),
        ("ARROW", "Arrows", 15, 10, "arrows"),
    ];
    for (material, name, slot, price, key) in products {
        let mut item = comp::new_element(comp::find("Item").unwrap());
        item.name = format!("{name} (item)");
        comp::set(&mut item, "material", json!(material));
        comp::set(&mut item, "display_name", json!(name));
        comp::set(&mut item, "lore", json!([format!("Price: {price} coins"), "Click to buy"]));
        place_in_slot(&mut item, &layout, slot);
        let item_id = doc.add(item);
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        s.name = format!("{name} (slot)");
        comp::set(&mut s, "slot", json!(slot));
        comp::set(&mut s, "slot_type", json!("product"));
        comp::set(&mut s, "item", json!(item_id));
        comp::set(&mut s, "interactive", json!(true));
        comp::set(&mut s, "action", json!(format!("shop.buy:{key}")));
        place_in_slot(&mut s, &layout, slot);
        doc.add(s);
    }
    for (material, name, slot, action) in [("ARROW", "Previous page", 18, "shop.prev"), ("SPECTRAL_ARROW", "Next page", 26, "shop.next")] {
        let mut item = comp::new_element(comp::find("Item").unwrap());
        item.name = format!("{name} (item)");
        comp::set(&mut item, "material", json!(material));
        comp::set(&mut item, "display_name", json!(name));
        place_in_slot(&mut item, &layout, slot);
        let item_id = doc.add(item);
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        s.name = format!("{name} (slot)");
        comp::set(&mut s, "slot", json!(slot));
        comp::set(&mut s, "slot_type", json!("button"));
        comp::set(&mut s, "item", json!(item_id));
        comp::set(&mut s, "interactive", json!(true));
        comp::set(&mut s, "action", json!(action));
        place_in_slot(&mut s, &layout, slot);
        doc.add(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components as comp;
    use crate::model::Kind;

    fn doc(rows: i64) -> Doc {
        let mut d = Doc::empty(176.0, 168.0);
        enable(&mut d, rows);
        d
    }
    fn slot(d: &mut Doc, n: i64) -> u64 {
        let mut e = comp::new_element(comp::find("InventorySlot").unwrap());
        comp::set(&mut e, "slot", json!(n));
        d.add(e)
    }
    fn msgs(d: &Doc) -> Vec<(bool, String)> {
        validate(d).into_iter().map(|f| (f.error, f.args.iter().fold(f.template.to_string(), |t, a| t.replacen("{}", a, 1)))).collect()
    }

    #[test]
    fn the_profile_is_limited_to_paper_1_20_1_vanilla() {
        let p = &INVENTORY;
        assert_eq!((p.id, p.version, p.server, p.client, p.java, p.renderer), ("minecraft.inventory", "1.20.1", "paper", "vanilla", 17, "inventory"));
        assert_eq!(MAX_SLOTS, 54);
        assert!(by_id("minecraft.hud").is_none() && by_id("minecraft.world").is_none());
        assert!(p.components.iter().all(|c| comp::find(c).is_some()), "every component of the profile is registered");
        assert!(comp::COMPONENTS.iter().all(|c| p.allows_component(c.id)), "every registered component is available");
        assert!(p.restrictions.iter().any(|r| r.contains("World UI")) && p.restrictions.iter().any(|r| r.contains("client mod")));
    }

    #[test]
    fn the_component_registry_uses_the_profile_slot_range() {
        let def = comp::find("InventorySlot").unwrap();
        let max = def.props.iter().find(|p| p.key == "slot").map(|p| match p.ty { comp::PropType::Int { max, .. } => max, _ => -1 }).unwrap();
        assert_eq!(max, MAX_SLOTS - 1);
    }

    #[test]
    fn enable_disable_keep_other_data() {
        let mut d = Doc::empty(100.0, 100.0);
        d.targets.insert(TARGET.into(), json!({"future": 1}));
        enable(&mut d, 9);
        assert_eq!(rows(&d, &INVENTORY), 6, "rows are clamped");
        assert_eq!(d.targets[TARGET]["future"], json!(1));
        assert!(of_doc(&d).is_some());
        disable(&mut d);
        assert_eq!(d.targets[TARGET], json!({"future": 1}));
        assert!(of_doc(&d).is_none());
        let mut e = Doc::empty(100.0, 100.0);
        enable(&mut e, 2);
        disable(&mut e);
        assert!(e.targets.is_empty());
    }

    #[test]
    fn a_design_without_the_profile_has_no_findings() {
        let mut d = Doc::empty(100.0, 100.0);
        slot(&mut d, 99);
        d.add(crate::model::Element::new(0, Kind::Panel));
        assert!(validate(&d).is_empty() && review_problems(&d).is_empty());
        d.targets.insert(TARGET.into(), json!({"profile": "hud"}));
        assert!(of_doc(&d).is_none() && validate(&d).is_empty());
    }

    #[test]
    fn geometry_matches_the_vanilla_chest_screen() {
        let p = &INVENTORY;
        assert_eq!(p.chest(3).canvas(), (176.0, 168.0));
        assert_eq!(p.chest(6).canvas(), (176.0, 222.0));
        assert_eq!(p.chest(3).slot_rect(0), [8.0, 18.0, 16.0, 16.0]);
        assert_eq!(p.chest(3).slot_rect(10)[..2], [26.0, 36.0]);
        assert_eq!(p.chest(3).player_y, 85.0, "the vanilla chest of 3 rows: 31 + 3 * 18");
        for rows in 1..=6 {
            let l = p.chest(rows);
            for s in 0..l.slot_count() {
                let r = l.slot_rect(s);
                assert_eq!(l.slot_at(r[0] + 1.0, r[1] + 1.0), Some(s));
            }
            assert_eq!(l.slot_at(8.0, 18.0 + 18.0 * rows as f32 + 1.0), None);
        }
        assert_eq!(p.chest(3).slot_at(6.0, 20.0), None);
        assert_eq!(p.chest(3).slot_at(8.0 + 18.0 * 9.0, 20.0), None);
    }

    #[test]
    fn slot_indices_are_checked_against_the_rows() {
        let mut d = doc(3);
        slot(&mut d, 26);
        assert!(msgs(&d).iter().all(|(e, _)| !e));
        let id = slot(&mut d, 27);
        let m = msgs(&d);
        assert!(m.iter().any(|(e, t)| *e && t.contains("Slot 27 does not exist") && t.contains("27 slots")), "{m:?}");
        assert!(review_problems(&d).iter().any(|p| p.id == id && p.level == Level::Error));
        enable(&mut d, 4);
        assert!(msgs(&d).iter().all(|(e, _)| !e));
    }

    #[test]
    fn an_interactive_slot_without_action_is_a_warning() {
        let mut d = doc(3);
        let l = layout(&d, &INVENTORY);
        let mut e = crate::components::new_element(crate::components::find("InventorySlot").unwrap());
        place_in_slot(&mut e, &l, 4);
        crate::components::set(&mut e, "interactive", json!(true));
        d.add(e);
        let found: Vec<_> = msgs(&d).into_iter().filter(|(_, t)| t.contains("interactive but has no action")).collect();
        assert_eq!(found.len(), 1);
        assert!(!found[0].0, "a warning, not an error: the design still exports");
        crate::components::set(&mut d.elements[0], "action", json!("shop.buy:x"));
        assert!(msgs(&d).iter().all(|(_, t)| !t.contains("interactive but has no action")));
    }

    #[test]
    fn the_world_behind_the_container_is_a_setting_of_the_design() {
        let mut d = doc(3);
        assert!(!world(&d));
        assert_eq!(apply_setting(&mut d, "world=true"), Ok(true));
        assert!(world(&d) && settings_json(&d)["world"] == true);
        assert_eq!(apply_setting(&mut d, "world=on"), Ok(false), "already on: nothing changed");
        assert_eq!(apply_setting(&mut d, "show"), Ok(false));
        // it does not disturb the profile or the validation
        assert!(of_doc(&d).is_some() && msgs(&d).iter().all(|(e, _)| !*e));
        assert_eq!(apply_setting(&mut d, "world=false"), Ok(true));
        assert!(!world(&d) && !d.targets[TARGET].as_object().unwrap().contains_key("world"), "off removes the key");
        for bad in ["world", "world=maybe", "colour=red", ""] {
            assert!(apply_setting(&mut d, bad).is_err(), "{bad}");
        }
        let mut plain = Doc::empty(10.0, 10.0);
        assert!(apply_setting(&mut plain, "world=true").is_err(), "needs the profile");
        assert!(plain.targets.is_empty());
        // a design that never used it saves exactly as before
        let json = serde_json::to_string(&doc(3)).unwrap();
        assert!(!json.contains("world"));
    }

    #[test]
    fn settings_are_validated() {
        let mut d = doc(3);
        for bad in [json!(0), json!(7), json!("3"), json!(2.5), json!(null)] {
            d.targets.get_mut(TARGET).unwrap()["rows"] = bad;
            assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("rows")));
        }
        d.targets.get_mut(TARGET).unwrap().as_object_mut().unwrap().remove("rows");
        assert!(msgs(&d).iter().all(|(e, _)| !e), "rows default to 3");
        d.targets.get_mut(TARGET).unwrap()["version"] = json!("1.21");
        assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("supports only Minecraft 1.20.1")));
        d.targets.get_mut(TARGET).unwrap()["version"] = json!("1.20.1");
        d.targets.get_mut(TARGET).unwrap()["server"] = json!("spigot");
        assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("paper")));
        d.targets.get_mut(TARGET).unwrap()["server"] = json!("paper");
        d.targets.get_mut(TARGET).unwrap()["title"] = json!("x".repeat(65));
        assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("title")));
        d.targets.get_mut(TARGET).unwrap()["title"] = json!("Shop");
        assert_eq!(title(&d), "Shop");
        assert!(msgs(&d).iter().all(|(e, _)| !e));
    }

    #[test]
    fn components_and_resources_are_reported() {
        let mut d = doc(3);
        d.add(crate::model::Element::new(0, Kind::Slider));
        d.add(crate::model::Element::new(0, Kind::Slider));
        let mut g = comp::new_element(comp::find("Glyph").unwrap());
        comp::set(&mut g, "key", json!("icon"));
        d.add(g);
        let m = msgs(&d);
        assert!(m.iter().any(|(e, t)| !e && t.contains("2 elements are not Minecraft components")));
        assert!(m.iter().any(|(e, t)| !e && t.contains("resource pack")));
        // a component this profile does not know is an error
        let mut x = crate::model::Element::new(0, Kind::Panel);
        x.targets.insert(TARGET.into(), json!({"component": "Hologram"}));
        d.add(x);
        assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("Hologram")));
    }

    #[test]
    fn placing_items_is_limited_to_input_slots() {
        let mut d = doc(3);
        let mut e = comp::new_element(comp::find("InventorySlot").unwrap());
        comp::set(&mut e, "slot_type", json!("input"));
        comp::set(&mut e, "interactive", json!(true));
        comp::set(&mut e, "allow_place", json!(true));
        let id = d.add(e);
        assert!(msgs(&d).iter().all(|(e, _)| !e));
        d.elements.iter_mut().find(|e| e.id == id).map(|e| comp::set(e, "slot_type", json!("button")));
        assert!(msgs(&d).iter().any(|(e, t)| *e && t.contains("Placing items is not available on button")));
    }

    #[test]
    fn the_contract_for_the_renderer_matches_the_profile() {
        let c = contract_json(&INVENTORY);
        assert_eq!(c["id"], "minecraft.inventory");
        assert_eq!(c["inventory"]["max_slots"], 54);
        assert_eq!(c["inventory"]["columns"], 9);
        assert_eq!(c["components"], json!(["Item", "Glyph", "InventorySlot"]));
        assert!(c["interactions"].as_array().unwrap().iter().any(|i| i["id"] == "drag" && i["only_on"] == json!(["input"])));
        // there is no World UI or HUD in the contract
        let text = c.to_string().to_lowercase();
        assert!(!text.contains("\"hud\"") && !text.contains("\"world\""));
    }

    #[test]
    fn profile_data_survives_save_and_load_and_exporters_ignore_it() {
        let mut d = doc(5);
        slot(&mut d, 3);
        let text = serde_json::to_string_pretty(&d).unwrap();
        let back = Doc::from_json_str(&text).unwrap();
        assert_eq!(back.targets, d.targets);
        assert_eq!(rows(&back, &INVENTORY), 5);
        let mut plain = d.clone();
        disable(&mut plain);
        assert_eq!(crate::export::ugui::json(&d, true), crate::export::ugui::json(&plain, true));
    }

    /// Escribe la tienda de ejemplo como proyecto para abrirla desde Archivo > Abrir:
    /// `LIENZO_WRITE_SHOP=<ruta> cargo test write_the_shop_example -- --ignored`.
    #[test]
    #[ignore]
    fn write_the_shop_example() {
        let Some(path) = std::env::var_os("LIENZO_WRITE_SHOP") else { return };
        let mut d = Doc::empty(10.0, 10.0);
        d.title = "tienda".into();
        add_shop_example(&mut d);
        (d.width, d.height) = INVENTORY.chest(3).canvas();
        std::fs::write(path, serde_json::to_string_pretty(&d).unwrap()).unwrap();
    }

    #[test]
    fn the_shop_example_is_a_valid_design_for_the_profile() {
        let mut d = Doc::empty(10.0, 10.0);
        add_shop_example(&mut d);
        assert_eq!(rows(&d, &INVENTORY), 3);
        assert_eq!(title(&d), "Shop");
        let bad: Vec<_> = msgs(&d).into_iter().filter(|(e, _)| *e).collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert!(comp::validate_doc(&d).iter().all(|(_, _, i)| !i.error), "{:?}", comp::validate_doc(&d).iter().map(|x| x.2.message()).collect::<Vec<_>>());
        let slots: Vec<_> = d.elements.iter().filter(|e| comp::marker(e) == Some("InventorySlot")).collect();
        assert_eq!(slots.len(), 5);
        // every slot sits on its own cell and points at an Item on the same cell
        for s in slots {
            let n = comp::get(s, "slot").and_then(|v| v.as_i64()).unwrap();
            assert_eq!(slot_under(s, &INVENTORY.chest(3)), Some(n));
            let item = d.get(comp::get(s, "item").and_then(|v| v.as_u64()).unwrap()).unwrap();
            assert_eq!(comp::marker(item), Some("Item"));
            assert_eq!((item.x, item.y), (s.x, s.y));
            assert!(comp::get(s, "action").and_then(|v| v.as_str()).is_some_and(|a| a.starts_with("shop.")));
        }
        assert!(d.elements.iter().any(|e| comp::get(e, "lore").and_then(|v| v.as_array()).is_some_and(|l| l.iter().any(|x| x.as_str().is_some_and(|t| t.starts_with("Price"))))));
        // it saves and loads as a normal Lienzo UI project
        let back = Doc::from_json_str(&serde_json::to_string_pretty(&d).unwrap()).unwrap();
        assert_eq!(back.elements.len(), d.elements.len());
        assert_eq!(back.targets, d.targets);
    }

    #[test]
    fn place_in_slot_and_slot_under_agree() {
        let mut e = crate::model::Element::new(0, Kind::Panel);
        e.rot = 30.0;
        place_in_slot(&mut e, &INVENTORY.chest(2), 14);
        assert_eq!(slot_under(&e, &INVENTORY.chest(2)), Some(14));
        assert_eq!(slot_under(&e, &INVENTORY.chest(1)), None, "slot 14 does not exist with 1 row");
        assert_eq!(e.rot, 0.0);
    }

    #[test]
    fn every_screen_has_a_consistent_layout() {
        let mut ids = std::collections::HashSet::new();
        for s in SCREENS.iter() {
            assert!(ids.insert(s.id), "duplicate screen {}", s.id);
            if s.chest_rows {
                continue;
            }
            assert!(!s.slots.is_empty());
            for q in s.slots {
                assert!(q[0] >= 0.0 && q[1] >= 0.0 && q[0] + 16.0 <= s.width && q[1] + 16.0 <= s.player_y, "{}: a slot is outside the top part", s.id);
            }
            // no two slots overlap
            for (i, a) in s.slots.iter().enumerate() {
                for b in &s.slots[i + 1..] {
                    assert!((a[0] - b[0]).abs() >= 16.0 || (a[1] - b[1]).abs() >= 16.0, "{}: two slots overlap", s.id);
                }
            }
            assert!(s.player_y + 58.0 + 16.0 <= s.height, "{}: the hotbar does not fit", s.id);
        }
        let mut d = Doc::empty(10.0, 10.0);
        enable(&mut d, 3);
        set_screen(&mut d, "hopper");
        let l = layout(&d, &INVENTORY);
        assert_eq!((l.slot_count(), l.canvas()), (5, (176.0, 133.0)));
        set_screen(&mut d, "nowhere");
        assert!(validate(&d).iter().any(|f| f.error && f.template.contains("does not exist")));
        set_screen(&mut d, "chest");
        assert_eq!(layout(&d, &INVENTORY).slot_count(), 27);
    }
}
