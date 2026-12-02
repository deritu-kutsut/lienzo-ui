# UI Canvas (Unreal Engine 5.8 Plugin)

**UI Canvas** is the native Unreal Engine 5.8 C++ port of *EditorGUI ("Lienzo UI")*. It imports `editor-gui/ugui/2` JSON screen designs into native **UMG** assets so you can design game UI screens once and use them immediately in Unreal Engine — complete with rounded panels, outlines, drop shadows, diagonal gradients, ellipses, pixel-art sprites, layout groups, interactive controls, and embedded `onClick` actions.

## Architecture: Editable Widget Blueprints + Data-Driven Runtime

UI Canvas combines **both** Unreal UMG workflows behind a single unified widget builder (`FUICanvasWidgetBuilder`):

1. **Editable UMG Widget Blueprints (`WBP_<ClassName>`)**: Importing a `.json` file creates (or updates) a native `UWidgetBlueprint` in `/Game/UICanvas/Widgets/` parented to `UUICanvasWidget`. Its `WidgetTree` is populated through `UWidgetBlueprintFactory` + `UWidgetTree` so designers can inspect, tweak, and animate every widget directly in the UMG Designer.
2. **Data-Driven Runtime Screens (`DA_<ClassName>` + `UUICanvasWidget`)**: Each import also produces a `UUICanvasDesign` (`UPrimaryDataAsset`) in `/Game/UICanvas/Designs/` containing the full parsed schema, imported sprites, generated gradient textures, and source JSON path. At runtime you can spawn screens directly from a `UUICanvasDesign` asset or from a raw JSON string via `UUICanvasBlueprintLibrary`.

When an imported `WBP_*` runs at runtime, `UUICanvasWidget` detects the compiled `WidgetTree`, binds all interactive controls using serialized `ElementBindings` (never overwriting designer edits), wires Blueprint delegates, and executes embedded `onClick` mini-scripts when enabled.

## Installation

1. Copy `Unreal/Plugins/UICanvas` into your project's `Plugins/` directory (already discovered automatically in `ToolsHost`).
2. Build the project or run:
   ```powershell
   powershell -NoProfile -File Unreal/build_plugin.ps1 -Plugin UICanvas
   ```
3. Enable **UI Canvas** under **Edit > Plugins > Deritu Tools** if not already enabled. No additional third-party or engine plugins are required.

## Quick Start

1. Open **Tools > UI Canvas > Importer & Preview** (or **Tools > UI Canvas > Import design...**).
2. Click **Preview** on any of the seven bundled sample designs (`Resources/Samples/Designs/`):
   - `MenuPrincipal.json` — Main menu with diagonal gradient, circular moon, vertical button stack, and interactive `onClick` scripts.
   - `HUDDeJuego.json` — Game HUD with top bar, health bar slider, score counter, horizontal action bar, and circular minimap mask.
   - `HUDPixelArt.json` — Pixel-art HUD with crisp nearest-neighbor PNG icons (`espada.png`, `escudo.png`, `pocion.png`, `moneda.png`).
   - `Ajustes.json` — Settings screen with vertical `ScrollView`, `Slider`s, `Toggle`, `Dropdown`, and `InputField`.
   - `Inventario.json` — 4-column `Grid` inventory panel with close button.
   - `TiendaDelHerrero.json` — Blacksmith shop grid with buy/close buttons.
   - `VentanaDeDialogo.json` — Modal confirmation dialogue with dim overlay and horizontal buttons.
3. Click **Import** (or **Import All Bundled Samples**) to generate `/Game/UICanvas/Designs/DA_*`, `/Game/UICanvas/Widgets/WBP_*`, and `/Game/UICanvas/Sprites/*`.
4. Show any imported screen in Blueprint:
   - **Widget Blueprint**: `Create Widget` (`WBP_MenuPrincipal`) -> `Add to Viewport`.
   - **Data Asset**: `Show Design On Viewport` (`DA_MenuPrincipal`).

## Auto-import from Lienzo UI

Lienzo UI's Unreal export writes `<Project>/LienzoUI/Designs/<Class>.json`, the pictures to `LienzoUI/Sprites/` and the fonts to `LienzoUI/Fonts/` (and installs this plugin in `Plugins/UICanvas` when the project has no copy or an older one). Like Unity's importer, UI Canvas then imports every design that is **new or newer than its imported `DA_<Class>`** (the JSON, or a picture / font it uses, changed):

- on editor startup, once the asset registry has loaded, and
- whenever something in `LienzoUI/` changes while the editor is open (DirectoryWatcher, debounced; never during Play In Editor).

