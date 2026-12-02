# Export to Godot

Lienzo UI exports a design to a **Godot 4** project as a native scene of `Control` nodes plus GDScript. No addon is
needed. Checked with Godot 4.7.2.

## Quick start

1. Click **Export** (Ctrl+E) and choose the folder of your Godot project (the one with `project.godot`). The engine is
   detected from the folder.
2. In Godot, open `res://lienzo_ui/<Class>/<Class>.tscn`, or instance it in your game scene.
3. For the design to scale with the window like it does in Unity, set **Project Settings › Display › Window › Stretch ›
   Mode** to `canvas_items` and the viewport size to the design's reference resolution (Lienzo UI does not change your
   project settings).

## What the export writes

| Path (inside `res://lienzo_ui/`) | What it is |
|---|---|
| `<Class>/<Class>.tscn` | The scene: one node per element, with the same hierarchy and names |
| `<Class>/<Class>ViewBase.gd` | Generated script: references to the named elements, signals and the on-click actions |
| `<Class>/<Class>View.gd` | Your script (`extends <Class>ViewBase`), attached to the scene root. Written once, never overwritten |
| `sprites/*`, `fonts/*` | The design's pictures and fonts |
| `shaders/lienzo_shape.gdshader` | Exact ellipses and 9-slice with custom pixels per unit |
| `runtime/*` | Safe area and portrait layout helpers (only when the design uses them) |

A generated file is only overwritten when its first line carries the generated marker, so your own scripts are never
replaced. Unchanged files are not touched. Add `--dry-run` (command line) or `dry_run: true` (MCP) to see the list of
files first.

## How the design maps to Godot

| Lienzo UI | Godot |
|---|---|
| Container | `Control` |
| Panel | `Panel` with a `StyleBoxFlat` (fill, corner radius, border, shadow) |
| Circle | `Panel` with an exact ellipse shader |
| Image | `TextureRect`, or `NinePatchRect` for 9-slice; a gradient fill becomes a `GradientTexture2D` |
| Text | `Label` (`RichTextLabel` when underlined) with font, size, color and alignment |
| Button, Toggle, Slider, Input field, Drop-down | `Button`, `CheckBox`, `HSlider`, `LineEdit`, `OptionButton` |
| Scroll view | `ScrollContainer` with a content node as tall as in Unity |
| Horizontal / vertical / grid layout | `HBoxContainer` / `VBoxContainer` / `GridContainer` |
| Mask | `clip_contents` |
| Anchors, pivot, rotation, opacity | Godot anchors and offsets (y-up converted to y-down), `pivot_offset`, `rotation`, `modulate` |
| Pixel art mode | Nearest-neighbor texture filter |
| Safe area, portrait layout | Generated runtime scripts that react to the window size and the notch |

The on-click code of each element is translated to GDScript (show, hide, toggle, texts, values, colors, messages…).
Code that cannot be translated is kept as a `# TODO` comment with the original code, so the script always loads.

## Known differences

- The drop shadow is slightly softer than in Unity, and bold / italic are synthesized from the font.
- Godot ignores the rotation of children inside layout containers.
- Unity-only settings (canvas render mode, sort order, embed) have no Godot equivalent and are ignored.
- Pictures that live in a Unity project (`unity:` / `Assets/...`) cannot be copied: the export warns and uses the same
  placeholder Lienzo UI shows.

## Command line and MCP

```powershell
lienzo-ui --open menu.editorgui.json --export "C:\Games\MyGodotGame" --dry-run
lienzo-ui --open menu.editorgui.json --export "C:\Games\MyGodotGame"
```

`--engine godot` forces the engine when the folder holds more than one kind of project. AI clients use the MCP tool
`export_project` (see [MCP.md](MCP.md)).

## Checking the export

`tools/godot-check/check.ps1` exports every template and sample design to a temporary Godot project, opens every scene
headless (any parse or script error fails the check) and renders them to PNG for a side-by-side look.
