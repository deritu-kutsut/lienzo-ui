use super::*;
use crate::model::{template, Element, Kind};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lienzo_roblox_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn count(h: &str, n: &str) -> usize {
    h.matches(n).count()
}

#[test]
fn every_template_makes_a_well_formed_model() {
    for i in 0..crate::model::TEMPLATES.len() {
        let doc = template(i, 1920.0, 1080.0);
        let m = rbxmx(&doc);
        assert!(m.starts_with("<roblox "), "template {}", i);
        assert!(m.trim_end().ends_with("</roblox>"));
        assert_eq!(count(&m, "<Item "), count(&m, "</Item>"), "template {}", i);
        assert_eq!(count(&m, "<Properties>"), count(&m, "</Properties>"));
        assert!(m.contains("class=\"ScreenGui\""));
        assert!(m.contains(&format!("{}ViewBase", class_name(&doc.title))));
        // one Item per referent
        let refs: Vec<&str> = m.match_indices("referent=\"").map(|(k, _)| &m[k + 10..k + 22]).collect();
        let set: HashSet<&&str> = refs.iter().collect();
        assert_eq!(refs.len(), set.len());
        // nothing XML 1.0 cannot hold
        assert!(!m.chars().any(|c| (c as u32) < 0x20 && !matches!(c, '\n' | '\t')), "template {}", i);
    }
}

#[test]
fn hostile_text_is_escaped() {
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    doc.title = "Menu ]]> <x>".into();
    let mut e = Element::new(0, Kind::Text);
    e.name = "a\"b<c>&\u{0}\u{202E}".into();
    e.text = "1 < 2 && \"q\" ]]> \u{1}end\r\nnext".into();
    e.on_click = "set_text(\"x\")\n]]>".into();
    doc.add(e);
    let m = rbxmx(&doc);
    assert!(m.contains("a&quot;b&lt;c&gt;&amp;"), "{}", m);
    assert!(m.contains("1 &lt; 2 &amp;&amp; &quot;q&quot; ]]&gt; end&#13;\nnext"));
    // the CDATA of the scripts is never closed early
    for chunk in m.split("<![CDATA[").skip(1) {
        let body = chunk.split("]]>").next().unwrap();
        assert!(!body.contains("<Item"));
    }
}

#[test]
fn positions_follow_the_rect_transform() {
    let mut doc = crate::model::Doc::empty(1000.0, 500.0);
    let mut e = Element::new(0, Kind::Panel);
    e.name = "Box".into();
    e.x = 100.0;
    e.y = 50.0;
    e.w = 200.0;
    e.h = 100.0;
    // anchored top-left, pivot top-left
    e.anchor_min = [0.0, 1.0];
    e.anchor_max = [0.0, 1.0];
    e.pivot = [0.0, 1.0];
    doc.add(e);
    let m = rbxmx(&doc);
    assert!(m.contains("<UDim2 name=\"Size\"><XS>0</XS><XO>200</XO><YS>0</YS><YO>100</YO></UDim2>"), "{}", m);
    assert!(m.contains("<Vector2 name=\"AnchorPoint\"><X>0</X><Y>0</Y></Vector2>"));
    assert!(m.contains("<UDim2 name=\"Position\"><XS>0</XS><XO>100</XO><YS>0</YS><YO>50</YO></UDim2>"), "{}", m);

    // stretched across the parent with 10 px margins
    let mut doc = crate::model::Doc::empty(1000.0, 500.0);
    let mut e = Element::new(0, Kind::Panel);
    e.name = "Bar".into();
    e.x = 10.0;
    e.y = 10.0;
    e.w = 980.0;
    e.h = 40.0;
    e.anchor_min = [0.0, 1.0];
    e.anchor_max = [1.0, 1.0];
    e.pivot = [0.5, 1.0];
    doc.add(e);
    let m = rbxmx(&doc);
    assert!(m.contains("<UDim2 name=\"Size\"><XS>1</XS><XO>-20</XO><YS>0</YS><YO>40</YO></UDim2>"), "{}", m);
    assert!(m.contains("<UDim2 name=\"Position\"><XS>0.5</XS><XO>0</XO><YS>0</YS><YO>10</YO></UDim2>"), "{}", m);
}

#[test]
fn controls_get_their_parts_and_runtime() {
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    for k in [Kind::Toggle, Kind::Slider, Kind::Dropdown, Kind::Button, Kind::InputField, Kind::ScrollView] {
        let mut e = Element::new(0, k);
        e.name = format!("{:?}", k);
        if k == Kind::Dropdown {
            e.options = vec!["Low".into(), "High".into()];
            e.value = 1.0;
        }
        doc.add(e);
    }
    let m = rbxmx(&doc);
    for part in ["__box", "__tick", "__track", "__fill", "__knob", "__arrow", "class=\"TextBox\"", "class=\"ScrollingFrame\""] {
        assert!(m.contains(part), "{}", part);
    }
    assert!(m.contains("options = {\"Low\", \"High\"}, selected = 2"));
    assert!(m.contains("TOGGLES = {\n\t{\"Canvas\", \"Toggle\"},"));
}