Each design becomes `/Game/UICanvas/Widgets/WBP_<Class>` + `/Game/UICanvas/Designs/DA_<Class>`. Pictures resolve from `LienzoUI/Sprites/<file>` (project-relative sources, and also `Assets/EditorGUI/Sprites/<file>` from older files). A font family `<Family>` used by the design is imported from `LienzoUI/Fonts/<Family>.ttf|otf|ttc` as `/Game/UICanvas/Fonts/F_<Family>` (a family you mapped to your own font in the `DA_` keeps it).

Turn it off in **Project Settings > Plugins > UI Canvas > Auto-import Lienzo UI designs** (saved in `Config/DefaultEditor.ini`). **Tools > UI Canvas > Re-import Lienzo UI designs** imports them all on demand.

## Interactive In-Editor Tutorial

Open **Tools > UI Canvas > UI Canvas: Interactive Tutorial** (also opens once on first launch). It includes three tracks with auto-detected completion (`IsDone`), one-click actions (`Do it for me`), and navigation (`Show me`):

- **Beginner (8 steps)**: Opening the importer, importing `MenuPrincipal.json`, inspecting `WBP_MenuPrincipal` in UMG Designer, testing `onClick` actions in Live Preview, importing `Ajustes.json` and `HUDPixelArt.json`, importing all 7 samples, and displaying a screen in PIE.
- **Intermediate (6 steps)**: DataAsset vs Widget Blueprint workflows, Unity Y-up to UMG Y-down anchor conversion, layout containers & grids, styling & pixel-art filtering, `Rebuild all designs`, and Blueprint event wiring.
- **Pro (6 steps)**: Module architecture, C++ spawning from asset or raw JSON, generating C++ `ViewBase`/`View` stubs, custom fonts/sprites/`onClick` verbs, performance/packaging tips, and running the automation test suite.

## API Overview

### Blueprint & C++ (`UUICanvasWidget`)

- **Delegates**: `OnElementClicked`, `OnSliderValueChanged`, `OnToggleChanged`, `OnDropdownChanged`, `OnInputCommitted`, `OnActionMessage`.
- **Element Lookup & Manipulation**: `FindWidgetByName`, `FindWidgetByPath`, `SetElementText`, `GetElementText`, `SetElementColor`, `SetElementVisible`, `IsElementVisible`, `ToggleElementVisible`, `SetSliderValue`, `GetSliderValue`, `SetToggleChecked`, `IsToggleChecked`, `SetDropdownIndex`, `GetDropdownIndex`, `GetDropdownSelectedOption`, `SetInputText`, `GetInputText`, `SimulateButtonClick`, `ExecuteOnClickScript`.
- **Blueprint Function Library (`UUICanvasBlueprintLibrary`)**: `CreateCanvasWidgetFromDesign`, `CreateCanvasWidgetFromJson`, `ShowDesignOnViewport`.

```cpp
// Spawn from a UUICanvasDesign asset
UUICanvasWidget* Screen = UUICanvasBlueprintLibrary::ShowDesignOnViewport(this, DesignAsset, 0);
Screen->OnElementClicked.AddDynamic(this, &AMyHUD::HandleElementClicked);
Screen->SetElementText(TEXT("Subtítulo"), TEXT("Ready!"));

// Or build directly from raw JSON
UUICanvasWidget* Dynamic = UUICanvasBlueprintLibrary::CreateCanvasWidgetFromJson(this, JsonString);
```

### Pure Logic (`FUICanvasLogic`)

`Source/UICanvas/Public/Logic/UICanvasLogic.h` contains engine-agnostic parsing and math: `ParseDesignJson`, `ParseHexColor`, `ConvertRectToAnchorData`, `ConvertRotationZ`, `ComputeCanvasScale`, `ComputeGridColumns`, `ParseOnClickScript`, `GenerateRoundedRectPixels`, `GenerateEllipsePixels`, `GenerateGradientPixels`, and C++ View codegen (`GenerateViewBaseHeaderCode` / `SourceCode`, `GenerateViewSubclassHeaderCode` / `SourceCode`).

## Unity to Unreal Mapping

