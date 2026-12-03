use super::*;
use crate::model::{template, Element, Kind};

fn project(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lienzo_mv_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("Game.rpgproject"), "RPGMV 1.6.1").unwrap();
    d
}

#[test]
fn every_template_makes_valid_data() {
    for i in 0..crate::model::TEMPLATES.len() {
        let doc = template(i, 816.0, 624.0);
        let v: Value = serde_json::from_str(&design(&doc, &HashMap::new(), &Map::new())).unwrap();
        assert_eq!(v["generator"], MARK);
        assert!(v["elements"].is_array(), "template {}", i);
    }
}

#[test]
fn export_writes_the_plugin_and_keeps_the_user_events() {
    let root = project("write");
    std::fs::create_dir_all(root.join("js/plugins")).unwrap();
    let mut doc = crate::model::Doc::empty(816.0, 624.0);
    doc.title = "Menu".into();
    for _ in 0..2 {
        let mut e = Element::new(0, Kind::Button);
        e.name = "Go".into();
        e.on_click = "message(\"hi\")".into();
        doc.add(e);
    }
    let dry = write_mv_package_plan(&doc, &root, true).unwrap();
    assert_eq!(dry.len(), 3, "{:?}", dry);
    assert!(!root.join(PLUGIN_PATH).exists());
    write_mv_package_plan(&doc, &root.join("js/plugins"), false).unwrap();
    let ev = root.join("data/lienzoui/Menu.events.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&ev).unwrap()).unwrap();
    assert_eq!(v.as_object().unwrap().len(), 2, "{}", v);
    std::fs::write(&ev, "{\"mine\":1}").unwrap();
    let again = write_mv_package_plan(&doc, &root, false).unwrap();
    assert!(again.iter().all(|(_, c)| *c == Change::Unchanged), "{:?}", again);
    assert_eq!(std::fs::read_to_string(&ev).unwrap(), "{\"mine\":1}");
    // a plugin of the user is left alone
    std::fs::write(root.join(PLUGIN_PATH), "// mine").unwrap();
    write_mv_package_plan(&doc, &root, false).unwrap();
    assert_eq!(std::fs::read_to_string(root.join(PLUGIN_PATH)).unwrap(), "// mine");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_folder_without_the_project_file_is_refused() {
    let d = std::env::temp_dir().join(format!("lienzo_mv_none_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    assert!(!is_mv_root(&d));
    let _ = std::fs::remove_dir_all(d);
}
