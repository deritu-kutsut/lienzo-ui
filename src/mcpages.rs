//! Pages of a Minecraft design: several inventory interfaces in one file, so a button of one can open another.
//!
//! The page on screen lives in the design itself (`Doc::elements`, and `screen`/`rows`/`title` in
//! `Doc::targets["minecraft"]`), so the editor, the canvas and the exporter work on it unchanged. The other pages are
//! kept in `Doc::pages`. Switching swaps them. Element ids stay unique across pages (`next_id` never goes back), so a
//! page can be moved or copied without renumbering.
//!
//! Each page exports as its own interface: the first page is `<design>` and the others `<design>_<page>`; a slot opens
//! another page with the action `dui.open:<interface id>` (see `open_action`).

use crate::docext::{valid_page_id, Page, MAX_PAGES, MAX_PAGE_ID, MAX_PAGE_NAME};
use crate::model::Doc;
use serde_json::Value;

/// Keys of `targets.minecraft` that belong to one page (the profile, version and server are shared by all pages).
const PAGE_KEYS: [&str; 3] = ["screen", "rows", "title"];
const TARGET: &str = crate::components::TARGET;

#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub id: String,
    pub name: String,
    pub live: bool,
}

/// The pages in order (a design without pages has one, `main`).
pub fn list(doc: &Doc) -> Vec<Info> {
    if doc.pages.is_empty() {
        return vec![Info { id: "main".into(), name: "Main".into(), live: true }];
    }
    doc.pages.iter().map(|p| Info { id: p.id.clone(), name: p.name.clone(), live: p.id == doc.page }).collect()
}

/// Turns a single-page design into a design with one page, `main`, on screen.
pub fn ensure(doc: &mut Doc) {
    if doc.pages.is_empty() {
        doc.pages.push(Page { id: "main".into(), name: "Main".into(), ..Default::default() });
        doc.page = "main".into();
    }
}

fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars().flat_map(|c| c.to_lowercase()) {
        let c = if c.is_ascii_alphanumeric() { c } else { '-' };
        if c == '-' && (s.is_empty() || s.ends_with('-')) {
            continue;
        }
        s.push(c);
    }
    let s: String = s.trim_end_matches('-').chars().take(MAX_PAGE_ID).collect();
    if valid_page_id(&s) {
        s
    } else {
        "page".into()
    }
}

fn unique_id(doc: &Doc, name: &str) -> String {
    let base = slug(name);
    let mut id = base.clone();
    let mut n = 2;
    while doc.pages.iter().any(|p| p.id == id) {
        let suffix = format!("-{n}");
        id = format!("{}{}", base.chars().take(MAX_PAGE_ID - suffix.len()).collect::<String>(), suffix);
        n += 1;
    }
    id
}

fn clean_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control()).take(MAX_PAGE_NAME).collect();
    n.trim().to_string()
}

/// The settings of the page on screen (`screen`, `rows`, `title`) as they are in the design.
fn live_settings(doc: &Doc) -> crate::docext::TargetData {
    let mut t = crate::docext::TargetData::new();
    if let Some(m) = doc.targets.get(TARGET).and_then(|v| v.as_object()) {
        let mut out = serde_json::Map::new();
        for k in PAGE_KEYS {
            if let Some(v) = m.get(k) {
                out.insert(k.into(), v.clone());
            }
        }
        if !out.is_empty() {
            t.insert(TARGET.into(), Value::Object(out));
        }
    }
    t
}

/// Writes the settings of a page onto the design (keys the page lacks are removed).
fn apply_settings(doc: &mut Doc, t: &crate::docext::TargetData) {
    let from = t.get(TARGET).and_then(|v| v.as_object());
    if from.is_none() && !doc.targets.contains_key(TARGET) {
        return;
    }
    let entry = doc.targets.entry(TARGET.into()).or_insert_with(|| Value::Object(Default::default()));
    if let Some(m) = entry.as_object_mut() {
        for k in PAGE_KEYS {
            match from.and_then(|f| f.get(k)) {
                Some(v) => {
                    m.insert(k.into(), v.clone());
                }
                None => {
                    m.remove(k);
                }
            }
        }
    }
}

