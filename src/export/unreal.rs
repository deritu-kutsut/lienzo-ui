//! Export to Unreal Engine 5 (the embedded UI Canvas plugin targets UE 5.8): the design JSON (`editor-gui/ugui/2`, the same file Unity imports) plus its
//! pictures and fonts go to `<project>/LienzoUI/`, and the UI Canvas plugin (C++ source, embedded in Lienzo UI) is
//! installed or updated in `<project>/Plugins/UICanvas`. The plugin turns each design into a UMG Widget Blueprint.
//!
//! The plugin's auto-import (on by default, Project Settings > Plugins > UI Canvas) imports every
//! `LienzoUI/Designs/*.json` that is new or newer than its `DA_<Class>` on editor startup and when the folder changes,
//! creating `WBP_<Class>` + `DA_<Class>` in `/Game/UICanvas`. Pictures are referenced as `LienzoUI/Sprites/<file>`
//! (relative to the folder of the `.uproject`), fonts are looked up as `LienzoUI/Fonts/<Family>.<ttf|otf|ttc>`.
//!
//! The `.uproject` is never edited: a project plugin is enabled by default (`"EnabledByDefault": true` in
//! `UICanvas.uplugin`) unless the `.uproject` itself lists it as disabled, which is reported.

use super::{Change, ImageNames, class_name, font_ext, font_file, json_escape_invisible, unity_image_ref, used_fonts};
use crate::model::Doc;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/unreal_plugin_table.rs"));
}

#[cfg(test)]
#[path = "unreal_tests.rs"]
mod tests;

/// Folder inside the Unreal project (next to the `.uproject`) that receives the designs.
pub const UNREAL_ROOT: &str = "LienzoUI";

/// Name of the embedded plugin (its folder and `.uplugin`).
pub const PLUGIN_NAME: &str = "UICanvas";

/// Where the plugin is installed, relative to the project.
const PLUGIN_DIR: &str = "Plugins/UICanvas";

/// The Unreal project folder (the one with a `.uproject` file) that contains `dir`, looking upward.
pub fn find_unreal_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| std::fs::read_dir(d).map(|rd| rd.flatten().any(|f| f.path().extension().map(|x| x.eq_ignore_ascii_case("uproject")).unwrap_or(false))).unwrap_or(false))
        .map(|d| d.to_path_buf())
}

/// Files of the embedded UI Canvas plugin: (path relative to the plugin folder with `/`, bytes).
pub fn plugin_files() -> &'static [(&'static str, &'static [u8])] {
    embedded::UNREAL_PLUGIN_FILES
}

/// `Version` (integer) and `VersionName` of a `.uplugin`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginVersion {
    pub version: i64,
    pub name: String,
}

impl PluginVersion {
    /// Reads `Version` / `VersionName` from the text of a `.uplugin` (JSON; a UTF-8 byte order mark is accepted).
    /// None when it is not JSON or has neither field.
    pub fn parse(text: &str) -> Option<PluginVersion> {
        let v: serde_json::Value = serde_json::from_str(crate::library::strip_bom(text)).ok()?;
        let version = v.get("Version").and_then(|x| x.as_i64());
        let name = v.get("VersionName").and_then(|x| x.as_str()).map(|s| s.trim().to_string());
        if version.is_none() && name.as_deref().is_none_or(str::is_empty) {
            return None;
        }
        Some(PluginVersion { version: version.unwrap_or(0), name: name.unwrap_or_default() })
    }

    /// Numeric parts of `VersionName` ("1.10.0-beta" -> [1, 10, 0]).
    fn name_parts(&self) -> Vec<u64> {
        self.name.split(['.', '-', '+', ' ']).map_while(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u64>().ok()).collect()
    }
}

impl PartialOrd for PluginVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PluginVersion {
    /// `Version` first (Unreal's own number), then `VersionName` part by part (missing parts count as 0).
    fn cmp(&self, other: &Self) -> Ordering {
        self.version.cmp(&other.version).then_with(|| {
            let (a, b) = (self.name_parts(), other.name_parts());
            for i in 0..a.len().max(b.len()) {
                let o = a.get(i).copied().unwrap_or(0).cmp(&b.get(i).copied().unwrap_or(0));
                if o != Ordering::Equal {
                    return o;
                }
            }
            Ordering::Equal
        })
    }
}

impl std::fmt::Display for PluginVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.name.is_empty() { write!(f, "Version {}", self.version) } else { write!(f, "{} (Version {})", self.name, self.version) }
    }
}

