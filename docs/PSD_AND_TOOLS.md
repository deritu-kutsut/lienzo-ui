# Photopea, PhotoCraft (PSD) and Editing Tools

Lienzo UI exchanges layered **PSD** files (8-bit RGB) with image editors such as **Photopea** and **PhotoCraft**, and
includes four editing tools familiar from those editors: **Copy / Paste style**, **Eyedropper**, **History**, and
**Adjust picture**.

## Part 1: Photopea and PhotoCraft (PSD)

### Export a layered PSD

1. Click **Image…** in the toolbar (or **File › Export as image, PDF or PSD…**, `Ctrl+Alt+E`).
2. Select **PSD** as the **Format** and pick a **Scale** (`0.5×`–`4×` presets, or `0.1×`–`16×` custom).
3. Click **Export…** and choose where to save the `.psd` file.

While exporting, Lienzo UI briefly takes over the editor window to render the flattened composite and each individual
layer through the canvas painter. Do not interact with the window until the status bar reports `Saved: …`.

#### How the design maps to PSD layers

| Lienzo UI | PSD |
|---|---|
| Design background (when visible) | Full-canvas pixel layer named `Background` at the bottom of the stack |
| Element without children | One 8-bit RGBA pixel layer cropped to its bounds (including stroke and drop shadow spread, clipped to the page) |
| Parent element with children | An open layer group (`lsct`) named after the parent; if the parent also draws itself, its own pixels are placed inside the group as `<Name> (shape)` below its children |
| `Empty` container without children | Skipped (no layer written) |
| Mask or `ScrollView` | Clips its descendants' layer bounds to its own rectangle |
| Texts, buttons, controls, strokes, shadows | Rendered to pixels (straight alpha, PackBits RLE) |
| Element visibility and name | Preserved (`flags` visibility bit; Unicode `luni` name up to 200 characters, ASCII fallback up to 60 characters) |

The file is written as a standard version-1 PSD (`8BPS`, 8-bit RGB, 4 channels RGBA, PackBits RLE, normal blend mode
`8BIMnorm`) with a flattened RGBA composite so previews and editors without layer support still show the page.

### Import a PSD

1. Choose **File › Import PSD…** and select a `.psd` file. If the current design has unsaved changes, Lienzo UI asks
   whether to save or discard them first.
2. Lienzo UI creates a new, unsaved design sized to the PSD canvas with a transparent background (`[0, 0, 0, 0]`) and
   titled after the file name (up to 80 characters).
3. Save the design as a project (**File › Save**, `Ctrl+S`) to keep it.

#### How a PSD maps to a design

| PSD | Lienzo UI |
|---|---|
| Pixel layer (non-empty, non-transparent) | Saved as a PNG in the image library and added as an `Image` element at `(left, top)` with size `(width, height)`, white fill, no border or corner radius, and its PSD `visible` flag and `opacity` (`0`–`255` mapped to `0.0`–`1.0`) |
| Layer group (`lsct` / `lsdk`) | `Empty` container preserving group `name`, `visible` and `opacity`, sized to the bounding box of its direct children (`1 × 1` at `(0, 0)` if empty) |
| Fully transparent or zero-sized layer | Skipped |
| Unbalanced groups | Flattened so their layers are kept instead of dropped |
| Supported input formats | Standard `.psd` (version 1), 8-bit RGB or 8-bit grayscale; uncompressed (0), PackBits RLE (1), ZIP (2) and ZIP with horizontal prediction (3) |

### Command line and MCP

```powershell
# Export a design to a layered PSD (opens the editor window briefly to render, then exits)
lienzo-ui --open menu.editorgui.json --export-image menu.psd
lienzo-ui --open menu.editorgui.json --export-image menu.psd --image-scale 2

# Import a PSD into a new .editorgui.json design (headless)
lienzo-ui --import-psd artwork.psd --save artwork.editorgui.json
```

`--import-psd` can also be combined with `--review` or `--export <game project>`.

AI clients can use two MCP tools (see [MCP.md](MCP.md)):

- `export_psd`: takes `file` (a design in the designs folder) and writes `<designs>/psd/<file>.psd` (overwriting an
  existing `.psd` of the same name; 180 s timeout).
- `import_psd`: takes `file` (the new design name) and `source` (an absolute local path to an existing `.psd`; network
  UNC paths are rejected). It never overwrites an existing design.

### PSD limitations

- **Texts and controls become pixels:** exported texts, shapes, buttons and other controls are rasterized. Imported PSD
  layers always become `Image` elements (never editable `Text` or UI controls).
- **8-bit RGB or grayscale only:** `.psb` (Large Document Format), 16/32-bit channels, CMYK, Lab and indexed color
  modes are rejected on import. Export always writes 8-bit RGB.
- **Blend modes, masks, effects and vector/adjustment layers:** on import, blend modes are ignored (everything renders
  as normal) and extra channels such as layer masks are skipped. On export, all layers use normal blend mode (`norm`),
  element opacity is baked into each layer's rendered pixels (PSD layer opacity is written as `255`), and portrait
  overrides are not exported.
