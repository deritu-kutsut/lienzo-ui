//! Golden-file tests of every exporter: the exact output of each engine for a fixed set of designs is stored under
//! `tests/golden/` and any difference fails the test. They exist to prove that changes to the model (new fields,
//! new targets) do not alter what the existing exporters write.
//!
//! Regenerate on purpose (after an intended change of an exporter) with `LIENZO_BLESS=1 cargo test golden`.
//!
//! Normalisation (the only one): line endings are compared as `\n` (git may check files out with CRLF) and the
//! temporary project folder is written as `<ROOT>`. Files bigger than [`FULL_LIMIT`] are stored as size + hash.

use super::engine::{write_package_plan, Engine};
use crate::model::{self, Doc};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const FULL_LIMIT: usize = 24_000;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The designs every exporter is run on: the real example designs plus the first built-in template.
fn fixtures() -> Vec<(String, Doc)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(manifest().join("designs"))
        .expect("designs folder")
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.is_file() && p.to_string_lossy().ends_with(".editorgui.json"))
        .collect();
    files.sort();
    assert!(files.len() >= 5, "the example designs are missing");
    let mut out = Vec::new();
    for p in files {
        let name = p.file_name().unwrap().to_string_lossy().replace(".editorgui.json", "");
        let text = std::fs::read_to_string(&p).unwrap();
        out.push((name, Doc::from_json_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))));
    }
    out.push(("template-0".into(), model::template(0, 1920.0, 1080.0)));
    out
}

fn fnv64(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn project(engine: Engine, tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lienzo_golden_{}_{}_{}", engine.key(), tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let w = |rel: &str, text: &str| {
        let p = d.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    match engine {
        Engine::Unity => {
            std::fs::create_dir_all(d.join("Assets")).unwrap();
            std::fs::create_dir_all(d.join("ProjectSettings")).unwrap();
        }
        Engine::Unreal => w("Game.uproject", "{}"),
        Engine::Godot => w("project.godot", "config_version=5\n"),
        Engine::Roblox => w("default.project.json", "{}"),
        Engine::Fortnite => {
            w("Island.uefnproject", "{}");
            w("Island.uproject", "{}");
            std::fs::create_dir_all(d.join("Plugins/Island/Content")).unwrap();
        }
        Engine::RpgMakerMv => w("Game.rpgproject", "RPGMV 1.6.2"),
        Engine::VisualNovelMaker => {
            w("Game.vnproject", "{}");
            w("data/SUMMARIES.json", "{\"items\":{}}");
        }
        Engine::RpgInABox => {
            w("game.config", "{}");
            std::fs::create_dir_all(d.join("maps")).unwrap();
        }
        Engine::Minecraft => w("server.properties", "motd=test
"),
    }
    d
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_path_buf());
        }
    }
}

fn normalize(s: &str, root: &Path) -> String {
    let mut t = s.replace("\r\n", "\n");
    t = t.replace(&format!("Lienzo UI {}", crate::updater::CURRENT_VERSION), "Lienzo UI <VERSION>");
    let r = root.to_string_lossy().to_string();
    for form in [r.clone(), r.replace('\\', "/"), r.replace('\\', "\\\\")] {
        if !form.is_empty() {
            t = t.replace(&form, "<ROOT>");
        }
    }
    t
}

/// Every file under `root`, sorted by path, as one text.
fn snapshot(root: &Path) -> String {
    let mut files = Vec::new();
    walk(root, root, &mut files);
    let mut out = String::new();
    for rel in files {
        let bytes = std::fs::read(root.join(&rel)).unwrap();
        let name = rel.to_string_lossy().replace('\\', "/");
        match String::from_utf8(bytes.clone()) {
            Ok(text) if text.len() <= FULL_LIMIT => {
                let _ = writeln!(out, "=== {name} ===");
                let n = normalize(&text, root);
                out.push_str(&n);
                if !n.ends_with('\n') {
                    out.push('\n');
                }
            }
            Ok(text) => {
                let n = normalize(&text, root);
                let _ = writeln!(out, "=== {name} [large text {} bytes fnv64={:016x}] ===", n.len(), fnv64(n.as_bytes()));
            }
            Err(_) => {
                let _ = writeln!(out, "=== {name} [binary {} bytes fnv64={:016x}] ===", bytes.len(), fnv64(&bytes));
            }
        }
    }
    out
}

fn check(rel: &str, actual: &str) {
    let path = manifest().join("tests/golden").join(rel);
    let actual = actual.replace("\r\n", "\n");
    if std::env::var_os("LIENZO_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual.as_bytes()).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing golden file {rel}: create it on purpose with LIENZO_BLESS=1 cargo test golden"))
        .replace("\r\n", "\n");
    if want != actual {
        let line = want.lines().zip(actual.lines()).position(|(a, b)| a != b).unwrap_or_else(|| want.lines().count().min(actual.lines().count()));
        panic!(
            "the output of the exporter changed ({rel}, first difference at line {}):\n  golden: {:?}\n  now:    {:?}\n(if the change is intended: LIENZO_BLESS=1 cargo test golden)",
            line + 1,
            want.lines().nth(line).unwrap_or("<end>"),
            actual.lines().nth(line).unwrap_or("<end>")
        );
    }
}