/// Version of the embedded plugin.
pub fn embedded_plugin_version() -> Option<PluginVersion> {
    let (_, bytes) = plugin_files().iter().find(|(p, _)| *p == "UICanvas.uplugin")?;
    PluginVersion::parse(&String::from_utf8_lossy(bytes))
}

/// A name that can be used as a file name as it is: no folders, no `..`, no characters Windows refuses, no control
/// characters, no reserved device name, no trailing dot / space. Font families become `LienzoUI/Fonts/<name>.<ext>`.
pub fn safe_file_stem(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or("").trim_end().to_lowercase();
    let reserved = matches!(base.as_str(), "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || ((base.starts_with("com") || base.starts_with("lpt")) && base.chars().count() == 4 && base.chars().nth(3).is_some_and(|c| c.is_ascii_digit() || "¹²³".contains(c)));
    !name.trim().is_empty()
        && name.len() <= 120
        && !name.contains("..")
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        && !reserved
}

/// The `.uproject` of the project folder (the first one, by name).
fn uproject_file(root: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("uproject"))).collect();
    v.sort();
    v.into_iter().next()
}

/// Every `UICanvas.uplugin` below `dir`, at most `depth` folders down. Folders that never hold plugins (Source,
/// Content, build output...) are not entered.
fn find_uplugin_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_file() {
            if name.eq_ignore_ascii_case("UICanvas.uplugin") {
                out.push(p);
            }
        } else if depth > 0 && p.is_dir() && !name.starts_with('.') {
            let skip = ["Source", "Content", "Resources", "Binaries", "Intermediate", "Saved", "Config", "Shaders", "DerivedDataCache"].iter().any(|s| name.eq_ignore_ascii_case(s));
            if !skip {
                find_uplugin_files(&p, depth - 1, out);
            }
        }
    }
}

/// Engine folders the project may use (to find UI Canvas installed as an engine / Fab plugin): the engine of the
/// `EngineAssociation` from the Epic launcher's list or the default install folder, and an engine tree that contains
/// the project (source builds).
fn engine_dirs(root: &Path, association: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    let assoc = association.trim();
    if !assoc.is_empty() && assoc.chars().all(|c| c.is_ascii_digit() || c == '.') {
        let app = format!("UE_{}", assoc);
        let launcher = Path::new("C:/ProgramData/Epic/UnrealEngineLauncher/LauncherInstalled.dat");
        if let Some(list) = std::fs::read_to_string(launcher).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(crate::library::strip_bom(&t)).ok()) {
            for it in list.get("InstallationList").and_then(|x| x.as_array()).into_iter().flatten() {
                if it.get("AppName").and_then(|x| x.as_str()) == Some(app.as_str()) {
                    if let Some(loc) = it.get("InstallLocation").and_then(|x| x.as_str()) {
                        v.push(PathBuf::from(loc));
                    }
                }
            }
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            v.push(Path::new(&pf).join("Epic Games").join(&app));
        }
    }
    if let Some(engine) = root.ancestors().skip(1).find(|d| d.join("Engine/Build/Build.version").is_file()) {
        v.push(engine.to_path_buf());
    }
    let mut seen = HashSet::new();
    v.retain(|p| p.join("Engine/Plugins").is_dir() && seen.insert(p.to_string_lossy().to_lowercase()));
    v
}

/// What the project already has of UI Canvas.
#[derive(Debug, Default)]
struct Installed {
    /// `<project>/Plugins/UICanvas/UICanvas.uplugin`: its version (None = present but unreadable).
    own: Option<Option<PluginVersion>>,
    /// Copies elsewhere (another project plugin folder, an additional plugin directory, the engine).
    others: Vec<(PathBuf, Option<PluginVersion>)>,
    /// The `.uproject` lists UICanvas with `"Enabled": false`.
    disabled: bool,
}

