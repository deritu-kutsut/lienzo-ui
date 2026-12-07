# Changelog

Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added
- **Format: `schema_version` and `targets`.** A design and each element can carry data of other game targets (`"targets": { "<name>": { ... } }`) and an optional format version. The program keeps this data as it came when it saves, so a version that does not know a target no longer deletes it. Every exporter ignores it; existing designs save exactly as before. See [docs/FORMAT.md](docs/FORMAT.md).
- **Minecraft components (Item, Glyph, InventorySlot).** A registry of components stored in `targets.minecraft` (no new element kinds): palette entry, inspector block with validation, and review warnings. Other engines export them as the plain image or panel. See [docs/FORMAT.md](docs/FORMAT.md).
- **Minecraft profile `minecraft.inventory`** (Paper 1.20.1, vanilla client): menu *Minecraft* to enable it, canvas and slot grid of the chest screen, and review checks of rows, slots and components. See [docs/FORMAT.md](docs/FORMAT.md).
- **Inventory editor for Minecraft:** slot grid on the canvas, snapping of slots and items to cells, Item picker and *Snap to slot cell* in the inspector, and *Minecraft > Insert shop example*.
- **Minecraft export (`--engine minecraft`):** writes the DUI-IR document (`plugins/DalytriaUI/interfaces/<id>.dui.json`) and, for Glyphs, a reproducible resource pack and zip. It validates against the `minecraft.inventory` profile and refuses designs that exceed it.
- **Minecraft pieces:** 14 ready-made pieces with the look of the game (buttons, title, label, panel, well, progress bar, divider, tick box, card) with raised or sunken relief and a bar with its own value. They are plain panels and texts, so the exporter bakes them into the background picture.
- **Pages (Minecraft):** a design can hold up to 32 pages, shown as tabs above the canvas (add, rename, duplicate, reorder, delete, copy the action that opens a page). Each page keeps its own elements and screen; the export writes one interface per page and a slot opens another with `dui.open:<id>`. Single-page files are unchanged.
- **Try it (Minecraft):** F5 shows the container over a dimmed world as the player sees it. Hovering a slot shows the tooltip of its item (name and lore), a click on a slot with an action reports what the server would run and `dui.open:<id>` goes to that page of the design.
- **World behind the container:** menu *Minecraft > World behind the container* shows the game world behind the design in the editor, not only in Try it.
- **Automatic layout for Minecraft:** MC row, column, grid and two columns containers (game pixels) place their children themselves; the pieces inside are baked as usual.
- **Code view (Minecraft), editable:** menu *Minecraft > Code view (HTML and CSS)* shows the page on screen as HTML and CSS (boxes in game pixels, `data-slot` / `data-action` / `data-material` on slots and items). Edit it and press *Apply to design*: position, size, colours, border, radius, text, font size, alignment, opacity and the data of slots and items are read back; a box without `data-id` is a new element and a deleted box deletes its element; a slot number that changes moves the element to that cell. A text that cannot be read changes nothing, hostile values are clamped, and applying the text unchanged leaves the design exactly as it was.
- **Item pictures and names (Minecraft):** *Minecraft > Item textures…* loads, by hand, the item and block textures of the game version you choose from your own copy (a client `.jar`; also `--minecraft-textures <version|jar>`). They show in the editor and in Try it, and the material field gets a searchable list of every item. Lienzo UI does not include or share Minecraft content: the textures stay in a folder of your computer, are never written into a design, an export or a resource pack, and *Remove textures* deletes them.
- **Blocks as cubes:** a block without a flat item picture (stone, a furnace, a log…) is drawn as the game does in inventories: a cube with a light top and darker sides, built from its block textures.
- **Code view reads CSS:** the `<style>` block now applies: `.class { ... }` rules reach every box of that class and the box's own `style` wins. Also read: `border` in any order or `none`, `border-width/color/style`, `font-style: italic`, `text-decoration: underline`, colour names (`red`, `transparent`...), `start`/`end` alignment. What cannot be applied (other selectors, `@media`, `%`/`em` lengths, unknown properties) is reported in the window, not dropped silently.
- **Chests, shulker boxes, heads, beds, banners and shields:** the textures loaded by hand now also include the entity sheets of chests (normal, trapped, ender), the 17 shulker boxes, the heads (player, skeleton, wither skeleton, zombie, creeper), the 16 beds (seen from above), the 16 banners (the base cloth tinted with the dye) and the shield. Chests, shulker boxes and heads are drawn as cubes built from their model faces.
- **Docs and tests (Minecraft):** [docs/MINECRAFT.md](docs/MINECRAFT.md) explains the editor and the export; golden files for the pieces and for a two-page design; the Try it messages are translated; `tools/check_i18n.py` lists interface texts without a Spanish translation.
- **Fix:** the item picker of the inspector no longer closes when you click its search box; the warnings and errors of the code view are translated.
- **World behind the container is a setting of the design** (`targets.minecraft.world`): saved with the file, and the MCP tool `minecraft_settings` (also `--minecraft-set world=true|false`) turns it on and off like the menu does.
- **Right click, shift click and sound per slot (Minecraft):** the *Inventory slot* component has *Right-click action*, *Shift-click action* and *Click sound* (with volume and pitch); the export writes them as optional fields with the capabilities `click_right`, `click_shift` and `sound`, Try it answers right and shift clicks, and the code view reads them. The Dalytria UI runtime answers them (tested on Paper 1.20.1 with a bot: left, right and shift clicks run their own actions; number keys and drop are ignored).
- **Minecraft dialogs, first step (`src/mcdialog.rs`):** the model of a dialog (the native screens of Minecraft 1.21.6+ that the plugin Dialog Engine opens), its checks (about 40 rules of the Dialog Engine guide: ids, inputs, sliders, options, actions, placeholders, risky commands...) and the compiler that writes its YAML, ported from the Standard Dialog package of the project ai-interface-designer so both describe a dialog the same way. The YAML of its three examples (shop, confirmation, report form) loads in Dialog Engine 0.9.0 on Paper 1.21.11 with the expected counts of buttons, inputs and body entries. Nothing in the editor uses it yet.
- **MCP for Minecraft:** `minecraft_pages` (list, add, duplicate, move, remove, rename, switch, open_action; also `--minecraft-pages <op>` on the command line) and `minecraft_screenshot` (world, code, Try it, page, selected element, item picker, window size), so an assistant can do and check what used to need mouse clicks. The MCP tests cover them (182 checks).
- **Polish:** the value of a progress bar is at the top of the inspector (it was at the bottom, out of sight); a duplicated page is named "<name> copy" in your language.
- **Fix:** renaming a page works: the name is typed in a small window (also opened by double-clicking the tab), because a text box inside a context menu closed it when clicked. The title, label and hint pieces are visible in the palette.
- **Fix:** the Minecraft pieces were drawn four times too large; the canvas of an inventory is in game pixels.
- Tests: golden files of every exporter (`tests/golden/`) and round-trip tests of old design files.

