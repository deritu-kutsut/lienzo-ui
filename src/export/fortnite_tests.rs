use super::*;
use crate::model::{template, Element, Kind};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lienzo_uefn_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every line is indented by a multiple of four spaces and no deeper than one level past the line before it.
fn indentation_ok(src: &str) -> Result<(), String> {
    let mut prev = 0usize;
    for (i, l) in src.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        let ind = l.len() - l.trim_start_matches(' ').len();
        if l.starts_with('\t') || ind % 4 != 0 {
            return Err(format!("line {}: {:?}", i + 1, l));
        }
        if ind > prev + 4 {
            return Err(format!("line {} is indented too deep: {:?}", i + 1, l));
        }
        prev = ind;
    }
    Ok(())
}

#[test]
fn every_template_makes_indented_verse() {
    for i in 0..crate::model::TEMPLATES.len() {
        let doc = template(i, 1920.0, 1080.0);
        let v = verse(&doc);
        indentation_ok(&v).unwrap_or_else(|e| panic!("template {}: {}\n{}", i, e, v));
        assert!(v.contains(&format!("{}_view_base := class:", snake(&doc.title))));
        assert!(v.contains("Build():widget ="));
        let (_, user, _) = sources(&doc);
        indentation_ok(&user).unwrap_or_else(|e| panic!("template {} device: {}\n{}", i, e, user));
        assert!(user.contains("creative_device"));
    }
}

#[test]
fn strings_are_escaped() {
    assert_eq!(verse_str("a{b}\"c\"\\<d>\n"), r#""a\{b\}\"c\"\\\<d\>\n""#);
    assert_eq!(verse_str("x\u{0}\u{202E}y"), "\"xy\"");
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    doc.title = "Menu {evil}\n# x".into();
    let mut e = Element::new(0, Kind::Button);
    e.name = "Play\nnow".into();
    e.text = "Go {now}".into();
    e.on_click = "set_text(\"x\")\nhide(\"y\")".into();
    doc.add(e);
    let v = verse(&doc);
    assert!(v.contains(r#"LienzoText("Go \{now\}")"#));
    assert!(!v.lines().any(|l| l.trim_start().starts_with("now")));
    let (_, user, _) = sources(&doc);
    assert!(user.contains("#   set_text(\"x\")"));
    assert!(user.contains("OnClick().Subscribe("));
}

#[test]
fn slots_follow_the_rect_transform() {
    let mut doc = crate::model::Doc::empty(1920.0, 1080.0);
    let mut e = Element::new(0, Kind::Panel);
    e.name = "Box".into();
    e.x = 100.0;
    e.y = 50.0;
    e.w = 200.0;
    e.h = 100.0;
    e.anchor_min = [0.0, 1.0];
    e.anchor_max = [0.0, 1.0];
    e.pivot = [0.0, 1.0];
    doc.add(e);
    let v = verse(&doc);
    assert!(v.contains("Anchors := anchors{Minimum := vector2{X := 0.0, Y := 0.0}, Maximum := vector2{X := 0.0, Y := 0.0}}"), "{}", v);
    assert!(v.contains("Offsets := margin{Left := 100.0, Top := 50.0, Right := 200.0, Bottom := 100.0}"), "{}", v);
}

#[test]
fn snake_names() {
    assert_eq!(snake("Main menu"), "main_menu");
    assert_eq!(snake("HUD de juego"), "hud_de_juego");
    assert_eq!(snake(""), "design");
}

#[test]
fn export_writes_into_the_plugin_content() {
    let root = tmp("export");
    std::fs::write(root.join("Island.uefnproject"), "{}").unwrap();
    std::fs::create_dir_all(root.join("Plugins/Island/Content")).unwrap();
    let doc = template(0, 1920.0, 1080.0);
    let cls = class_name(&doc.title);
    let base = snake(&doc.title);
    let plan = write_fortnite_package_plan(&doc, &root, false).unwrap();
    let view = format!("Plugins/Island/Content/LienzoUI/{}/{}_view_base.verse", cls, base);
    let user = format!("Plugins/Island/Content/LienzoUI/{}/{}_device.verse", cls, base);
    assert!(plan.iter().any(|(r, _)| *r == view), "{:?}", plan);
    assert!(plan.iter().any(|(r, _)| *r == user));
    std::fs::write(root.join(&user), "# mine").unwrap();
    let again = write_fortnite_package_plan(&doc, &root, false).unwrap();
    assert!(again.iter().all(|(_, c)| *c == Change::Unchanged), "{:?}", again);
    assert_eq!(std::fs::read_to_string(root.join(&user)).unwrap(), "# mine");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn names_the_view_uses_are_not_taken_by_elements() {
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    for name in ["Player", "Owner", "Message", "Built", "Connect"] {
        let mut e = Element::new(0, Kind::Button);
        e.name = name.into();
        doc.add(e);
    }
    let dir = std::env::temp_dir().join(format!("lienzo_fn_names_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Island.uefnproject"), "{}").unwrap();
    let plan = write_fortnite_package_plan(&doc, &dir, false).unwrap();
    let view = std::fs::read_to_string(dir.join(&plan.iter().find(|p| p.0.ends_with("_view_base.verse")).unwrap().0)).unwrap();
    for name in ["Player", "Owner", "Message", "Built", "Connect"] {
        assert!(!view.contains(&format!("    {} : button_quiet", name)), "{}", view);
        assert!(view.contains(&format!("    Ui{} : button_quiet", name)), "{}", view);
    }
    assert!(view.contains("Show(ForPlayer:player)"));
    let _ = std::fs::remove_dir_all(&dir);
}