fn installed_plugin(root: &Path) -> Installed {
    let mut inst = Installed::default();
    let own_file = root.join(PLUGIN_DIR).join("UICanvas.uplugin");
    let read = |p: &Path| std::fs::read(p).ok().and_then(|b| PluginVersion::parse(&String::from_utf8_lossy(&b)));
    let mut found: Vec<PathBuf> = Vec::new();
    find_uplugin_files(&root.join("Plugins"), 3, &mut found);
    let mut association = String::new();
    if let Some(up) = uproject_file(root).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(crate::library::strip_bom(&t)).ok()) {
        association = up.get("EngineAssociation").and_then(|x| x.as_str()).unwrap_or("").to_string();
        for d in up.get("AdditionalPluginDirectories").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.as_str()) {
            let p = Path::new(d);
            find_uplugin_files(&if p.is_absolute() { p.to_path_buf() } else { root.join(p) }, 3, &mut found);
        }
        inst.disabled = up
            .get("Plugins")
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
            .any(|p| p.get("Name").and_then(|n| n.as_str()).is_some_and(|n| n.eq_ignore_ascii_case(PLUGIN_NAME)) && p.get("Enabled").and_then(|e| e.as_bool()) == Some(false));
    }
    for engine in engine_dirs(root, &association) {
        find_uplugin_files(&engine.join("Engine/Plugins"), 3, &mut found);
    }
    let same = |a: &Path, b: &Path| match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    };
    let mut seen: Vec<PathBuf> = Vec::new();
    for f in found {
        if seen.iter().any(|s| same(s, &f)) {
            continue;
        }
        seen.push(f.clone());
        if same(&f, &own_file) {
            inst.own = Some(read(&f));
        } else {
            let v = read(&f);
            inst.others.push((f, v));
        }
    }
    inst
}

/// Whether the export writes the plugin files (install or update): only when the project has no UI Canvas, or an
/// older one in `Plugins/UICanvas`. Every other case leaves the plugin alone (with a note when it matters).
fn plugin_needs_install(root: &Path) -> Result<bool, String> {
    let embedded = embedded_plugin_version().ok_or("this build of Lienzo UI has no UI Canvas plugin inside (unreal-plugin/UICanvas was missing when it was built)")?;
    let inst = installed_plugin(root);
    if inst.disabled {
        eprintln!("[Lienzo UI] the .uproject lists the {} plugin as disabled: enable it (Edit > Plugins) so Unreal imports the designs", PLUGIN_NAME);
    }
    if let Some((path, v)) = inst.others.first() {
        let shown = v.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "unknown version".into());
        let older = v.as_ref().is_some_and(|v| *v < embedded);
        eprintln!(
            "[Lienzo UI] the project already uses UI Canvas from {} ({}): Lienzo UI does not install a second copy in {}{}",
            path.parent().unwrap_or(path).display(),
            shown,
            PLUGIN_DIR,
            if older { format!(". Lienzo UI carries {}: update that copy to get its fixes", embedded) } else { String::new() }
        );
        return Ok(false);
    }
    match inst.own {
        None => Ok(true),
        Some(None) => {
            eprintln!("[Lienzo UI] {}/UICanvas.uplugin has no readable version: the plugin was left as it is", PLUGIN_DIR);
            Ok(false)
        }
        Some(Some(v)) => match v.cmp(&embedded) {
            Ordering::Less => Ok(true),
            Ordering::Equal => Ok(false),
            Ordering::Greater => {
                eprintln!("[Lienzo UI] the project has UI Canvas {}, newer than the {} inside Lienzo UI: it was left as it is", v, embedded);
                Ok(false)
            }
        },
    }
}