## [1.12.0] - 2026-12-04

Export to RPG Maker MV, Visual Novel Maker and RPG in a Box, PSD in and out, ForgeGUI packs, new editing tools, a longer tutorial and security fixes.

### Added
- **PSD for Photopea and PhotoCraft:** export the design as a layered PSD (format PSD in the Image window or `--export-image file.psd`) and import a PSD (**Import PSD…**, `--import-psd`, MCP `import_psd` / `export_psd`).
- **Editing tools:** copy and paste style (Ctrl+Alt+C / Ctrl+Alt+V), eyedropper (I), history panel (Ctrl+H) and **Adjust picture…** (brightness, contrast, saturation, hue, flip, rotate, trim). Guide: [docs/PSD_AND_TOOLS.md](docs/PSD_AND_TOOLS.md).
- **Export to RPG in a Box:** the design becomes a widget (`widgets/<id>.scn`) with the program's own text, button, text field and bar elements; panels and pictures are drawn into images. Show it with `show_widget("<id>")`. Verified with the RPG in a Box engine, not yet inside its Widget Editor. Guide: [docs/RPGINABOX.md](docs/RPGINABOX.md).
- **Fit text to its box (Roblox):** a new canvas option (and `fit_text` in the MCP `adjust_design` tool) makes texts that get longer, for example after translating them, shrink to fit.
- **Export to Visual Novel Maker:** adds game scripts to the project (closed in its editor): the runtime, the design and your events script. Show it with `LienzoUI.open("Name")` from a Script command; controls bind to global variables, switches and common events. After exporting, edit any script and save in the VNM editor so it rebuilds the game. Guide: [docs/VNMAKER.md](docs/VNMAKER.md).
- **Export to RPG Maker MV:** the Export button, the command line (`--engine rpgmaker`) and the MCP server accept an MV project. Lienzo UI writes the design to `data/lienzoui/`, the pictures and fonts, and the `LienzoUI` plugin, which shows it as a menu screen or a map HUD with mouse, touch and keyboard. Your `<Name>.events.json` binds controls to common events, switches, variables or scripts and is never overwritten. Guide: [docs/RPGMAKER.md](docs/RPGMAKER.md).
- **ForgeGUI and image packs:** **Import pack (ZIP)…** / **Import folder…** in the Images panel (and `--import-images`) copy every picture of a ForgeGUI export or any icon pack into your library. New MCP tools `import_images` and `set_roblox_image_ids`. Guide: [docs/FORGEGUI.md](docs/FORGEGUI.md).

### Improved
- **MCP server:** new `fix_design` (applies the safe review fixes) and `export_image` (PNG, JPEG, WebP, BMP, PDF or PSD); every tool has a title and MCP annotations (read-only, destructive, writes outside); the descriptions and instructions name all the engines.
- Command line: `--fix` applies the safe fixes of the review (with `--open` and `--save`).
- Review: an element completely outside the page can be brought back with **Fix** (one at a time, never by “Fix all”).
- The interactive tutorial now covers every engine, the art and editing tools, the community and a new **MCP / AI** track; translations and tutorial guides updated in the ten languages.

### Fixed
- Security: a library folder (images, fonts, elements, templates, or the library itself) that is a symlink or junction is no longer read or written, and new library files never write through an existing file or link.
- The Review, Export, Image, Accessibility, Themes and Updates windows open in the middle of the window instead of over the top bar.
- The image window says it also saves PSD.
- Security: the MCP server no longer follows a design file or an output folder that is a link (it could read or write outside the designs folder); a hostile PSD is limited to less memory.
- The subtitle under the app name now mentions Roblox.

## [1.11.0] - 2026-12-03

Export to Roblox, plus an experimental export to Fortnite.

### Added
- **Export to Roblox:** the Export button, the command line and the MCP `export_project` tool accept a Roblox project (a Rojo `default.project.json`, or a folder with a `.rbxl`/`.rbxlx` place file). Lienzo UI writes a `.rbxmx` ScreenGui with its generated view module, your own `<Class>View.client.luau` (never overwritten) and the pictures; uploaded asset ids go in `images.luau`. The portrait layout is applied when the screen is taller than wide. Guide: [docs/ROBLOX.md](docs/ROBLOX.md).
- **Export to Fortnite (UEFN), experimental:** Verse UI code (a generated view class and your creative device) in `Content/LienzoUI/`. Not yet compiled in UEFN. Guide: [docs/FORTNITE.md](docs/FORTNITE.md).
- `--engine` also accepts `roblox` and `fortnite`.

## [1.10.1] - 2026-12-03

### Fixed
- **Top bar overlapped when the window was narrow:** the secondary buttons now collapse into a **More** menu, and the subtitle and update button hide if space is still short. New `--window WxH` flag for screenshots.

## [1.10.0] - 2026-12-03

Export the design as a picture or a PDF.

### Added
- **Export as image or PDF:** the new **Image…** button (also *File → Export as image or PDF…* and Ctrl+Alt+E) saves the design as **PNG, JPEG, WebP, BMP or PDF** at 0.5× to 16× (up to 16 384 px per side), with a quality slider for JPEG and PDF and a **transparent background** option for PNG and WebP. The picture is drawn by the same renderer as the canvas, so it looks exactly like the editor. The PDF is one page the size of the design that holds the picture.
- Command line: `--export-image <file.png|jpg|webp|bmp|pdf> [--image-scale 2] [--image-transparent]` exports without opening any dialog and quits; `--open-image-export` opens the window (screenshots).
- The new texts are translated into all ten interface languages.

