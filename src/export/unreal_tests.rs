//! Tests of the Unreal Engine export (temporary projects with a fake `.uproject`).

use super::*;
use crate::model::{self, Element, Kind};

static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A temporary Unreal project: `<tmp>/lienzo-unreal-<tag>-<pid>-<n>/Game.uproject`. The engine association names no
/// installed engine, so only the project's own folders are searched for UI Canvas.
fn project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lienzo-unreal-{}-{}-{}", tag, std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Game.uproject"), r#"{ "FileVersion": 3, "EngineAssociation": "0.0", "Modules": [] }"#).unwrap();
    dir
}

fn png_bytes(seed: u8) -> Vec<u8> {
    let mut v = Vec::new();
    let mut img = image::RgbaImage::new(2, 2);
    for p in img.pixels_mut() {
        *p = image::Rgba([seed, 10, 20, 255]);
    }
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png).unwrap();
    v
}

fn doc_with_picture(path: &Path) -> Doc {
    let mut d = Doc::empty(1920.0, 1080.0);
    d.title = "Shop".into();
    let mut e = Element::new(0, Kind::Image);
    e.name = "Hero".into();
    e.image = path.to_string_lossy().to_string();
    d.add(e);
    let mut b = Element::new(0, Kind::Button);
    b.name = "Buy".into();
    b.text = "Buy".into();
    d.add(b);
    d
}

fn write_uplugin(dir: &Path, version: i64, name: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("UICanvas.uplugin"), format!("{{ \"FileVersion\": 3, \"Version\": {}, \"VersionName\": \"{}\", \"FriendlyName\": \"UI Canvas\" }}", version, name)).unwrap();
}

fn mtimes(dir: &Path) -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut v = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                v.push((p.clone(), std::fs::metadata(&p).unwrap().modified().unwrap()));
            }
        }
    }
    v.sort();
    v
}

#[test]
fn embedded_plugin_is_complete_and_has_a_version() {
    let files = plugin_files();
    assert!(files.iter().any(|(p, _)| *p == "UICanvas.uplugin"), "the UI Canvas plugin is embedded");
    for must in ["Source/UICanvas/UICanvas.Build.cs", "Source/UICanvasEditor/UICanvasEditor.Build.cs", "Source/UICanvasEditor/Private/UICanvasAutoImporter.cpp"] {
        assert!(files.iter().any(|(p, _)| *p == must), "{must} is embedded");
    }
    assert!(files.iter().all(|(p, _)| !p.contains('\\') && !p.split('/').any(|s| matches!(s, "Binaries" | "Intermediate" | "Saved" | ".." | "") || s.starts_with('.'))), "only source files");
    let v = embedded_plugin_version().expect("embedded version");
    assert!(v.version >= 2, "the auto-import came with Version 2: {v}");
    // a project plugin is enabled without touching the .uproject only when it says so
    let (_, up) = files.iter().find(|(p, _)| *p == "UICanvas.uplugin").unwrap();
    let up: serde_json::Value = serde_json::from_slice(up).unwrap();
    assert_eq!(up["EnabledByDefault"], true);
}

#[test]
fn version_comparison() {
    let v = |version: i64, name: &str| PluginVersion { version, name: name.into() };
    assert!(v(1, "1.0.0") < v(2, "1.1.0"));
    assert!(v(2, "1.1.0") > v(1, "9.9.9"), "Version wins over VersionName");
    assert!(v(2, "1.10.0") > v(2, "1.9.0"), "numeric, not text");
    assert_eq!(v(2, "1.1").cmp(&v(2, "1.1.0")), Ordering::Equal);
    assert!(v(2, "1.1.1-beta") > v(2, "1.1.0"));
    assert_eq!(PluginVersion::parse("\u{feff}{ \"Version\": 3, \"VersionName\": \"1.2.0\" }"), Some(v(3, "1.2.0")));
    assert_eq!(PluginVersion::parse("{ \"VersionName\": \"2.0\" }"), Some(v(0, "2.0")));
    assert_eq!(PluginVersion::parse("{ \"FriendlyName\": \"x\" }"), None);
    assert_eq!(PluginVersion::parse("not json"), None);
}