/// Write the design, pictures, fonts and the UI Canvas plugin into the Unreal project. Same contract as
/// [`super::write_unity_package_plan`]: returns every file with what the export does (or, with `dry_run`, would do)
/// with it, and with `dry_run` nothing is written or created. Pictures are read before anything is written: a missing
/// one fails the export and leaves the project untouched. Unchanged files are not touched. Nothing is ever deleted.
///
/// Order: plugin files (only when the project has no UI Canvas or an older one), pictures, fonts, and the design JSON
/// last (the plugin's auto-import reacts to it).
pub fn write_unreal_package_plan(doc: &Doc, project: &Path, dry_run: bool) -> Result<Vec<(String, Change)>, String> {
    // Same as Unity: a stretched child shrunk below its margins keeps a negative size in the editor model.
    if doc.elements.iter().any(|e| e.w < 0.0 || e.h < 0.0) {
        let mut d = doc.clone();
        for e in d.elements.iter_mut() {
            e.w = e.w.max(0.0);
            e.h = e.h.max(0.0);
        }
        return write_unreal_package_plan(&d, project, dry_run);
    }
    let root = find_unreal_root(project).ok_or("that folder does not look like an Unreal project (it has no .uproject file)")?;
    let install_plugin = plugin_needs_install(&root)?;
    let cls = class_name(&doc.title);
    let image_names = ImageNames::new(doc);
    let sprite_rel = |image: &str| format!("{}/Sprites/{}", UNREAL_ROOT, image_names.file(image));

    // Pictures first, before anything is written (same checks as the Unity export): allowed folders only, a picture
    // extension AND png / jpeg / gif / webp bytes. A missing / unreadable picture fails the whole export.
    let mut pictures: Vec<(String, Vec<u8>)> = Vec::new();
    let mut done = HashSet::new();
    let mut done_paths = HashSet::new();
    for e in &doc.elements {
        if e.image.is_empty() || !done.insert(e.image.clone()) {
            continue;
        }
        if unity_image_ref(&e.image).is_some() {
            eprintln!("[Lienzo UI] the image {:?} is a Unity asset reference: Unreal cannot use it (pick the picture file itself)", e.image);
            continue;
        }
        let src = crate::library::resolve_image(&e.image);
        if src == crate::library::blocked_path() {
            eprintln!("[Lienzo UI] the image {:?} is outside the allowed folders: it was not copied", e.image);
            continue;
        }
        let ext = src.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if !crate::library::IMAGE_EXTS.contains(&ext.as_str()) {
            eprintln!("[Lienzo UI] the file {:?} is not a picture (extension .{}): it was not copied", e.image, ext);
            continue;
        }
        let b = std::fs::read(&src).map_err(|err| format!("could not read the image {}: {}", src.display(), err))?;
        if !matches!(crate::community_validate::detect(&b), Some("png" | "jpeg" | "gif" | "webp")) {
            eprintln!("[Lienzo UI] the file {:?} is not a png / jpeg / gif / webp picture: it was not copied", e.image);
            continue;
        }
        let rel = sprite_rel(&e.image);
        if done_paths.insert(rel.to_lowercase()) {
            pictures.push((rel, b));
        }
    }

    // The design: the Unity JSON with every copied picture pointing at LienzoUI/Sprites/<file> (relative to the
    // project folder, where the plugin looks first). The JSON lists the elements in the design's order.
    let mut json: serde_json::Value = serde_json::from_str(&super::ugui::json(doc, true)).map_err(|e| format!("could not build the design JSON: {}", e))?;
    if let Some(elements) = json.get_mut("elements").and_then(|x| x.as_array_mut()) {
        for (e, j) in doc.elements.iter().zip(elements.iter_mut()) {
            if !e.image.is_empty() && unity_image_ref(&e.image).is_none() {
                j["image"]["source"] = serde_json::Value::String(sprite_rel(&e.image));
            }
        }
    }
    let design_json = json_escape_invisible(&serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?);

    let mut plan: Vec<(String, Change)> = Vec::new();
    let mut put = |rel: String, bytes: &[u8]| -> Result<(), String> {
        let p = root.join(&rel);
        // An export with no changes must not touch a single file (the auto-import compares modification times).
        let unchanged = std::fs::metadata(&p).map(|m| m.is_file() && m.len() == bytes.len() as u64).unwrap_or(false) && std::fs::read(&p).map(|old| old == bytes).unwrap_or(false);
        let change = if unchanged {
            Change::Unchanged
        } else if p.exists() {
            Change::Changed
        } else {
            Change::New
        };
        if !dry_run && !unchanged {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {}", d.display(), e))?;
            }
            std::fs::write(&p, bytes).map_err(|e| format!("{}: {}", p.display(), e))?;
        }
        plan.push((rel, change));
        Ok(())
    };

    if install_plugin {
        for (rel, bytes) in plugin_files() {
            put(format!("{}/{}", PLUGIN_DIR, rel), bytes)?;
        }
    }
    for (rel, b) in &pictures {
        put(rel.clone(), b)?;
    }
    for name in used_fonts(doc) {
        if !safe_file_stem(&name) {
            eprintln!("[Lienzo UI] the font name {:?} cannot be a file name: it was not copied", name);
            continue;
        }
        match font_file(&name) {
            Some(src) => {
                let ext = font_ext(&name).unwrap_or_else(|| "ttf".into());
                match std::fs::read(&src) {
                    Ok(b) => put(format!("{}/Fonts/{}.{}", UNREAL_ROOT, name, ext), &b)?,
                    Err(err) => eprintln!("[Lienzo UI] could not read the font file {} for {:?}: {}: it was not copied", src.display(), name, err),
                }
            }
            None => eprintln!(
                "[Lienzo UI] the font {:?} was not found among the system fonts or the font library: it was not copied and Unreal uses its default font (install it, or add it to the font library, and export again)",
                name
            ),
        }
    }
    // the design last: the plugin re-imports when this file changes
    put(format!("{}/Designs/{}.json", UNREAL_ROOT, cls), design_json.as_bytes())?;
    Ok(plan)
}
