//! Which game engine a project folder belongs to, and one entry point that exports a design to any of them.

use super::Change;
use crate::model::Doc;
use std::path::{Path, PathBuf};

/// A game engine Lienzo UI can export to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Unity,
    Unreal,
    Godot,
}

impl Engine {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [Engine; 3] = [Engine::Unity, Engine::Unreal, Engine::Godot];

    /// Name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Engine::Unity => "Unity",
            Engine::Unreal => "Unreal Engine",
            Engine::Godot => "Godot",
        }
    }

    /// Value used by the command line (`--engine`) and the MCP server.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn key(self) -> &'static str {
        match self {
            Engine::Unity => "unity",
            Engine::Unreal => "unreal",
            Engine::Godot => "godot",
        }
    }

    pub fn from_key(s: &str) -> Option<Engine> {
        match s.trim().to_ascii_lowercase().as_str() {
            "unity" => Some(Engine::Unity),
            "unreal" | "unreal-engine" | "unreal_engine" | "ue" | "ue5" => Some(Engine::Unreal),
            "godot" | "godot4" => Some(Engine::Godot),
            _ => None,
        }
    }

    /// The folder (relative to the project) that receives the exported files.
    pub fn export_folder(self) -> &'static str {
        match self {
            Engine::Unity => super::UNITY_ROOT,
            Engine::Unreal => super::unreal::UNREAL_ROOT,
            Engine::Godot => super::godot::GODOT_ROOT,
        }
    }

    /// The project folder of this engine that contains `dir`, looking upward.
    pub fn find_root(self, dir: &Path) -> Option<PathBuf> {
        match self {
            Engine::Unity => super::find_unity_root(dir),
            Engine::Unreal => super::unreal::find_unreal_root(dir),
            Engine::Godot => super::godot::find_godot_root(dir),
        }
    }
}

/// True when `d` itself is the root folder of a project of `engine`.
fn is_root(engine: Engine, d: &Path) -> bool {
    match engine {
        Engine::Unity => d.join("Assets").is_dir() && (d.join("ProjectSettings").is_dir() || d.join("Packages").is_dir()),
        Engine::Godot => d.join("project.godot").is_file(),
        Engine::Unreal => std::fs::read_dir(d)
            .map(|rd| rd.flatten().any(|f| f.path().is_file() && f.path().extension().map(|x| x.eq_ignore_ascii_case("uproject")).unwrap_or(false)))
            .unwrap_or(false),
    }
}

/// The engine whose project contains `dir` and that project's root. The nearest project wins (a Godot project kept
/// inside an Unreal project's folder is the Godot one). A folder named `Assets` alone still counts as Unity, like the
/// Unity export always accepted.
pub fn detect(dir: &Path) -> Option<(Engine, PathBuf)> {
    for d in dir.ancestors() {
        for engine in [Engine::Godot, Engine::Unreal, Engine::Unity] {
            if is_root(engine, d) {
                return Some((engine, d.to_path_buf()));
            }
        }
    }
    super::find_unity_root(dir).map(|r| (Engine::Unity, r))
}

/// Export `doc` into the project that contains `dir` (`engine` forces one; `None` detects it). Returns the engine,
/// the project root and the plan (same contract as [`super::write_unity_package_plan`]; nothing is written with
/// `dry_run`).
pub fn write_package_plan(doc: &Doc, dir: &Path, engine: Option<Engine>, dry_run: bool) -> Result<(Engine, PathBuf, Vec<(String, Change)>), String> {
    let (engine, root) = match engine {
        Some(e) => {
            let root = e.find_root(dir).ok_or_else(|| not_a_project(Some(e)))?;
            (e, root)
        }
        None => detect(dir).ok_or_else(|| not_a_project(None))?,
    };
    let plan = match engine {
        Engine::Unity => super::write_unity_package_plan(doc, &root, dry_run)?,
        Engine::Unreal => super::unreal::write_unreal_package_plan(doc, &root, dry_run)?,
        Engine::Godot => super::godot::write_godot_package_plan(doc, &root, dry_run)?,
    };
    Ok((engine, root, plan))
}

fn not_a_project(engine: Option<Engine>) -> String {
    match engine {
        Some(Engine::Unity) => "that folder does not look like a Unity project (it has no Assets folder)".into(),
        Some(Engine::Unreal) => "that folder does not look like an Unreal project (it has no .uproject file)".into(),
        Some(Engine::Godot) => "that folder does not look like a Godot project (it has no project.godot)".into(),
        None => "that folder is not a Unity, Unreal Engine or Godot project (no Assets folder, .uproject file or project.godot)".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lienzo_engine_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn detects_each_engine_from_a_subfolder() {
        let u = tmp("unity");
        std::fs::create_dir_all(u.join("Assets/UI")).unwrap();
        std::fs::create_dir_all(u.join("ProjectSettings")).unwrap();
        assert_eq!(detect(&u.join("Assets/UI")).map(|(e, r)| (e, r)), Some((Engine::Unity, u.clone())));

        let g = tmp("godot");
        std::fs::write(g.join("project.godot"), "config_version=5\n").unwrap();
        std::fs::create_dir_all(g.join("scenes/ui")).unwrap();
        assert_eq!(detect(&g.join("scenes/ui")), Some((Engine::Godot, g.clone())));

        let ue = tmp("unreal");
        std::fs::write(ue.join("Game.uproject"), "{}").unwrap();
        std::fs::create_dir_all(ue.join("Content/UI")).unwrap();
        assert_eq!(detect(&ue.join("Content/UI")), Some((Engine::Unreal, ue.clone())));

        let none = tmp("none");
        assert_eq!(detect(&none), None);
        for d in [u, g, ue, none] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn the_nearest_project_wins() {
        let ue = tmp("nested");
        std::fs::write(ue.join("Game.uproject"), "{}").unwrap();
        let g = ue.join("Tools/GodotMockups");
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(g.join("project.godot"), "config_version=5\n").unwrap();
        assert_eq!(detect(&g).map(|(e, _)| e), Some(Engine::Godot));
        assert_eq!(detect(&ue).map(|(e, _)| e), Some(Engine::Unreal));
        let _ = std::fs::remove_dir_all(ue);
    }

    #[test]
    fn keys_round_trip() {
        for e in Engine::ALL {
            assert_eq!(Engine::from_key(e.key()), Some(e));
        }
        assert_eq!(Engine::from_key("UE5"), Some(Engine::Unreal));
        assert_eq!(Engine::from_key("cocos"), None);
    }

    #[test]
    fn a_forced_engine_needs_its_own_project() {
        let g = tmp("forced");
        std::fs::write(g.join("project.godot"), "config_version=5\n").unwrap();
        let doc = crate::model::template(0, 1920.0, 1080.0);
        let err = write_package_plan(&doc, &g, Some(Engine::Unity), true).unwrap_err();
        assert!(err.contains("Unity"), "{}", err);
        let _ = std::fs::remove_dir_all(g);
    }
}