## [1.9.0] - 2026-12-02

Export to Unreal Engine and Godot.

### Added
- **Export to Unreal Engine 5.8:** the Export button (Ctrl+E), the command line (`--export`) and the MCP server now accept an Unreal project. Lienzo UI writes the design, pictures and fonts to `LienzoUI/` and installs or updates the free **UI Canvas** plugin (1.1.1, with its own interactive tutorial) in `Plugins/UICanvas` (never downgraded, never installed twice, the `.uproject` is not edited). The plugin imports every new or changed design on editor startup and when the folder changes, creating an editable UMG Widget Blueprint (`WBP_<Class>`) and a data asset (`DA_<Class>`). Guide: [docs/UNREAL.md](docs/UNREAL.md). New `tools/unreal-check/run.ps1` end-to-end check.
- **Export to Godot 4:** a native `.tscn` scene of `Control` nodes (anchors, styles, exact ellipses, 9-slice, gradients, layouts, scroll views, masks, fonts, pixel art), a generated `<Class>ViewBase.gd` with references, signals and the on-click actions translated to GDScript, and your own `<Class>View.gd` that is never overwritten. Safe area and portrait layouts work through small runtime scripts. No addon needed. Guide: [docs/GODOT.md](docs/GODOT.md). New `tools/godot-check/check.ps1`: opens every exported template headless in Godot and renders it.
- **The engine is detected from the folder** you choose (Unity `Assets`, Unreal `.uproject` or Godot `project.godot`; the nearest project wins). `--engine unity|unreal|godot` forces it on the command line.
- **MCP tool `export_project`** (file, project, optional engine, dry_run) for any engine. `export_unity` keeps working.
- The **Code…** window shows the Godot scene and script next to the Unity outputs.

### Changed
- The header button reads **Export to Unity / Unreal Engine / Godot** after the first export (**Export to game project** before), and the Properties panel shows the **Game project** and its engine. Settings written by older versions keep their Unity project.

## [1.8.3] - 2026-11-28

Hierarchy rename box fix.

### Fixed
- **Renaming an element in the Hierarchy panel can be left again:** Esc and a click anywhere else now close the name box (the text you typed is kept). The box asked for the keyboard focus on every frame, so nothing could take it away.

## [1.8.2] - 2026-11-28

Accessibility pass on the template gallery and a smaller dependency tree.

### Fixed
- **Gallery templates meet the review's text and touch minimums at 1920 × 1080.** Buttons, toggles, input fields and drop-downs are at least 64 px tall, and badges, key prompts and icon glyphs use at least 18 px text. 73 templates had "hard to read" or "hard to tap" warnings; now none do. Ten containers in eight templates were adjusted so the taller controls still fit at every resolution. New test `gallery_templates_meet_text_and_touch_minimums`.

### Changed
- **Fewer dependencies:** the Linux Wayland window decorations of `eframe` are turned off (the Windows build is unchanged), which removes the unmaintained `ttf-parser` crate and 44 other packages from the lock file.

## [1.8.1] - 2026-11-27

Editor fixes (undo and zoom, locked elements, rotation) and a dependency security update.

### Fixed
- **Undo / Redo (Ctrl+Z, Ctrl+Y) no longer reset the zoom.** They re-fitted the view every time; now the zoom stays as you left it (it is only re-fitted when you leave the portrait view). New test `undo_and_redo_keep_the_zoom`.
- **Locked elements can be selected with a plain click** when nothing else is under the cursor, so you can unlock them (before, only Alt+click or the Layers panel could). A locked element still does not cover other elements. New test `a_locked_element_alone_can_be_clicked_but_never_covers_others`.
- **Rotating an element that is not a container no longer drags its children** with it: they keep their position and rotation.