| Unity (`EditorGUI`) | Unreal (`UICanvas`) | Notes |
|---|---|---|
| `Designs/*.json` (`editor-gui/ugui/2`) | `UUICanvasDesign` (`DA_*`) + `Resources/Samples/Designs/*.json` | 100% compatible JSON format |
| `Prefabs/*.prefab` | `UWidgetBlueprint` (`WBP_*`) | Parented to `UUICanvasWidget` with editable `WidgetTree` |
| `Tools > Lienzo UI > Importar diseño…` | `Tools > UI Canvas > Import design...` | Native multi-file picker + Importer & Preview tab |
| `Tools > Lienzo UI > Regenerar todos los prefabs` | `Tools > UI Canvas > Rebuild all designs` | Re-imports every `UUICanvasDesign` from `SourceFilePath` |
| `Canvas` + `CanvasScaler` | `UCanvasPanel` + `ReferenceResolution` / `ScaleMatch` | `FUICanvasLogic::ComputeCanvasScale` mirrors Unity log2 scaling |
| `RectTransform` (Y-up) | `UCanvasPanelSlot` (`FAnchorData`, Y-down) | Exact Y-flip for point and stretched axes + negated `RotationZ` |
| `Empty` / `Panel` / `Image` | `UCanvasPanel` / `UOverlay` / `UImage` | Native `FSlateRoundedBoxBrush` for rounded rects, ellipses & outlines |
| `TextMeshProUGUI` | `UTextBlock` inside alignment `UBorder` | Bold/italic, alignment, padding, auto-wrap, shadow, custom `Fonts` map |
| `Button` / `Toggle` / `Slider` | `UButton` / `UCheckBox` + label / `USlider` | Styled brushes, interactable/locked state, wired delegates |
| `TMP_InputField` / `TMP_Dropdown` / `ScrollRect` | `UEditableTextBox` / `UComboBoxString` / `UScrollBox` | Hint text, option list, vertical scroll with `contentHeight` |
| `Horizontal` / `Vertical` / `GridLayoutGroup` | `UHorizontalBox` / `UVerticalBox` / `UGridPanel` | Padding wrapper `UBorder`, spacing, `USizeBox` cell sizing |
| `RectMask2D` | `EWidgetClipping::ClipToBounds` | Applied on masked panels and scroll frames |
| `Shadow` component | Offset `UOverlay` shadow image / `UTextBlock` shadow | Mirrors `shadow.offset` (with Y flip) and `shadow.color` |
| `RoundedSprite` / `EllipseSprite` / `GradientSprite` | `FSlateRoundedBoxBrush` + generated `UTexture2D` gradients | Pixel-generator math also ported in `FUICanvasLogic` |
| `pixelArt` (`FilterMode.Point`, uncompressed) | `TF_Nearest`, `TMGS_NoMipmaps`, `TC_EditorIcon`, `NeverStream` | Applied to imported sprites and generated textures |
| `<Class>ViewBase.cs` + `<Class>View.cs` | `UUICanvasWidget` API + optional C++ View stub exporter | Exported via Importer **C++** button (`View` never overwritten) |
| `<Class>OnGUI.cs` / `UI Toolkit` (UXML/USS) | Adapted via `UUICanvasWidget` runtime builder + `WBP_*` | Unreal uses UMG/Slate natively; no separate IMGUI/USS backend needed |
| Embedded `onClick` mini-script | `FUICanvasLogic::ParseOnClickScript` + `ExecuteOnClickScript` | Supports Spanish & English verbs (`texto`/`text`, `color`, `mensaje`/`message`, `ocultar`/`hide`, `mostrar`/`show`, `alternar`/`toggle`, `yo`/`self`) |

## Automation Tests

Run all tests in **Session Frontend > Automation** by filtering for `Deritu.UICanvas`:

- `Deritu.UICanvas.Logic.*` — Hex colors, Unity-to-UMG rect math, CanvasScaler & grid math, `onClick` parser, SDF/gradient pixel math, identifier sanitization, and parsing all 7 bundled designs.
- `Deritu.UICanvas.Runtime.*` — Building runtime UMG widget trees for all 7 bundled designs, interactive control API (`Ajustes`), and `onClick` script execution (`MenuPrincipal`, `VentanaDeDialogo`).
- `Deritu.UICanvas.Editor.*` — Full editor import into `UWidgetBlueprint` + `UUICanvasDesign` + pixel-art sprites (`HUDPixelArt.json`) and C++ View codegen.
- `Deritu.UICanvas.Tutorial.TracksValid` — Validates all 3 tutorial tracks (`>= 5` steps, non-empty titles/bodies, safe `IsDone`).
- `Deritu.UICanvas.AutoImport.*` — Lienzo UI auto-import: sprite / font resolution from `LienzoUI/`, new / changed / up-to-date detection (`ImportsNewAndChangedDesigns`), and `ProjectDesigns`, which waits for the startup scan and checks that every `<Project>/LienzoUI/Designs/*.json` has an up-to-date `DA_` and a compiled `WBP_` (passes with a note when the project has none).