fn export_snapshot(engine: Engine, doc: &Doc, tag: &str) -> String {
    let root = project(engine, tag);
    write_package_plan(doc, &root, Some(engine), false).unwrap_or_else(|e| panic!("{} / {tag}: {e}", engine.key()));
    let s = snapshot(&root);
    let _ = std::fs::remove_dir_all(&root);
    s
}

#[test]
fn golden_engine_packages() {
    for (name, doc) in fixtures() {
        // `hud_pixel` uses pictures that the engines copy from the user's picture library (%APPDATA%): the result would
        // depend on the machine. It is still covered by `golden_direct_outputs` and the round trip.
        if name == "hud_pixel" {
            continue;
        }
        // Minecraft needs a design with the inventory profile: it has its own golden test below
        for engine in Engine::ALL.into_iter().filter(|e| *e != Engine::Minecraft) {
            let s = export_snapshot(engine, &doc, &name);
            check(&format!("{}/{}.txt", engine.key(), name), &s);
        }
    }
}

/// The text generators of the Unity outputs and the single-file ones, independent of which outputs a design enables.
#[test]
fn golden_direct_outputs() {
    for (name, doc) in fixtures() {
        let mut s = String::new();
        let mut part = |label: &str, text: String| {
            let _ = writeln!(s, "=== {label} ===");
            s.push_str(&text.replace("\r\n", "\n"));
            if !s.ends_with('\n') {
                s.push('\n');
            }
        };
        part("ugui.json(project)", super::ugui::json(&doc, true));
        part("ugui.json(standalone)", super::ugui::json(&doc, false));
        part("uitk.uxml", super::uitk::uxml(&doc));
        part("uitk.uss", super::uitk::uss(&doc));
        part("imgui.script", super::imgui::script(&doc));
        part("view.base_script", super::view::base_script(&doc));
        part("godot.tscn", super::godot::tscn(&doc));
        part("roblox.rbxmx", super::roblox::rbxmx(&doc));
        part("fortnite.verse", super::fortnite::verse(&doc));
        check(&format!("direct/{name}.txt"), &s);
    }
}

/// The golden files are only meaningful when an export is reproducible: two runs into different folders must agree.
#[test]
fn exports_are_deterministic() {
    let (_, doc) = fixtures().remove(0);
    for engine in Engine::ALL.into_iter().filter(|e| *e != Engine::Minecraft) {
        let a = export_snapshot(engine, &doc, "run_a");
        let b = export_snapshot(engine, &doc, "run_b");
        assert_eq!(a, b, "{} export is not reproducible", engine.key());
    }
    let mut shop = Doc::empty(10.0, 10.0);
    crate::mcprofile::add_shop_example(&mut shop);
    assert_eq!(export_snapshot(Engine::Minecraft, &shop, "run_a"), export_snapshot(Engine::Minecraft, &shop, "run_b"), "minecraft export is not reproducible");
}

// ---------------------------------------------------------------------------------------------------------------------
// Round trip of design files: load -> save -> load. The golden file records what the save does to each file (keys that
// disappear, values that change) so any change of that behaviour is visible and has to be intended.
// ---------------------------------------------------------------------------------------------------------------------

use serde_json::Value;

/// Files to round-trip: the example designs and the legacy fixtures.
fn round_trip_inputs() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (dir, prefix) in [("designs", "designs"), ("tests/fixtures/legacy", "legacy")] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(manifest().join(dir))
            .unwrap()
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.to_string_lossy().ends_with(".editorgui.json"))
            .collect();
        files.sort();
        for p in files {
            let name = p.file_name().unwrap().to_string_lossy().replace(".editorgui.json", "");
            v.push((format!("{prefix}/{name}"), std::fs::read_to_string(&p).unwrap()));
        }
    }
    v
}

fn same_number(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-4 * a.abs().max(1.0)
}

/// Keys of `orig` that are missing in `saved` ("lost") and values that differ ("changed"). Keys only in `saved`
/// (defaults the program writes) are not reported: they carry no information of the original file.
fn compare(orig: &Value, saved: &Value, path: &str, out: &mut Vec<String>) {
    match (orig, saved) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, va) in a {
                let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                match b.get(k) {
                    None => out.push(format!("lost: {p}")),
                    Some(vb) => compare(va, vb, &p, out),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                out.push(format!("changed: {path} (array of {} -> {})", a.len(), b.len()));
            }
            for (i, (va, vb)) in a.iter().zip(b.iter()).enumerate() {
                compare(va, vb, &format!("{path}[{i}]"), out);
            }
        }
        (Value::Number(a), Value::Number(b)) => {
            if !same_number(a.as_f64().unwrap_or(f64::NAN), b.as_f64().unwrap_or(f64::NAN)) {
                out.push(format!("changed: {path} ({a} -> {b})"));
            }
        }
        (a, b) => {
            if a != b {
                out.push(format!("changed: {path} ({a} -> {b})"));
            }
        }
    }
}