### Security
- Updated `url` to 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin()` with nested `blob:` URLs; it came in through `webbrowser`).

## [1.8.0] - 2026-11-27

Template gallery: 312 new templates, with illustrations, in 12 styles.

### Added
- **Template gallery: 312 new templates.** Three layouts, each in a different style, for each of 104 kinds of game screen, grouped like common game UI references: title and system menus (title screen, mode select, difficulty, load/save, loading, credits, settings, button layout, cutscenes, dialogue, tutorials, popups, character intro, feature unlocked), game states (character and level select, setup, lobby, stage intro, pause, party, missions, loot, game over, level complete, results, rewards, leaderboards, post-game), stats and resources (player menu, units, team, stats, abilities, management, inventory, equipping, trading, skins, character creation, tweaks, world customization, upgrades, crafting, boons), information (codex, guides, logs, maps, quests, achievements, profile, collections, gallery, viewer, music player), meta-game (news, profile, friends, chat, online play, photo mode, level editor, liveries, content discovery, stores, bundles, daily rewards, season pass, gacha, upcoming unlocks), HUD (vitals, equipped items, counters, rank, enemy health, notifications, area name, loot log, combos, timers, objectives, waypoints, minimap, compass) and gameplay and controls (wheels, targeting, placement, emotes, button prompts, pickups, quick time events, controls reference, ability buttons, mobile controls, spectral vision, reticles, NPC info, minigames, hacking). Twelve styles: Fantasy, Sci-fi, Minimal, Cartoon, Neon, Military, Horror, Sports, Retro, Elegant, Nature and Pastel.
- **Templates tab:** the classic templates come first; the gallery is grouped in collapsible blocks by kind of screen, and the search box finds templates by screen, style or group in any language. Thumbnails are built when their block is opened.
- **Portrait pages:** gallery templates are built at the largest scale that fits the tall page (no new overlaps), so a modal fills the width instead of floating small in the middle.
- **Illustrations (60 new pictures in the asset pack):** each of the 12 styles has its own key art (16:9), character portrait, two item pictures and an item with a transparent background (PNG with alpha), generated for this pack with AI image tools, and gallery templates use them where an artwork box fits; icons named after common game things (heart, coin, key, chest, trophy…) use the pack's icons. New "Illustrations" category in the Images tab.
- **Illustrations everywhere:** on landscape pages every gallery background and every HUD scene uses the style's key art (under a tint that keeps text readable), and every other item slot holds an item (the style's transparent picture or one of the pack's icons). On a tall page the gradients stay.
- **Made-up games:** every style belongs to its own fictional game (Kingdom of Embers, Starfall, Quiet Hours, Skyhop Kingdom, Neon Citadel, Iron Tide, Dread Hollow, Apex League, Cosmic Cadet, Gilded Court, Wildroot, Petal Parade) whose name, tagline and studio appear in title screens and credits.
- Every gallery template keeps every element inside its parent at 1920 × 1080 and in portrait (1080 × 1920), and its texts meet the WCAG contrast of the review; new tests check the catalog, the styles and each template.

## [1.7.5] - 2026-11-25

IMGUI export fix: the text typed in input fields uses the design's colour.

### Fixed
- **IMGUI export, input fields:** the typed text now uses the design's text colour. It was always a fixed near-black (0.1, 0.1, 0.13), so on a dark field it could not be read. uGUI and UI Toolkit already used the design's colour. New test `input_field_text_uses_design_colour`.

## [1.7.4] - 2026-11-20

Security fix for the MCP server published on npm.

### Security
- **npm package (`lienzo-ui-mcp`):** when run from node_modules it no longer looks for `lienzo-ui.exe` or `target/` next to node_modules (a planted file could have been run as the app) and saves designs in `~/LienzoUI/designs` instead of inside node_modules, where an update would delete them. The app path now comes only from `LIENZO_UI`. Four new checks cover this layout.

## [1.7.3] - 2026-11-20

The MCP server tells every AI that the export writes directly and to dry-run first, and both tutorials cover what is new.

### Changed
- **MCP safety notice:** the server instructions, `lienzo_info`, the `export_unity` description and its answers now say that the export writes straight into the Unity project with no prompt in the editor, and ask the AI to call it with `dry_run: true` first, show you the list and wait for your confirmation. A new «Safe exports» section in `docs/MCP.md` explains it.
- **Tutorials (beginner and pro, in the app and in `docs/`, 10 languages):** they now cover the Portrait layout that every template ships with, previewing fonts and plugins before installing, the Translate button, `--dry-run` and the safe-export rule of the MCP server.

## [1.7.2] - 2026-11-20

Export preview: see what an export would write before it writes anything.

### Added
- **Export preview (`dry_run`):** the MCP tool `export_unity` takes `dry_run: true`, and the command line takes `--export <project> --dry-run`. Nothing is written, created or removed: each file is listed as `new`, `update`, `same` or `remove`, with the same rules as a real export (your own C# files are still skipped, a missing image still fails). Meant for reviewing what an AI client would write into the Unity project before it does.

## [1.7.1] - 2026-11-20

Portrait layouts for every template, and Translate also covers the plugin preview.

### Fixed
- **Portrait button on templates:** every template now carries its own portrait layout (1080 x 1920), stored as overrides of the landscape one. Before, the landscape layout was squeezed into a tall page: Level select was cut off, Character select stayed in one row and the pixel HUD and menu overlapped. The landscape layout is unchanged.
- **Community, Translate:** it now also translates what a plugin preview shows (description and commands), including when the preview is opened after translating.

### Added
- `--portrait` flag (with `--template` or `--open`): opens the design in the Portrait view (screenshots).

## [1.7.0] - 2026-11-20

Preview and translate in the Community, and templates that fit Portrait pages.

### Added
- **Community: Preview button on fonts and plugins.** A font shows sample text drawn with it; a plugin shows its commands, exporters, files and its code (read-only). Nothing is installed and no download is counted.
- **Community: Translate button** on every description. It uses the free MyMemory service only when pressed, shows a note that it is automatic, and "Show original" goes back. Documented in `docs/PRIVACY.md`.
- `--page WxH` (with `--template`): page size for screenshots and checks.

### Fixed
- **Templates in Portrait:** a portrait page (for example 1080 × 1920) is now built at 1080 wide instead of 1920 wide and shrunk, which left every template tiny. Settings, Game over, Level select, Loading screen, Character select (2 × 2 cards) and both pixel templates now fit the page without overlaps; the PC layout is unchanged.
- Character select: the button said "Confirmar" in every language; it now says "Confirm".

## [1.6.3] - 2026-11-19

Small command-line fix.

### Fixed
- **Command line:** `--help` (`-h`) and `--version` (`-V`) now print to the console and exit. Before, they opened the editor window.

## [1.6.2] - 2026-11-19

Small template fixes found in a review of every bundled template.

### Fixed
- **Game HUD template:** the score now sits on a dark panel, so the yellow text keeps a readable contrast over the bright sky (it was 2.4:1; WCAG asks for 3:1).
- **Settings template:** the «Fullscreen» toggle is 70 px tall (it was 50 px), above the 64 px touch-target minimum.
- Internal cleanups: one deprecated egui call and an unneeded `mut` removed.

### Notes
- Versions before 1.6.1 are no longer offered on GitHub (their releases were hidden). Older builds cannot accept the Terms of Use, so they cannot upload to the community; update to the latest version.

## [1.6.1] - 2026-11-19

Stability and security fixes found in a full audit of 1.6.0.

### Fixed
- **Saving and recovery:** Save only writes to the file the design is bound to; Save As is offered otherwise. Closing, opening and creating with unsaved changes now ask first. Autosave retries and warns when it cannot write; recovery files record the owning process so a second window never restores another window's work; 64 MB recovery files are handled.
- **Scripts:** deeply nested data returned by a script can no longer crash the app (scripts run on a large stack; results deeper than 64 levels are rejected). `on_click` of downloaded content is validated.
- **Review:** «Fix all» works in batches (up to 3000 fixes per click) and keeps the original name on the first duplicate.
- **Community:** an invalid session token is reported as an expired session; a request with `?error=` no longer cancels the sign-in; the busy state is always released.
- **Images:** decoding is limited to 8192 px, three images per pass, a 256 MB cache and 192 px thumbnails.
- **MCP:** designs without `next_id` are no longer corrupted and added elements never copy another element's `unity_name`.
- **Command line:** wrong usage exits with code 2 and prints to the console when started from a terminal.
- Files are written atomically with retries (antivirus / OneDrive locks); the built-in pack never overwrites a different file of the same name.

### Security
- Plugins are no longer loaded from the working directory; only the ones next to the executable and in the data folder.
- Manual JSON export no longer writes absolute paths; the reserved name `COM¹` is rejected.
- Server (migration 0016): profile dates and terms acceptance are stamped by the server; reports need an aged account and are limited to 10 per day; three young accounts can no longer hide an item; suspending an account hides its items; deleting an account no longer clears strikes or bans (hashed identity only, see [docs/PRIVACY.md](docs/PRIVACY.md)); copyright claims require accepted terms.

## [1.6.0] - 2026-11-19

More to build with, safer work, and clear rules for the community.

### Added
- **Built-in content pack** (Images tab): 108 ready-to-use images that ship inside the app, no download — 10 backgrounds, 8 frames and 8 buttons (nine-slice, ready to stretch), 27 icons and 55 pixel-art pieces (hearts, coins, tiles, buttons, panels). One click adds the image to the design; pixel art keeps crisp scaling and the right pixels-per-unit. See [docs/CONTENT.md](docs/CONTENT.md).
- **Two new templates** (15 in total), including a pixel-art RPG HUD.
- **Autosave and crash recovery:** every 60 seconds (when something changed) the design is saved to a recovery file; after a crash or power loss the app offers to restore it. Switch it off in the Accessibility window. Closing with unsaved changes keeps the recovery file.
- **Undo has a budget** (200 steps, 64 MB) so huge designs cannot exhaust memory; the oldest steps are dropped and the status bar says so once.
- **Review quick fixes:** a «Fix» button per problem and «Fix all safe issues» (text contrast, size, off-page elements, duplicate names…), each one an undo step; portrait problems are fixed as portrait overrides.
- **Community:** 14 new plugins (palette export, localization sheet, accessibility report, design spec…) and 18 free fonts; offline mode shows the last known list; thumbnails are cached; clear messages for offline, timeouts and expired sessions; read requests retry with backoff.
- **Terms and copyright:** creating a community profile now asks you to accept the Terms of Use and Community Guidelines; uploads declare a license, an optional source link and that you have the rights to share the file; items can be reported for copyright and creators can export their data. Texts: [docs/TERMS.md](docs/TERMS.md), [docs/COMMUNITY_GUIDELINES.md](docs/COMMUNITY_GUIDELINES.md), [docs/COPYRIGHT.md](docs/COPYRIGHT.md), [docs/PRIVACY.md](docs/PRIVACY.md).
- **Tutorials** (beginner and pro, all 10 languages) cover the content pack, vertical layouts, nine-slice, importing from Unity, recovery, review fixes and the community.

### Security
- The updater requires exactly one executable with a valid PE header and version resource before replacing anything.
- Recovery files cannot point at other files; community catalog cache is revalidated and bound to the server; undo memory is measured fully; plugin exporters neutralize spreadsheet formulas, comment and Markdown injection; the review no longer offers to remove images it cannot verify; links shown in community cards are strict http(s) and show the full host.
- Server: a user can no longer learn whether someone else is suspended or banned; hidden items edited while under a copyright claim are re-reviewed before coming back; copyright claims require an aged account with accepted terms and are rate-limited per creator; claimant contact details are masked for read-only moderation tokens.

## [1.5.1] - 2026-11-19

### Fixed
- The Portrait view now shows elements without a portrait override the way Unity will: they keep their landscape anchors and offsets and follow them when the page becomes portrait (a full-page background fills the portrait page, right-anchored elements stay at the right edge). Editing in portrait still creates an override only for the element you change.

## [1.5.0] - 2026-11-19

Bringing existing Unity interfaces in, and exporting them the way a real game needs. Also includes the 1.4.2 security fixes below.

### Security
- **Scripts and plugins:** `print`, `message` and plugin `log` output is capped (200 messages / 64 KB) and stops the script when exceeded; plugin scripts have lower limits (texts 64 KB, lists and maps 10,000 items, nested data counts) so a script can no longer exhaust memory with printing, nested copies or giant strings; the status bar text of a plugin command is bounded.
- **Plugins:** an exporter's `extension` must be one of `txt`, `csv`, `json`, `xml`, `md`, `cs`, `uxml`, `uss`, `tsv` (also for plugins on disk, and the Save dialog sanitizes it). Community plugin packages: every `.json` template or design-like file is validated even when it is also listed as a command script, file names that differ only in capitals are rejected, installs are atomic (temporary folder, then rename) and folder names can no longer collide (`community-<name>-<hash>`).
- **Plugin commands and community downloads are untrusted:** the design a plugin command returns is checked (new control characters, external links, absolute/UNC/drive image paths and `..` are rejected), and community templates and plugin templates are loaded as untrusted sources.
- **Sign-in:** the OAuth flow sends a random `state`, ignores callbacks that are not the answer to that login (a stray request no longer cancels the login), keeps working while connections are idle, and keeps PKCE.
- **Terminal output:** text from the server printed by the command line (`--community-review list`, tokens, errors...) has control characters stripped. Names, titles and plugin names with invisible or direction-changing characters (zero-width, left-to-right/right-to-left marks, BOM...) are rejected.
- **MCP server:** `null`, non-object messages and batches containing them return JSON-RPC errors instead of crashing (plus `unhandledRejection` handling); `add_element` and `duplicate_element` validate types and ranges like `modify_element`; `create_design` validates the title before creating anything; `review_design`, `screenshot` and `create_design` return an error when the app times out; `export_unity` resolves the project path first and refuses UNC paths; UNC image paths are rejected; `tools/call` without an id is refused; `protocolVersion` is negotiated and `serverInfo.version` is the app's version.
- **Windows build:** control-flow guard, CET shadow-stack compatibility and an application manifest (per-monitor-v2 DPI, long paths, Windows 10/11, no elevation).

### Changed
- `publicar.sh` checks the version, the changelog and the repository state, builds the package from `git ls-files`, writes forward-slash zip entries, refuses an executable that contains build-machine paths, adds `THIRD_PARTY_LICENSES.txt`, can be re-run after a failure and has a `--dry-run` mode. `Cargo.toml` now has `license`, `repository` and `description`.
- `docs/COMMUNITY.md` uses the current English names for functions, tables and flags.

### Added
- **Import from Unity** (File › Import from Unity…, or `--import-unity <file.prefab>` and `--import-unity-project <dir> --out <dir>`): turns uGUI prefabs and Lienzo UI exported designs into editable designs, keeping the GameObject names, anchors, layout groups, sprites (including sub-sprites), 9-slice borders and pixels per unit. See [docs/UNITY_IMPORT.md](docs/UNITY_IMPORT.md).
- **Documented file format** ([docs/FORMAT.md](docs/FORMAT.md) and a JSON schema) and `--validate <file>`. Files that lack optional fields such as `next_id` or `canvas_match` now load.
- **Portrait layout:** a second layout per design (Landscape / Portrait toggle). Edits made in portrait are stored as overrides; the export adds a `LienzoOrientationLayout` component that switches at runtime. The review also checks the portrait layout.
- **Sprites:** 9-slice borders, pixels per unit, sub-sprite, image mode and preserve aspect per image, drawn as in Unity on the canvas. Existing Unity sprites are referenced (`unity:Assets/...`), never copied or reset.
- **Unity name** per element: the exact GameObject name, independent of the editor label. Generated children are now `__border`, `__text`…, so they cannot collide with yours.
- **Canvas options:** render mode, sort order, safe area (`LienzoSafeArea`) and "embed" (no own Canvas) for overlays; a background with alpha 0 exports no background image.
- **Unity export options:** scripts folder, assembly (scripts are placed next to the asmdef you name), choose which outputs are generated (prefab, UI Toolkit, IMGUI, View scripts; IMGUI is off for new designs).
- **Fonts:** use the TMP font assets of your project by name, with fallback fonts; the review warns when a font lacks characters such as « » —.
- Generated View scripts bind elements through serialized references, so renaming elements no longer breaks your code.
- First export: prefabs are built automatically once the new scripts compile (for CI/batchmode: `-executeMethod EditorGui.EditorGuiImporter.ProcessPendingNow`).
- Re-exporting an unchanged design no longer touches any file, so Unity does not reimport or recompile anything. Two images that share a texture but ask for different pixels per unit now produce a warning.

## [1.4.2] - 2026-11-19

Security and stability release.

### Security
- Community templates can no longer smuggle code into the Unity scripts that Lienzo UI generates: Unicode line separators and control characters are escaped or rejected everywhere (names, texts, click scripts, titles).
- Generated `*View.cs` examples no longer break with unusual element names, and a re-export no longer creates a duplicate `*View` class when you moved the file.
- Click scripts and plugins run in a stricter sandbox: no imports, limits on memory and a time limit, so a script can no longer freeze the app or exhaust memory.
- Installing a community plugin always writes the validated manifest, validates the templates it ships, and rejects Windows alternate data streams, reserved device names and network paths.
- The published executable no longer contains build-machine paths.

### Fixed
- Undo after opening another project no longer brings back the previous design (and Save no longer overwrites the new one). Undo and Redo do nothing while Test mode is active.
- Files saved with a UTF-8 byte order mark (for example by PowerShell) open normally.
- High contrast with a light theme is readable.

## [1.4.1] - 2026-11-19

Small polish after 1.4.0.

### Fixed
- Spanish-style «guillemets» in English texts (tutorial and the comments of the generated Unity scripts) are now plain curly quotes.
- Old devlog and page images that pointed to the renamed `docs/images/` folder were repaired.

## [1.4.0] - 2026-11-19

English-first release: names, formats, server and documentation are in English; everything you already have keeps working.

### Changed
- **Everything is English-first.** Code, command-line flags, MCP tools and parameters, plugin manifests and Rhai function names, the `designs/` folder, sample designs, the Unity package (class, menu, sample, sprite and file names) and the documentation now use English names. Spanish stays available as a language of the interface, the tutorials and the written guides.
  - Command line: `--open`, `--save`, `--export`, `--template`, `--templates`, `--review`, `--language`, `--scale`, `--theme`, `--tab`, `--high-contrast`, `--no-tutorial`, `--test`, `--pro`…
  - MCP tools: `lienzo_info`, `list_templates`, `create_design`, `adjust_design`, `review_design`, `list_designs`, `read_design`, `modify_element`, `add_element`, `duplicate_element`, `delete_element`, `screenshot`, `export_unity`; parameters `file`, `template`, `title`, `background`, `element`, `changes`, `type`, `name`, `parent`, `text`, `new_name`, `unity_project`. Review lines use `[ERROR]` / `[WARNING]`. Screenshots go to `designs/screenshots/`.
  - Designs folder: `designs/` (was `disenos/`), environment variable `LIENZO_DESIGNS`; sample designs `settings`, `dialog`, `inventory`, `main_menu`, `shop`, `hud`, `hud_pixel` and images in `designs/pixel/` (`shield`, `sword`, `coin`, `potion`).
  - Plugins: `plugin.json` keys `name`, `author`, `description`, `commands`, `exporters`, `templates`; functions `run(design)` and `export_text(design)`; example plugins `snap-to-grid`, `text-to-csv`, `extra-templates`. Test-mode scripts: `show`, `hide`, `toggle`, `set_text`, `read_text`, `set_color`, `set_text_color`, `move_by`, `set_position`, `rotate`, `set_value`, `read_value`, `set_opacity`, `message` and `me`.
  - Unity package: `unity-package/build.py`, `store_images.py` and `source/`; window `Tools › Lienzo UI › Open Lienzo UI (app)`; samples and exported designs with English names, in sync with `designs/`.
  - Translation template: copy `assets/i18n/es.tsv` (the keys are the English texts).
  - Docs renamed (English names): `docs/MODERATION.md`, `docs/COMMUNITY.md`, `docs/EXTENDING.md`, `docs/TUTORIAL_BEGINNERS.es.md`, `docs/TUTORIAL_PROS.es.md`, `docs/RELEASE_NOTES_*.md` and `docs/images/` (screenshots renamed too). The old Spanish-named pages stay as one-line stubs that link to the new ones.

### Added
- The interface texts of all 10 languages are translated again against the new English source (266 new texts per language).
- Community server: English tables, functions and wire format (v2). App versions 1.0 - 1.3.3 keep working through a compatibility layer on the server.

### Compatibility
Nothing you already have stops working. The old Spanish command-line flags (`--abrir`, `--exportar`, `--guardar`, `--plantilla`, `--revisar`, `--comunidad-*`…), the old MCP tool names (`crear_diseno`, `captura`…, as hidden aliases) and parameter names (`archivo`, `elemento`, `cambios`…), the `LIENZO_DISENOS` variable and an existing `disenos/` folder, plugin manifests with Spanish keys and scripts with `ejecutar`/`exportar` or the Spanish test-mode functions (`mostrar`, `yo`…), and tutorial JSON files with Spanish keys are all still accepted. In the Unity package, renamed files keep the GUIDs of their old paths and the old `LienzoUIVentana` type remains as an `[Obsolete]` shim. See "Legacy names" in [docs/MCP.md](docs/MCP.md) and [docs/PLUGINS.md](docs/PLUGINS.md).

## [1.3.3] - 2026-11-18

Bug fixes: canvas, test mode, plugins and damaged files.

### Fixed
- Test mode: `mover`, `posicion` and `girar` also move the element's children; `valor` on a dropdown picks the option (before, it was limited to 0–1); `leer_texto` and `leer_valor` warn if the element does not exist; infinite numbers no longer leave broken coordinates.
- Double-clicking an element inside a Container no longer returns the selection to the Container on release.
- Alt+click without dragging no longer leaves a copy on top.
- Pasting (Ctrl+V) a Container or panel puts it next to itself instead of inside itself.
- Group and ungroup respect locked elements; ungrouping nested containers no longer leaves the selection holding deleted elements.
- Moving several elements forward or backward in a row with Ctrl+] / Ctrl+[ is no longer cancelled out, and "To back" keeps their order.
- Adding a component keeps its rotation and name (the "Combo" arrived straight and "Pill button" turned into "Button 12").
- Scaling a selection that includes locked elements no longer distorts the rest.
- Dropdown options can be typed with Enter in the inspector.
- Opening a project while editing a text no longer leaves the edit open over the new design.
- Plugins: a path like `\carpeta\script.rhai` can no longer escape the plugin folder on Windows.
- Uploading a font with the same file name as another no longer makes the old one get used after restarting.
- Damaged or third-party files: absurd font sizes, negative borders and radii, out-of-range opacity, infinite numbers, zero-size pages and control characters (which broke the exported UXML) are fixed.
- A design titled "CON", "NUL", "COM1"… is exported with a file name that is valid on Windows.

## [1.3.2] - 2026-11-18

Chinese, Japanese and Korean: the app now speaks ten languages.

### Added
- **Simplified Chinese, Japanese and Korean** in the interface, the built-in tutorial and the tutorials in `docs/` (10 languages in total). The app uses the fonts the system already provides (Microsoft YaHei, Yu Gothic, Malgun Gothic; on macOS and Linux, PingFang, Hiragino, Apple SD Gothic Neo or Noto Sans CJK) and only loads them when one of these languages is chosen; if it finds none, Accessibility warns about it.
- Written tutorials in `docs/` (beginners and pros) in Portuguese, French, German, Italian and Russian, with a line for switching language in each one.

## [1.3.1] - 2026-11-18

The interface and the tutorial, in seven languages.

### Added
- **5 new interface languages:** Portuguese, French, German, Italian and Russian (Accessibility › Language). The built-in tutorial is also translated into all five.
- English tutorials in `docs/` (`TUTORIAL_BEGINNERS.md` and `TUTORIAL_PROS.md`), and tutorials up to date with 1.3.
- `cargo test` validates every language: keys exist, no duplicates, `{}` placeholders and `\n` line breaks preserved, and at least 95% translated.

### Fixed
- Page sizes, test-mode screens, the shortcut list, the titles "UI Controls", "Containers and Layout Groups" and "Shapes", the element type, the default font and the inspector's component titles are now translated.
- Long thumbnail labels are shortened with "…" instead of overlapping the next one; the full name appears on hover.

## [1.3.0] - 2026-11-18

Seven new templates, ready-made components and styles, the **Review design** tool and fixes.

### Added
- **7 new templates:** Pause menu, Game over, Level select, Loading screen, Character dialogue, Leaderboard and Character select (13 in total). "Blank" is still number 5 and is shown last.
- **Review design** (**Review** button in the header, `--revisar` on the command line and `revisar_diseno` in the MCP): warns about text that is too small, low contrast (WCAG), controls too small to tap, elements outside the page, duplicate names that confuse `GameObject.Find`, and missing images. Clicking a problem selects the element.
- **Elements › Ready-made components:** pill button, outline button, close button, health and mana bars, card, translucent panel, badge and checkbox.
- **Text › For buttons and HUD:** timer, coins, damage, combo, level and dialogue subtitle.
- **Images:** 8 more gradients (Ocean, Desert, Neon, Ice, Volcano, Candy, Wood, Vignette).

### Fixed
- Templates applied to pages smaller than 1920×1080 (720p, 800×600, portrait) overflowed the page: they are now scaled to fit.
- Saving, saving as a template or exporting in test mode kept the changes made by the test clicks.
- Opening a project or a template in test mode and then leaving it brought back the previous design.
- **Distribute** moved locked elements.
- If an image was missing, the export left the Unity project half-written: this is now checked before anything is written.
- With the interface in English, element names, shapes, text styles, gradients and control types were still in Spanish. Search also matches by the translated name.
- More contrast on the orange and green buttons of the templates.

### Performance
- Template thumbnails are generated once (before, every frame) and library lists are no longer copied every frame.
- The visibility of elements when drawing the canvas is computed in a single pass (before, quadratic).

## [1.2.4] - 2026-11-17

English translation of buttons, tooltips and templates.

### Fixed
- With the interface in English, the tooltips of icon buttons (Undo, Redo, Duplicate, Delete, alignment…), the section titles (Interface templates, My templates, Text styles…), the Backward, Forward, To back, To front, Distribute, Group and Ungroup buttons, and the template names were still in Spanish. They are now translated.

## [1.2.3] - 2026-11-17

Fully English interface and limits in the MCP server.

### Fixed
- With the interface in English, the status bar and several inspector texts (hierarchy, Layout Group, "Parent") were still in Spanish. They are now translated.
- MCP server: an element named "3" no longer loses to the element with id 3 (the exact name takes priority).
- MCP server: size limits (name 120 characters, text 5000, lists of 200 elements). A design with 5 MB of text took 32 s to open.

## [1.2.2] - 2026-11-17

Robustness against malformed designs.

### Fixed
- A design with parents in a cycle (or an element that is its own parent) no longer freezes the app when selecting, deleting or duplicating.
- Exporting a design with negative or non-numeric width or height no longer closes the app.
- Duplicate ids and a `next_id` that is too low are fixed when the file is opened; non-numeric coordinates become 0.
- Very long titles are shortened to 64 characters in exported file and class names.

## [1.2.1] - 2026-11-17

Updater fix.

### Fixed
- After updating, **Restart now** relaunched the previous version: it now opens the new one.
- Release notes are shown as plain text in the update window.

## [1.2.0] - 2026-11-17

In-app updates.

### Added
- **In-app updates**: on startup, Lienzo UI checks the latest GitHub release (only `github.com`, sending no data) and, if there is a new version, the **Update to X.Y.Z** button appears in the header. It works the same whether you downloaded the app from GitHub or from itch.io. It downloads the zip, checks its SHA-256 fingerprint, replaces the `.exe` (the previous one stays as `.viejo` until the next launch) and offers to restart. If something cannot be verified, it opens the download page. You can turn off the startup check, skip a version or check manually from **File → Check for updates…**.

### Fixed
- MCP server: validates ranges (`w`, `h`, `font_size`, `opacity`…), empty or duplicate names when renaming, corrupt designs and reserved Windows file names.

## [1.1.1] - 2026-11-17

Automatic moderation and maximized startup.

### Added
- **Automatic moderation**: everything that is uploaded (profile pictures and banners too) is checked automatically; clean items are published and doubtful ones stay pending for a person. `reanalizar` re-runs the pending ones.
- The window starts **maximized**.
- Free **Unity package** (`LienzoUI-for-Unity`): importer, launcher window and 7 sample screens, submitted to the Asset Store.

## [1.1.0] - 2026-11-17

Community, creator profiles and themes.

### Added
- **Community**: a tab to browse, install, upload and report **plugins, images, fonts, templates, elements and themes**. Installs with one click after verifying the SHA-256 fingerprint and re-validating the file. Browsing does not need an account.
- **Accounts with GitHub or Google** (no passwords) and **creator profile**: photo, banner, bio, GitHub and social links (X, YouTube, itch.io, Twitch, Bluesky, Instagram). X-style profile editor; photos are cropped and reduced automatically and show up instantly while they are being reviewed. Profile button with your photo in the header.
- **Follow creators** and **hearts** (like GitHub's star), with a "Following" filter. Who follows whom is not public; only the totals.
- **Upload content** with an optional preview (enlarges with one click) and one SVG icon per type. Every upload goes through quarantine, format validation (data formats only), antivirus and text moderation; doubtful items wait for human review.
- **18+ filter** enforced on the server: only those who confirm they are over 18 can see it.
- **Themes**: **Themes** button to change colors, corners and font of the whole app. Five built-in themes (Dark canvas, Light canvas, Midnight, Sunset, Forest), custom themes that can be shared in the community.
- **Moderation web** (`web/moderacion`): panel to review pending items by category, with access for people (account) and for scripts (revocable tokens with scopes and expiry). The `--comunidad-revisar` command also approves profile photos and manages tokens.
- Own SVG icons instead of emojis; `Lienzo UI.exe` executable.
- Server in `supabase/` (schema with RLS, moderation functions) and the guides `docs/COMMUNITY.md` and `docs/MODERATION.md`.

### Changed
- Interface colors are read from the theme in use (before, they were constants).

### Security
- No passwords or emails in the app; session stored in the Windows Credential Manager; the app does not connect until you open the Community tab.

## [1.0.0] - 2026-11-16

First public release of **Lienzo UI** (formerly "Editor GUI").

### Added
- **Pixel art**: images without smoothing and whole pixels in the editor; Canvas Pixel Perfect and uncompressed Point sprites in Unity.
- **Plugins**: commands, exporters and templates with isolated Rhai scripts; Plugins tab and three sample plugins.
- **Accessibility**: interface in Spanish or English, size up to 200% (Ctrl+Alt+= / -), high contrast and reduced motion. Complete tutorial in English.
- Name, SVG icon and cover.
- Built-in tutorial for beginners (5 steps) and pros (9 steps): it opens the first time; when you finish it the editor opens; **Tutorial** button and F1 to reopen it.
- Command line: `--plantillas`, `--plantilla`, `--abrir`, `--guardar`, `--exportar` (no window), `--tutorial`, `--sin-tutorial`.
- MCP server (`mcp/lienzo-ui-mcp.mjs`) with 12 tools, queued calls and `mcp/probar-mcp.mjs` (32 checks).
- Documentation: tutorials, extension guide, MCP and contributing. MIT license.

### Tested
- The 5 templates and two designs created via MCP ("Blacksmith's shop" and "Pixel art HUD") exported to Unity 6000.3 (URP): uGUI, UI Toolkit and IMGUI prefabs without errors; pixel art mode leaves the Canvas as Pixel Perfect and the sprites as Point.

### Fixed (found while testing in Unity)
- Without the TMP Essential Resources, texts were left without a font and failed in RectMask2D: the importer now detects this, opens TMP Importer and regenerates the prefabs.
- Titles that wrapped in uGUI (wider TMP font): texts are shrunk until they fit.
- UI Toolkit grid with one column too few because of spacing.