/// Adds an empty page with the same screen as the one on screen and returns its id. `None` at the limit.
pub fn add(doc: &mut Doc, name: &str) -> Option<String> {
    ensure(doc);
    if doc.pages.len() >= MAX_PAGES {
        return None;
    }
    let name = clean_name(name);
    let name = if name.is_empty() { format!("Page {}", doc.pages.len() + 1) } else { name };
    let id = unique_id(doc, &name);
    let mut targets = live_settings(doc);
    // the title of the inventory is the name of the page until the user changes it
    if let Some(m) = targets.get_mut(TARGET).and_then(|v| v.as_object_mut()) {
        m.insert("title".into(), Value::String(name.clone()));
    }
    doc.pages.push(Page { id: id.clone(), name, targets, elements: Vec::new() });
    Some(id)
}

/// Copies a page (its elements keep their ids: ids only need to be unique inside one page). Returns the new id.
pub fn duplicate(doc: &mut Doc, id: &str) -> Option<String> {
    ensure(doc);
    if doc.pages.len() >= MAX_PAGES {
        return None;
    }
    let src = doc.pages.iter().position(|p| p.id == id)?;
    let mut copy = doc.pages[src].clone();
    if copy.id == doc.page {
        copy.elements = doc.elements.clone();
        copy.targets = live_settings(doc);
    }
    let name = crate::i18n::tf("{} copy", &[&copy.name]);
    copy.name = clean_name(&name);
    copy.id = unique_id(doc, &copy.name);
    let new_id = copy.id.clone();
    doc.pages.insert(src + 1, copy);
    Some(new_id)
}

/// Brings a page on screen: the one that was on screen is stashed in its entry.
pub fn switch(doc: &mut Doc, id: &str) -> bool {
    ensure(doc);
    if id == doc.page {
        return doc.pages.iter().any(|p| p.id == id);
    }
    let Some(to) = doc.pages.iter().position(|p| p.id == id) else { return false };
    let settings = live_settings(doc);
    let live = std::mem::take(&mut doc.elements);
    if let Some(from) = doc.pages.iter_mut().find(|p| p.id == doc.page) {
        from.elements = live;
        from.targets = settings;
    }
    let incoming = std::mem::take(&mut doc.pages[to].elements);
    let targets = std::mem::take(&mut doc.pages[to].targets);
    apply_settings(doc, &targets);
    doc.elements = incoming;
    doc.page = id.to_string();
    // ids are never reused across pages
    let top = doc.elements.iter().map(|e| e.id).max().unwrap_or(0);
    doc.next_id = doc.next_id.max(top + 1);
    true
}

pub fn rename(doc: &mut Doc, id: &str, name: &str) -> bool {
    let name = clean_name(name);
    if name.is_empty() {
        return false;
    }
    match doc.pages.iter_mut().find(|p| p.id == id) {
        Some(p) => {
            p.name = name;
            true
        }
        None => false,
    }
}

/// Removes a page. The last page cannot be removed; removing the one on screen brings its neighbour on screen.
pub fn remove(doc: &mut Doc, id: &str) -> bool {
    if doc.pages.len() <= 1 {
        return false;
    }
    let Some(i) = doc.pages.iter().position(|p| p.id == id) else { return false };
    if doc.pages[i].id == doc.page {
        let next = if i + 1 < doc.pages.len() { i + 1 } else { i - 1 };
        let next_id = doc.pages[next].id.clone();
        switch(doc, &next_id);
    }
    doc.pages.retain(|p| p.id != id);
    true
}

