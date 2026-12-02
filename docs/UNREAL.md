# Export to Unreal Engine

Lienzo UI exports a design to an **Unreal Engine 5.8** project as a native **UMG Widget Blueprint**, through the free
**UI Canvas** plugin that Lienzo UI installs for you.

## Quick start

1. Click **Export** (Ctrl+E) and choose the folder of your Unreal project (the one with the `.uproject` file). The engine
   is detected from the folder.
2. Open (or return to) the Unreal editor. If the project is a C++ project, build it once so the plugin compiles; a
   Blueprint-only project asks to build the new plugin when it opens.
3. The plugin creates `/Game/UICanvas/Widgets/WBP_<Class>` (an editable Widget Blueprint) and
   `/Game/UICanvas/Designs/DA_<Class>` (a data asset). Show it with **Create Widget → Add to Viewport**, or
   **Show Design On Viewport** with the data asset.

Every later export only rewrites what changed, and the plugin re-imports the design on its own while the editor is open.

## What the export writes

| Path (relative to the `.uproject`) | What it is |
|---|---|
| `LienzoUI/Designs/<Class>.json` | The design (`editor-gui/ugui/2`, the same file the Unity importer reads) |
| `LienzoUI/Sprites/*` | The design's pictures (png / jpeg / gif / webp) |
| `LienzoUI/Fonts/*` | The fonts it uses (`.ttf` / `.otf` / `.ttc`), imported as Unreal font assets |
| `Plugins/UICanvas/**` | The UI Canvas plugin (C++ source), installed only when the project has no copy or an older one |

The export never downgrades the plugin, never installs a second copy (it warns when UI Canvas is already in another
`Plugins/` folder, in `AdditionalPluginDirectories` or in the engine), never deletes files and never edits the
`.uproject`: the plugin is enabled by default. Add `--dry-run` (command line) or `dry_run: true` (MCP) to see the list of
files first.

## Auto-import

On editor startup and whenever `LienzoUI/` changes, the plugin imports every `LienzoUI/Designs/*.json` that is new, or
newer than its data asset (pictures and fonts count too). It never runs during Play In Editor. Turn it off in
**Project Settings › Plugins › UI Canvas › Auto-import Lienzo UI designs**; **Tools › UI Canvas › Re-import Lienzo UI
designs** imports them all on demand.

## How the design maps to UMG

Anchors and pivots (Unity's y-up convention converted to UMG's y-down), rounded panels, outlines, drop shadows,
gradients, ellipses, pictures with 9-slice and pixel-art filtering, text styles and fonts, buttons, toggles, sliders,
input fields, drop-downs, scroll views, masks and horizontal / vertical / grid layouts. The on-click code of each
element runs in the widget (`UUICanvasWidget`), and every control raises Blueprint events (`OnElementClicked`,
`OnSliderValueChanged`, `OnToggleChanged`, `OnDropdownChanged`, `OnInputCommitted`). See the plugin's README
(`Plugins/UICanvas/README.md`) for the full API.

## Command line and MCP

```powershell
lienzo-ui --open menu.editorgui.json --export "C:\Games\MyUnrealGame" --dry-run
lienzo-ui --open menu.editorgui.json --export "C:\Games\MyUnrealGame"
```

`--engine unreal` forces the engine when the folder holds more than one kind of project. AI clients use the MCP tool
`export_project` (see [MCP.md](MCP.md)).

## Requirements

Unreal Engine 5.8 with a C++ toolchain (Visual Studio 2022 or newer on Windows) to compile the plugin the first time.