#[test]
fn layouts_use_a_holder() {
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    let mut p = Element::new(0, Kind::Panel);
    p.name = "Row".into();
    p.text = "Title".into();
    p.layout.mode = LayoutMode::Horizontal;
    p.layout.expand_w = true;
    let pid = doc.add(p);
    for i in 0..3 {
        let mut c = Element::new(0, Kind::Button);
        c.name = format!("B{}", i);
        c.parent = Some(pid);
        doc.add(c);
    }
    doc.normalize();
    let m = rbxmx(&doc);
    assert!(m.contains("class=\"UIListLayout\""));
    assert!(m.contains("<token name=\"HorizontalFlex\">1</token>"));
    assert!(m.contains("{\"Canvas\", \"Row\", \"__layout\", \"B0\"}"));
}

#[test]
fn image_ids_round_trip() {
    let text = "return {\n\t[\"a.png\"] = \"rbxassetid://123\",\n\t[\"b.png\"] = \"rbxassetid://0\",\n\t[\"c.png\"] = 456,\n}\n";
    let ids = parse_image_ids(text);
    assert_eq!(ids.get("a.png").map(|s| s.as_str()), Some("rbxassetid://123"));
    assert_eq!(ids.get("b.png"), None);
    assert_eq!(ids.get("c.png").map(|s| s.as_str()), Some("rbxassetid://456"));
}

#[test]
fn fonts_map_to_roblox_families() {
    assert_eq!(font_family(""), "BuilderSans");
    assert_eq!(font_family("Roboto Mono"), "RobotoMono");
    assert_eq!(font_family("Roboto"), "Roboto");
    assert_eq!(font_family("Arial Bold"), "Arimo");
    assert_eq!(font_family("Some Custom Font"), "BuilderSans");
}

#[test]
fn export_writes_once_and_keeps_user_files() {
    let root = tmp("export");
    std::fs::write(root.join("default.project.json"), "{}").unwrap();
    let doc = template(0, 1920.0, 1080.0);
    let cls = class_name(&doc.title);
    let dry = write_roblox_package_plan(&doc, &root, true).unwrap();
    assert!(dry.iter().all(|(_, c)| *c == Change::New));
    assert!(!root.join(ROBLOX_ROOT).exists(), "a dry run writes nothing");
    let plan = write_roblox_package_plan(&doc, &root, false).unwrap();
    let model_rel = format!("{}/{}/{}.rbxmx", ROBLOX_ROOT, cls, cls);
    let user_rel = format!("{}/{}/{}View.client.luau", ROBLOX_ROOT, cls, cls);
    assert!(plan.iter().any(|(r, _)| *r == model_rel));
    assert!(plan.iter().any(|(r, _)| *r == user_rel));
    // the user edits their script: it is never overwritten, and an unchanged export touches nothing
    std::fs::write(root.join(&user_rel), "-- mine").unwrap();
    let again = write_roblox_package_plan(&doc, &root, false).unwrap();
    assert!(again.iter().all(|(_, c)| *c == Change::Unchanged), "{:?}", again);
    assert_eq!(std::fs::read_to_string(root.join(&user_rel)).unwrap(), "-- mine");
    // a model the user replaced by their own is left as it is
    std::fs::write(root.join(&model_rel), "<roblox/>").unwrap();
    let third = write_roblox_package_plan(&doc, &root, false).unwrap();
    assert!(!third.iter().any(|(r, _)| *r == model_rel));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_property_is_written_once() {
    let mut doc = crate::model::Doc::empty(800.0, 600.0);
    doc.add(Element::new(0, Kind::InputField));
    let m = rbxmx(&doc);
    let tb = m.split("class=\"TextBox\"").nth(1).unwrap().split("</Properties>").next().unwrap();
    assert_eq!(tb.matches("name=\"TextColor3\"").count(), 1, "{}", tb);
    assert_eq!(tb.matches("name=\"TextYAlignment\"").count(), 1);
}

#[test]
fn the_portrait_layout_becomes_a_switch_table() {
    let plain = rbxmx(&template(0, 1920.0, 1080.0));
    assert!(plain.contains("local PORTRAIT = nil"));
    for i in 0..crate::model::TEMPLATES.len() {
        let doc = crate::model::template_with_portrait(i, 1920.0, 1080.0);
        if doc.portrait.as_ref().is_none_or(|p| p.overrides.is_empty()) {
            continue;
        }
        let m = rbxmx(&doc);
        assert!(m.contains("local PORTRAIT = {"), "template {}", i);
        assert!(m.contains("portrait = { props = {"), "template {}", i);
    }
}

#[test]
fn texts_can_shrink_to_fit_their_box() {
    let mut doc = template(3, 1920.0, 1080.0);
    assert!(!rbxmx(&doc).contains("class=\"UITextSizeConstraint\""));
    doc.canvas.fit_text = true;
    let m = rbxmx(&doc);
    assert!(count(&m, "class=\"UITextSizeConstraint\"") > 3);
    assert!(m.contains("<bool name=\"TextScaled\">true</bool>"));
    let back = crate::model::Doc::from_json_str(&serde_json::to_string(&doc).unwrap()).unwrap();
    assert!(back.canvas.fit_text);
}