#[test]
fn dry_run_then_export_then_nothing_changes() {
    let dir = project("plan");
    let d = model::template(0, 1920.0, 1080.0);
    let before = std::fs::read_dir(&dir).unwrap().count();
    let plan = write_unreal_package_plan(&d, &dir, true).unwrap();
    assert!(plan.iter().all(|(_, c)| *c == Change::New), "{plan:?}");
    assert!(plan.iter().any(|(f, _)| f == "Plugins/UICanvas/UICanvas.uplugin"));
    assert_eq!(plan.iter().filter(|(f, _)| f.starts_with("Plugins/UICanvas/")).count(), plugin_files().len());
    assert_eq!(plan.last().unwrap().0, "LienzoUI/Designs/MainMenu.json", "the design is written last");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), before, "a dry run creates nothing");

    // a real export writes exactly what the plan said
    let written = write_unreal_package_plan(&d, &dir, false).unwrap();
    assert_eq!(written, plan);
    for (f, _) in &plan {
        assert!(dir.join(f).is_file(), "{f}");
    }
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("LienzoUI/Designs/MainMenu.json")).unwrap()).unwrap();
    assert_eq!(json["format"], "editor-gui/ugui/2");
    assert_eq!(json["canvas"]["className"], "MainMenu");
    let up = std::fs::read(dir.join("Plugins/UICanvas/UICanvas.uplugin")).unwrap();
    assert_eq!(up.as_slice(), plugin_files().iter().find(|(p, _)| *p == "UICanvas.uplugin").unwrap().1, "plugin files are copied byte for byte");

    // same version installed: the plugin is not touched again; everything else is the same; no file changes
    let stamps = mtimes(&dir);
    std::thread::sleep(std::time::Duration::from_millis(20));
    let again = write_unreal_package_plan(&d, &dir, false).unwrap();
    assert!(!again.iter().any(|(f, _)| f.starts_with("Plugins/")), "{again:?}");
    assert!(again.iter().all(|(_, c)| *c == Change::Unchanged), "{again:?}");
    assert_eq!(mtimes(&dir), stamps, "an export without changes touches no file");

    // a changed design is an update in a dry run, and nothing is written
    let mut d2 = d.clone();
    d2.elements[0].name = "Other name".into();
    let changed = write_unreal_package_plan(&d2, &dir, true).unwrap();
    assert_eq!(changed.last().unwrap(), &("LienzoUI/Designs/MainMenu.json".to_string(), Change::Changed));
    assert_eq!(mtimes(&dir), stamps);
    // a subfolder of the project is accepted too
    std::fs::create_dir_all(dir.join("Content/UI")).unwrap();
    assert!(write_unreal_package_plan(&d, &dir.join("Content/UI"), true).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pictures_go_to_lienzo_sprites_and_the_json_points_there() {
    let dir = project("pics");
    let src = project("pics-src");
    std::fs::write(src.join("hero.png"), png_bytes(7)).unwrap();
    std::fs::write(src.join("fake.png"), b"MZ this is not a picture").unwrap();
    let mut d = doc_with_picture(&src.join("hero.png"));
    let mut fake = Element::new(0, Kind::Image);
    fake.image = src.join("fake.png").to_string_lossy().to_string();
    d.add(fake);
    let mut unity = Element::new(0, Kind::Image);
    unity.image = "unity:Assets/Art/ui.png#frame".into();
    d.add(unity);
    crate::library::set_trusted_source(true);
    let plan = write_unreal_package_plan(&d, &dir, false).unwrap();
    assert!(plan.iter().any(|(f, c)| f == "LienzoUI/Sprites/hero.png" && *c == Change::New), "{plan:?}");
    assert_eq!(std::fs::read(dir.join("LienzoUI/Sprites/hero.png")).unwrap(), png_bytes(7));
    assert!(!dir.join("LienzoUI/Sprites/fake.png").exists(), "only real pictures are copied");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("LienzoUI/Designs/Shop.json")).unwrap()).unwrap();
    let sources: Vec<&str> = json["elements"].as_array().unwrap().iter().map(|e| e["image"]["source"].as_str().unwrap()).collect();
    assert_eq!(sources[0], "LienzoUI/Sprites/hero.png", "where the plugin resolves it (relative to the project)");
    assert_eq!(sources[1], "", "a button without picture");
    assert_eq!(sources[3], "Assets/Art/ui.png", "a Unity reference stays as it is (Unreal warns about it)");
    assert!(!sources.iter().any(|s| s.contains("EditorGUI")), "{sources:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&src);
}