/// Moves a page one place (`-1` earlier, `1` later). The first page is the one `/dui open <design>` opens.
pub fn move_by(doc: &mut Doc, id: &str, delta: i32) -> bool {
    let Some(i) = doc.pages.iter().position(|p| p.id == id) else { return false };
    let j = i as i64 + delta as i64;
    if j < 0 || j as usize >= doc.pages.len() {
        return false;
    }
    doc.pages.swap(i, j as usize);
    true
}

/// Runtime id of the interface a page exports as: the first page takes the design's id, the others add their own.
pub fn interface_id(doc: &Doc, page: &str) -> String {
    let base = crate::export::minecraft::interface_id(doc);
    if doc.pages.first().map_or(true, |p| p.id == page) {
        base
    } else {
        format!("{base}_{}", page.replace('-', "_"))
    }
}

/// The page that exports as the interface `id` (`None` in a design without pages or when no page has that id).
pub fn page_for_interface(doc: &Doc, id: &str) -> Option<String> {
    doc.pages.iter().find(|p| interface_id(doc, &p.id) == id).map(|p| p.id.clone())
}

/// The action of a slot that opens another page.
pub fn open_action(doc: &Doc, page: &str) -> String {
    format!("dui.open:{}", interface_id(doc, page))
}

/// Every page as a design of its own, with the id it exports as. A design without pages gives itself.
pub fn materialize(doc: &Doc) -> Vec<(String, Doc)> {
    if doc.pages.is_empty() {
        return vec![(crate::export::minecraft::interface_id(doc), doc.clone())];
    }
    let mut out = Vec::new();
    for p in &doc.pages {
        let mut d = doc.clone();
        d.pages.clear();
        d.page.clear();
        if p.id != doc.page {
            d.elements = p.elements.clone();
            apply_settings(&mut d, &p.targets);
        }
        let id = interface_id(doc, &p.id);
        // the exporter names the interface after the design title
        d.title = id.clone();
        out.push((id, d));
    }
    out
}

/// The pages as JSON: id, name, whether it is the one on screen, the interface id it exports as and the action that opens it.
pub fn describe(doc: &Doc) -> serde_json::Value {
    let pages: Vec<serde_json::Value> = list(doc)
        .into_iter()
        .map(|p| serde_json::json!({ "id": p.id, "name": p.name, "live": p.live, "interface": interface_id(doc, &p.id), "open_action": open_action(doc, &p.id) }))
        .collect();
    serde_json::json!({ "pages": pages })
}