#[test]
fn golden_round_trip_of_design_files() {
    for (name, text) in round_trip_inputs() {
        let doc1 = Doc::from_json_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let saved1 = serde_json::to_string_pretty(&doc1).unwrap();

        // Saving is stable: a second round gives the same file and the same document.
        let doc2 = Doc::from_json_str(&saved1).unwrap_or_else(|e| panic!("{name} (second load): {e}"));
        assert_eq!(doc1, doc2, "{name}: the document changes after a save and a load");
        assert_eq!(saved1, serde_json::to_string_pretty(&doc2).unwrap(), "{name}: the saved text is not stable");

        // What a save does to the original file.
        let orig: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)).unwrap();
        let after: Value = serde_json::from_str(&saved1).unwrap();
        let mut diffs = Vec::new();
        compare(&orig, &after, "", &mut diffs);
        let mut report = format!("elements: {}\n", doc1.elements.len());
        if diffs.is_empty() {
            report.push_str("no key of the original file is lost or changed\n");
        }
        for d in diffs {
            let _ = writeln!(report, "{d}");
        }
        check(&format!("roundtrip/{}.txt", name.replace('/', "__")), &report);
    }
}

/// The Minecraft export of the shop example (no resource pack) and of a design with a Glyph (resource pack, zip hash).
#[test]
fn golden_minecraft_shop() {
    let mut shop = Doc::empty(10.0, 10.0);
    shop.title = "Shop".into();
    crate::mcprofile::add_shop_example(&mut shop);
    check("minecraft/shop.txt", &export_snapshot(Engine::Minecraft, &shop, "shop"));
}

/// Every ready-made piece and a column that places its children: the background picture is part of the snapshot.
#[test]
fn golden_minecraft_pieces() {
    use crate::mcpieces::{marker, palette};
    let mut d = Doc::empty(176.0, 166.0);
    d.title = "Pieces".into();
    crate::mcprofile::enable(&mut d, 3);
    let (mut x, mut y) = (4.0, 4.0);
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
    let mut col = palette().into_iter().map(|(_, e)| e).find(|e| marker(e) == Some("column")).unwrap();
    (col.x, col.y, col.w, col.h) = (100.0, 60.0, 70.0, 70.0);
    let cid = d.add(col);
    for _ in 0..3 {
        let mut b = palette().into_iter().map(|(_, e)| e).find(|e| marker(e) == Some("small_button")).unwrap();
        b.h = 14.0;
        b.parent = Some(cid);
        d.add(b);
    }
    d.normalize();
    d.apply_layouts();
    check("minecraft/pieces.txt", &export_snapshot(Engine::Minecraft, &d, "pieces"));
}

/// Two pages that open one another: one interface file per page.
#[test]
fn golden_minecraft_pages() {
    use crate::components as comp;
    use serde_json::json;
    let mut d = Doc::empty(176.0, 166.0);
    d.title = "Menu".into();
    crate::mcprofile::enable(&mut d, 3);
    let l = crate::mcprofile::layout(&d, &crate::mcprofile::INVENTORY);
    let crates = crate::mcpages::add(&mut d, "Crates").unwrap();
    let to_crates = crate::mcpages::open_action(&d, &crates);
    let to_main = crate::mcpages::open_action(&d, "main");
    let mut slot = |d: &mut Doc, n: i64, material: &str, action: &str| {
        let mut item = comp::new_element(comp::find("Item").unwrap());
        crate::mcprofile::place_in_slot(&mut item, &l, n);
        comp::set(&mut item, "material", json!(material));
        let item_id = d.add(item);
        let mut s = comp::new_element(comp::find("InventorySlot").unwrap());
        crate::mcprofile::place_in_slot(&mut s, &l, n);
        comp::set(&mut s, "slot", json!(n));
        comp::set(&mut s, "interactive", json!(true));
        comp::set(&mut s, "action", json!(action));
        comp::set(&mut s, "item", json!(item_id));
        d.add(s);
    };
    slot(&mut d, 13, "CHEST", &to_crates);
    crate::mcpages::switch(&mut d, &crates);
    slot(&mut d, 13, "ARROW", &to_main);
    crate::mcpages::switch(&mut d, "main");
    check("minecraft/pages.txt", &export_snapshot(Engine::Minecraft, &d, "pages"));
}

#[test]
fn golden_minecraft_glyphs() {
    let dir = std::env::temp_dir().join(format!("lienzo_golden_mcglyph_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("coin.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([250, 200, 20, 255])).save(&png).unwrap();
    let mut d = super::minecraft::tests_support::glyph_doc("coin.png");
    d.title = "Glyph test".into();
    let built = super::minecraft::build_with(&d, |_| Some(png.clone())).unwrap_or_else(|e| panic!("{e:?}"));
    let out = std::env::temp_dir().join(format!("lienzo_golden_mcglyph_out_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    for (rel, data) in &built.files {
        let p = out.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }
    let s = snapshot(&out);
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_dir_all(&dir);
    check("minecraft/glyphs.txt", &s);
}