- **Size and layer limits:**
  - **Export:** canvas output is capped at `16,384` px per side and `32,000,000` total pixels (and the PSD writer caps
    at `30,000 × 30,000` px and `32,767` layer records). The editor window must be at least `64 × 64` physical pixels
    while exporting.
  - **Import:** files over `200 MB`, canvases or layers over `16,384` px on a side, more than `2,000` layers, more than
    `60` channels per layer, or more than `160 MB` of decoded RGBA pixel data across all layers are rejected. A PSD with
    no layer records or no non-transparent layers fails to import.
  - **Group nesting:** on import, groups nested deeper than `128` levels (`MAX_DEPTH`) are flattened into their parent.
- **Export dialog options:** in the **Export as image, PDF or PSD** window, the **Transparent background** checkbox is not
  shown for PSD (individual layers are still rendered with straight alpha, and the composite is captured with
  transparency).

### Checking PSD files

Exported PSD files have been verified with **ImageMagick** and by **re-importing them into Lienzo UI**, and the reader,
writer and design planner are covered by unit tests in `src/psd.rs` and `src/psd_design.rs`. They have **not yet been
opened in Photopea or PhotoCraft**.

---

## Part 2: Editing tools

All four tools are available from the **Edit** menu (and **Adjust picture…** also appears in the Inspector next to
**Sprite** when an `Image` element has a picture assigned). Keyboard shortcuts are ignored while typing in a text field
or in test/preview mode.

### Copy and paste style (`Ctrl+Alt+C` / `Ctrl+Alt+V`)

Copies the visual styling of the first selected element and applies it to every currently selected unlocked element
(**Edit › Copy style** and **Edit › Paste style**).

- **Copied properties:** fill color (`fill`), gradient fill (`fill2`), border color and width (`stroke`, `stroke_w`),
  corner radius (`radius`), opacity (`opacity`), drop shadow (`shadow`), text color (`text_color`), font family
  (`font`), font size (`font_size`), bold, italic, underline, and horizontal/vertical alignment (`align`, `valign`).
- **Not copied:** position, size, rotation, element type, text content, image/sprite, layout group, anchors/pivot,
  visibility, lock state, or on-click code.
- **Limits:** locked elements are skipped when pasting. The copied style lives in memory for the current editor session
  only (it cannot be pasted into another Lienzo UI window; copying also places the placeholder text `"Lienzo UI style"`
  on the system clipboard so `Ctrl+Alt+V` triggers a paste event).

### Eyedropper (`I`)

Samples any pixel inside the Lienzo UI window (**Edit › Eyedropper**, or press `I` to toggle on/off; `Esc` cancels).

- **Click:** samples the pixel under the crosshair, copies its `#RRGGBB` hex code to the system clipboard, and applies
  the color to all selected unlocked elements — setting **text color** on `Text` elements and **fill color** on all
  other elements.
- **Shift+click:** applies the sampled color to the **border** (`stroke`) of selected unlocked elements and raises
  border width (`stroke_w`) to at least `2 px` if it was smaller.
- **Limits:** samples only inside the Lienzo UI window (not outside on the desktop), always writes full opacity
  (`alpha = 255`), and skips locked elements.

### History panel (`Ctrl+H`)

Opens a floating **History** window (**Edit › History…**) listing every stored step from oldest (`Start`) to newest:
past undo steps, the current state (highlighted), and redo steps (dimmed).

- Each step is labeled automatically by comparing consecutive snapshots: `Added`, `Removed`, `Changed` (with the
  element name, or `× N` when multiple elements changed), or `Changed the canvas`.
- Click any row to jump directly to that state (runs the required undo or redo steps).
- **Limits:** backed by the in-memory undo/redo stack, capped at **200 steps** or **64 MB** of estimated snapshot
  memory (whichever is reached first; older steps are trimmed). History is not saved to disk across sessions and is
  frozen during test/preview mode.

### Adjust picture

Opens a modal **Adjust picture** window for the picture assigned to the first selected element (**Edit › Adjust
picture…**, or **Adjust picture…** beside **Sprite** in the Inspector).

- **Live preview:** shows a thumbnail preview (up to `360 × 260` px) updated as you drag controls.
- **Color sliders** (applied in order — Hue, Saturation, Contrast, Brightness — while preserving alpha):
  - **Brightness:** `-100` to `100`
  - **Contrast:** `-100` to `100`
  - **Saturation:** `-100` to `100`
  - **Hue:** `-180°` to `180°`
- **Geometry and crop:** **Flip horizontally**, **Flip vertically**, **Rotate 90°** (clockwise quarter-turns), and
  **Trim transparent edges** (crops to the tightest box containing every pixel with alpha > `0`).
- **Apply / Reset:** **Apply** (enabled only when at least one setting differs from default) saves the adjusted pixels
  as a new PNG (`<name> adjusted.png`) in your image library, assigns it to the element, and clears any 9-slice
  (`slice = None`). The original image remains untouched in the library. When trimming or rotating by 90°/270°, the
  element's box resizes around its center to preserve pixel scale.
- **Limits:** requires the first selected element to have an image; pictures larger than **16,000,000 pixels** (16 MP)
  are rejected; the window closes automatically if the element is deleted or its image changes while open; adjustments
  are baked into a new PNG on Apply (there is no live filter stack to re-edit later, though Undo reverts the element
  and the original file stays in the library).