/// Runs one operation on the pages of a design, written as text (the headless `--minecraft-pages` and the MCP tool use it):
/// `list`, `add[:<name>]`, `duplicate:<id>`, `move:<id>:<-1|1>`, `remove:<id>`, `rename:<id>:<name>`, `switch:<id>`,
/// `open-action:<id>`. Returns the answer as JSON (it always carries the pages) and whether the design changed.
pub fn run_op(doc: &mut Doc, spec: &str) -> Result<(serde_json::Value, bool), String> {
    let mut parts = spec.splitn(3, ':');
    let op = parts.next().unwrap_or("").trim().to_ascii_lowercase();
    let a = parts.next().map(|s| s.to_string());
    let b = parts.next().map(|s| s.to_string());
    let need_id = |a: &Option<String>| -> Result<String, String> {
        let id = a.clone().filter(|s| !s.is_empty()).ok_or_else(|| format!("'{op}' needs a page id: {op}:<id>"))?;
        if doc.pages.iter().any(|p| p.id == id) || (doc.pages.is_empty() && id == "main") {
            Ok(id)
        } else {
            Err(format!("there is no page '{id}' (pages: {})", list(doc).iter().map(|p| p.id.clone()).collect::<Vec<_>>().join(", ")))
        }
    };
    let mut extra = serde_json::Map::new();
    let changed = match op.as_str() {
        "list" => false,
        "add" => {
            let id = add(doc, a.as_deref().unwrap_or("")).ok_or("a design can have at most 32 pages")?;
            extra.insert("id".into(), serde_json::json!(id));
            true
        }
        "duplicate" => {
            let id = need_id(&a)?;
            let new = duplicate(doc, &id).ok_or("a design can have at most 32 pages")?;
            extra.insert("id".into(), serde_json::json!(new));
            true
        }
        "move" => {
            let id = need_id(&a)?;
            let delta: i32 = b.as_deref().unwrap_or("").trim().parse().map_err(|_| "move needs a step: move:<id>:<-1 or 1>".to_string())?;
            if delta == 0 || delta.abs() > 31 {
                return Err("the step of move must be between -31 and 31, not 0".into());
            }
            ensure(doc);
            let moved = move_by(doc, &id, delta);
            extra.insert("moved".into(), serde_json::json!(moved));
            moved
        }
        "remove" => {
            let id = need_id(&a)?;
            if !remove(doc, &id) {
                return Err("the last page cannot be removed".into());
            }
            true
        }
        "rename" => {
            let id = need_id(&a)?;
            if !rename(doc, &id, b.as_deref().unwrap_or("")) {
                return Err("rename needs a name: rename:<id>:<name>".into());
            }
            true
        }
        "switch" => {
            let id = need_id(&a)?;
            switch(doc, &id)
        }
        "open-action" => {
            let id = need_id(&a)?;
            extra.insert("action".into(), serde_json::json!(open_action(doc, &id)));
            false
        }
        other => return Err(format!("unknown operation '{other}': use list, add, duplicate, move, remove, rename, switch or open-action")),
    };
    let mut out = describe(doc);
    if let Some(o) = out.as_object_mut() {
        o.extend(extra);
    }
    Ok((out, changed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Element, Kind};

    fn doc() -> Doc {
        let mut d = Doc::empty(704.0, 664.0);
        d.title = "Shop".into();
        crate::mcprofile::enable(&mut d, 3);
        let mut e = Element::new(0, Kind::Panel);
        e.name = "bg".into();
        d.add(e);
        d
    }

    fn names(d: &Doc) -> Vec<String> {
        d.elements.iter().map(|e| e.name.clone()).collect()
    }

    #[test]
    fn the_text_operations_drive_every_page_action() {
        let _l = crate::i18n::test_lock();
        crate::i18n::set("en");
        let mut d = doc();
        let ids = |d: &Doc| list(d).into_iter().map(|p| p.id).collect::<Vec<_>>();
        let (v, changed) = run_op(&mut d, "list").unwrap();
        assert!(!changed && v["pages"][0]["id"] == "main" && v["pages"][0]["live"] == true);
        let (v, changed) = run_op(&mut d, "add:Crates & more").unwrap();
        assert!(changed && v["id"] == "crates-more");
        run_op(&mut d, "add:Third").unwrap();
        assert_eq!(ids(&d), vec!["main", "crates-more", "third"]);
        let (v, _) = run_op(&mut d, "duplicate:third").unwrap();
        assert_eq!(v["id"], "third-copy");
        // move later, then earlier
        let (v, changed) = run_op(&mut d, "move:main:1").unwrap();
        assert!(changed && v["moved"] == true);
        assert_eq!(ids(&d), vec!["crates-more", "main", "third", "third-copy"]);
        assert!(!run_op(&mut d, "move:crates-more:-1").unwrap().1, "the first page cannot go earlier");
        let (v, changed) = run_op(&mut d, "open-action:third").unwrap();
        assert!(!changed && v["action"] == "dui.open:shop_third");
        run_op(&mut d, "rename:third:Tercera").unwrap();
        assert_eq!(list(&d).iter().find(|p| p.id == "third").unwrap().name, "Tercera");
        run_op(&mut d, "switch:third").unwrap();
        assert_eq!(d.page, "third");
        // removing the page on screen brings its neighbour on screen
        run_op(&mut d, "remove:third").unwrap();
        assert_eq!(ids(&d), vec!["crates-more", "main", "third-copy"]);
        assert!(list(&d).iter().filter(|p| p.live).count() == 1);
        // errors say what is wrong and leave the design alone
        let before = d.clone();
        for bad in ["remove:nope", "move:main", "move:main:x", "move:main:0", "rename:main:", "frobnicate", "duplicate", ""] {
            assert!(run_op(&mut d, bad).is_err(), "{bad}");
        }
        assert_eq!(d, before);
        let e = run_op(&mut d, "remove:nope").unwrap_err();
        assert!(e.contains("crates-more, main, third-copy"), "{e}");
        // the last page stays
        let mut one = doc();
        assert!(run_op(&mut one, "remove:main").is_err());
    }

    #[test]
    fn a_design_without_pages_has_one_and_stays_unchanged() {
        let d = doc();
        assert_eq!(list(&d), vec![Info { id: "main".into(), name: "Main".into(), live: true }]);
        assert!(d.pages.is_empty() && d.page.is_empty());
        assert_eq!(materialize(&d).len(), 1);
    }

    #[test]
    fn switching_keeps_each_page_its_own_elements_and_screen() {
        let mut d = doc();
        let crates = add(&mut d, "Crates").unwrap();
        assert_eq!(d.pages.len(), 2);
        assert!(switch(&mut d, &crates));
        assert!(d.elements.is_empty(), "a new page starts empty");
        crate::mcprofile::set_screen(&mut d, "hopper");
        let mut e = Element::new(0, Kind::Text);
        e.name = "crate title".into();
        d.add(e);
        assert!(switch(&mut d, "main"));
        assert_eq!(names(&d), vec!["bg"]);
        assert_eq!(crate::mcprofile::screen_id(&d), "chest");
        assert!(switch(&mut d, &crates));
        assert_eq!(names(&d), vec!["crate title"]);
        assert_eq!(crate::mcprofile::screen_id(&d), "hopper");
        assert_eq!(crate::mcprofile::title(&d), "Crates");
        // the profile is shared
        assert!(crate::mcprofile::of_doc(&d).is_some());
    }

    #[test]
    fn element_ids_are_never_reused_across_pages() {
        let mut d = doc();
        let p2 = add(&mut d, "Two").unwrap();
        switch(&mut d, &p2);
        let a = d.add(Element::new(0, Kind::Panel));
        switch(&mut d, "main");
        let b = d.add(Element::new(0, Kind::Panel));
        assert_ne!(a, b);
        assert!(d.elements.iter().all(|e| e.id != a));
    }

    #[test]
    fn pages_have_unique_valid_ids_and_a_limit() {
        let mut d = doc();
        let a = add(&mut d, "Crates!").unwrap();
        let b = add(&mut d, "Crates!").unwrap();
        assert_eq!((a.as_str(), b.as_str()), ("crates", "crates-2"));
        assert!(valid_page_id(&add(&mut d, "ÁÉ ñ ??").unwrap()));
        while add(&mut d, "x").is_some() {}
        assert_eq!(d.pages.len(), MAX_PAGES);
    }

    #[test]
    fn the_last_page_stays_and_removing_the_live_one_brings_a_neighbour() {
        let mut d = doc();
        assert!(!remove(&mut d, "main"));
        let p2 = add(&mut d, "Two").unwrap();
        assert!(remove(&mut d, "main"));
        assert_eq!(d.page, p2);
        assert_eq!(d.pages.len(), 1);
        assert_eq!(names(&d), Vec::<String>::new(), "main's elements went with it; two was empty");
        assert!(!remove(&mut d, &p2));
    }

    #[test]
    fn duplicate_copies_the_live_page_content() {
        let _l = crate::i18n::test_lock();
        crate::i18n::set("en");
        let mut d = doc();
        ensure(&mut d);
        let c = duplicate(&mut d, "main").unwrap();
        assert_eq!(c, "main-copy");
        switch(&mut d, &c);
        assert_eq!(names(&d), vec!["bg"]);
    }

    #[test]
    fn the_first_page_exports_as_the_design_and_the_others_add_their_id() {
        let mut d = doc();
        let p = add(&mut d, "Crate Menu").unwrap();
        assert_eq!(interface_id(&d, "main"), "shop");
        assert_eq!(interface_id(&d, &p), "shop_crate_menu");
        assert_eq!(open_action(&d, &p), "dui.open:shop_crate_menu");
        let all = materialize(&d);
        assert_eq!(all.iter().map(|(i, _)| i.as_str()).collect::<Vec<_>>(), vec!["shop", "shop_crate_menu"]);
        assert_eq!(all[0].1.elements.len(), 1);
        assert!(all[1].1.elements.is_empty());
        assert!(all.iter().all(|(_, x)| x.pages.is_empty()));
        // moving the second page first makes it the entry
        move_by(&mut d, &p, -1);
        assert_eq!(interface_id(&d, &p), "shop");
    }

    #[test]
    fn pages_survive_a_save_and_load_and_a_damaged_file_stays_valid() {
        let mut d = doc();
        let p = add(&mut d, "Crates").unwrap();
        switch(&mut d, &p);
        d.add(Element::new(0, Kind::Text));
        let json = serde_json::to_string(&d).unwrap();
        let mut back: Doc = serde_json::from_str(&json).unwrap();
        back.sanitize_ext();
        assert_eq!(back.pages.len(), 2);
        assert_eq!(back.page, p);
        assert_eq!(back.elements.len(), 1);
        let main = back.pages.iter().find(|x| x.id == "main").unwrap();
        assert_eq!(main.elements.len(), 1);
        // damaged: the page on screen is not listed, ids repeat or are invalid
        let mut bad = back.clone();
        bad.page = "ghost".into();
        bad.pages.push(Page { id: "main".into(), ..Default::default() });
        bad.pages.push(Page { id: "BAD ID".into(), ..Default::default() });
        bad.sanitize_ext();
        assert!(bad.pages.iter().any(|x| x.id == bad.page));
        let ids: std::collections::HashSet<_> = bad.pages.iter().map(|x| x.id.clone()).collect();
        assert_eq!(ids.len(), bad.pages.len());
        assert!(bad.pages.iter().all(|x| valid_page_id(&x.id)));
        assert!(bad.pages.iter().any(|x| x.id == "main" && x.elements.len() == 1), "a stashed page keeps its elements");
    }

    #[test]
    fn every_page_is_written_as_its_own_interface() {
        let dir = std::env::temp_dir().join(format!("lienzo-pages-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("server.properties"), "").unwrap();
        let mut d = doc();
        let p = add(&mut d, "Crates").unwrap();
        let plan = crate::export::minecraft::write_minecraft_package_plan(&d, &dir, false).unwrap();
        let rels: Vec<&str> = plan.iter().map(|(r, _)| r.as_str()).collect();
        assert!(rels.contains(&"plugins/DalytriaUI/interfaces/shop.dui.json"), "{rels:?}");
        assert!(rels.contains(&"plugins/DalytriaUI/interfaces/shop_crates.dui.json"), "{rels:?}");
        let second: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("plugins/DalytriaUI/interfaces/shop_crates.dui.json")).unwrap()).unwrap();
        assert_eq!(second["id"], "shop_crates");
        assert_eq!(second["title"], "Crates");
        assert_eq!(open_action(&d, &p), "dui.open:shop_crates");
        // writing again changes nothing
        let again = crate::export::minecraft::write_minecraft_package_plan(&d, &dir, true).unwrap();
        assert!(again.iter().all(|(_, c)| *c == crate::export::Change::Unchanged));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_single_page_design_file_does_not_gain_page_fields() {
        let json = serde_json::to_string(&doc()).unwrap();
        assert!(!json.contains("\"pages\"") && !json.contains("\"page\""));
    }
}