#[test]
fn a_missing_picture_leaves_the_project_untouched() {
    let dir = project("missing");
    let src = project("missing-src");
    std::fs::write(src.join("ok.png"), png_bytes(1)).unwrap();
    let mut d = doc_with_picture(&src.join("ok.png"));
    let mut gone = Element::new(0, Kind::Image);
    gone.image = src.join("gone.png").to_string_lossy().to_string();
    d.add(gone);
    crate::library::set_trusted_source(true);
    let before = std::fs::read_dir(&dir).unwrap().count();
    for dry in [true, false] {
        let err = write_unreal_package_plan(&d, &dir, dry).unwrap_err();
        assert!(err.contains("gone.png"), "{err}");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), before, "no LienzoUI, no Plugins: nothing half-written");
    assert!(!dir.join("Plugins").exists() && !dir.join("LienzoUI").exists());
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&src);
}

#[test]
fn an_older_plugin_is_updated_and_a_newer_one_never_downgraded() {
    let d = model::template(0, 1920.0, 1080.0);
    let embedded = embedded_plugin_version().unwrap();

    // older: updated, the user's own files stay
    let dir = project("older");
    let plugin = dir.join("Plugins/UICanvas");
    write_uplugin(&plugin, embedded.version - 1, "0.9.0");
    std::fs::create_dir_all(plugin.join("Source/Notes")).unwrap();
    std::fs::write(plugin.join("Source/Notes/mine.txt"), b"user file").unwrap();
    let readme = plugin_files().iter().find(|(p, _)| *p == "README.md").unwrap().1;
    std::fs::write(plugin.join("README.md"), readme).unwrap();
    let plan = write_unreal_package_plan(&d, &dir, true).unwrap();
    assert!(plan.contains(&("Plugins/UICanvas/UICanvas.uplugin".into(), Change::Changed)), "{plan:?}");
    assert!(plan.contains(&("Plugins/UICanvas/README.md".into(), Change::Unchanged)), "{plan:?}");
    assert!(plan.contains(&("Plugins/UICanvas/Source/UICanvas/UICanvas.Build.cs".into(), Change::New)), "{plan:?}");
    let readme_stamp = std::fs::metadata(plugin.join("README.md")).unwrap().modified().unwrap();
    write_unreal_package_plan(&d, &dir, false).unwrap();
    assert_eq!(PluginVersion::parse(&std::fs::read_to_string(plugin.join("UICanvas.uplugin")).unwrap()), Some(embedded.clone()));
    assert_eq!(std::fs::read(plugin.join("Source/Notes/mine.txt")).unwrap(), b"user file", "never delete the user's files");
    assert_eq!(std::fs::metadata(plugin.join("README.md")).unwrap().modified().unwrap(), readme_stamp, "unchanged files are not touched");
    let _ = std::fs::remove_dir_all(&dir);

    // newer (or same Version with a higher VersionName): left alone, never downgraded
    for (version, name) in [(embedded.version + 1, "0.1.0"), (embedded.version, "99.0.0")] {
        let dir = project("newer");
        let plugin = dir.join("Plugins/UICanvas");
        write_uplugin(&plugin, version, name);
        let original = std::fs::read(plugin.join("UICanvas.uplugin")).unwrap();
        let plan = write_unreal_package_plan(&d, &dir, false).unwrap();
        assert!(!plan.iter().any(|(f, _)| f.starts_with("Plugins/")), "{plan:?}");
        assert_eq!(std::fs::read(plugin.join("UICanvas.uplugin")).unwrap(), original);
        assert_eq!(std::fs::read_dir(&plugin).unwrap().count(), 1, "nothing added to a newer plugin");
        assert!(dir.join("LienzoUI/Designs/MainMenu.json").is_file(), "the design is still exported");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // a .uplugin without a readable version: left alone
    let dir = project("unreadable");
    std::fs::create_dir_all(dir.join("Plugins/UICanvas")).unwrap();
    std::fs::write(dir.join("Plugins/UICanvas/UICanvas.uplugin"), b"{ broken").unwrap();
    let plan = write_unreal_package_plan(&d, &dir, true).unwrap();
    assert!(!plan.iter().any(|(f, _)| f.starts_with("Plugins/")), "{plan:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ui_canvas_elsewhere_is_not_installed_twice() {
    let d = model::template(0, 1920.0, 1080.0);
    // another folder of the project's Plugins (e.g. a Fab / marketplace copy grouped in a subfolder), even older
    let dir = project("elsewhere");
    write_uplugin(&dir.join("Plugins/Marketplace/UICanvas"), 1, "1.0.0");
    let plan = write_unreal_package_plan(&d, &dir, false).unwrap();
    assert!(!plan.iter().any(|(f, _)| f.starts_with("Plugins/")), "{plan:?}");
    assert!(!dir.join("Plugins/UICanvas").exists());
    let _ = std::fs::remove_dir_all(&dir);

    // an additional plugin directory of the .uproject (like ToolsHost's "../Plugins")
    let dir = project("additional");
    std::fs::write(dir.join("Game.uproject"), r#"{ "FileVersion": 3, "EngineAssociation": "0.0", "AdditionalPluginDirectories": ["Shared/Plugins"] }"#).unwrap();
    write_uplugin(&dir.join("Shared/Plugins/UICanvas"), 99, "9.0.0");
    let plan = write_unreal_package_plan(&d, &dir, true).unwrap();
    assert!(!plan.iter().any(|(f, _)| f.starts_with("Plugins/")), "{plan:?}");
    let _ = std::fs::remove_dir_all(&dir);

    // a plugin folder that only happens to contain "UICanvas" in a Source folder is not a copy
    let dir = project("notacopy");
    std::fs::create_dir_all(dir.join("Plugins/Other/Source/UICanvas")).unwrap();
    std::fs::write(dir.join("Plugins/Other/Source/UICanvas/UICanvas.uplugin"), b"{}").unwrap();
    let plan = write_unreal_package_plan(&d, &dir, true).unwrap();
    assert!(plan.iter().any(|(f, _)| f == "Plugins/UICanvas/UICanvas.uplugin"), "{plan:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_disabled_plugin_in_the_uproject_is_still_installed_and_the_uproject_untouched() {
    let dir = project("disabled");
    let text = r#"{ "FileVersion": 3, "EngineAssociation": "0.0", "Plugins": [ { "Name": "UICanvas", "Enabled": false } ] }"#;
    std::fs::write(dir.join("Game.uproject"), text).unwrap();
    assert!(installed_plugin(&dir).disabled);
    let plan = write_unreal_package_plan(&model::template(0, 1920.0, 1080.0), &dir, false).unwrap();
    assert!(plan.iter().any(|(f, _)| f == "Plugins/UICanvas/UICanvas.uplugin"));
    assert_eq!(std::fs::read_to_string(dir.join("Game.uproject")).unwrap(), text, "the .uproject is never edited");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hostile_names_stay_inside_the_project() {
    let dir = project("hostile");
    let mut d = model::template(0, 1920.0, 1080.0);
    d.title = "..\\..\\Evil/../Name\u{202e}\0".into();
    d.elements[0].font = "../../../Windows/evil".into();
    let plan = write_unreal_package_plan(&d, &dir, false).unwrap();
    for (f, _) in &plan {
        assert!(f.starts_with("LienzoUI/") || f.starts_with("Plugins/UICanvas/"), "{f}");
        assert!(!f.split('/').any(|s| s == ".." || s.is_empty()) && !f.contains('\\') && !f.chars().any(|c| c.is_control()), "{f}");
    }
    let design = &plan.last().unwrap().0;
    assert!(design.starts_with("LienzoUI/Designs/") && design.ends_with(".json"), "{design}");
    assert!(!plan.iter().any(|(f, _)| f.contains("/Fonts/")), "{plan:?}");
    for bad in ["", "  ", "..", "a/b", "a\\b", "c:x", "CON", "con.ttf", "lpt1", "COM9", "x.", "x ", "a\u{7}b", "a|b", "a?b"] {
        assert!(!safe_file_stem(bad), "{bad:?}");
    }
    for good in ["Arial", "Press Start 2P", "Noto Sans JP", "Fira Code.Retina", "console", "Comic Sans MS"] {
        assert!(safe_file_stem(good), "{good:?}");
    }
    assert!(write_unreal_package_plan(&d, &std::env::temp_dir().join("lienzo-no-such-unreal-project").join("x"), true).is_err() || find_unreal_root(&std::env::temp_dir()).is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn not_an_unreal_project() {
    let dir = std::env::temp_dir().join(format!("lienzo-unreal-none-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    if find_unreal_root(&dir).is_none() {
        let err = write_unreal_package_plan(&model::template(0, 1920.0, 1080.0), &dir, true).unwrap_err();
        assert!(err.contains(".uproject"), "{err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `LIENZO_UNREAL_E2E=<Unreal project folder> cargo test unreal_e2e_export -- --ignored` exports the "Main menu"
/// and "Pixel RPG HUD" templates (pictures from the built-in pack) into that project, as Lienzo UI's export does.
/// Used by tools/unreal-check/run.ps1.
#[test]
#[ignore]
fn unreal_e2e_export() {
    let dir = PathBuf::from(std::env::var("LIENZO_UNREAL_E2E").expect("LIENZO_UNREAL_E2E"));
    let pixel = model::BUILTIN_TEMPLATES.iter().position(|t| *t == "Pixel RPG HUD").expect("Pixel RPG HUD template");
    // The pack pictures are extracted next to a design file (as when a design is saved with its pictures), so the
    // check does not depend on the user's picture library.
    let pictures = dir.with_file_name(format!("{}-pictures", dir.file_name().unwrap().to_string_lossy()));
    std::fs::create_dir_all(&pictures).unwrap();
    for i in [0, pixel] {
        let d = model::template(i, 1920.0, 1080.0);
        for e in d.elements.iter().filter(|e| e.image.starts_with("pack_")) {
            assert!(crate::pack::ensure_named(&pictures, &e.image), "{}", e.image);
        }
        crate::library::set_design_folder(&pictures.join("design.editorgui.json"));
        let plan = write_unreal_package_plan(&d, &dir, false).unwrap();
        assert!(plan.iter().all(|(f, _)| f.starts_with("LienzoUI/") || f.starts_with("Plugins/UICanvas/")), "{plan:?}");
        let copied = plan.iter().filter(|(f, _)| f.starts_with("LienzoUI/Sprites/")).count();
        let wanted = d.elements.iter().filter(|e| !e.image.is_empty()).map(|e| e.image.clone()).collect::<HashSet<_>>().len();
        assert_eq!(copied, wanted, "every picture of {:?} is copied", d.title);
        for (f, c) in &plan {
            println!("{} {}", c.label(), f);
        }
    }
}
