# Minecraft inventories

Lienzo UI designs inventory interfaces for **Minecraft Java 1.20.1 on Paper** (vanilla client) and exports them to a server folder. The format (`DUI-IR` v1, provisional name) is plain JSON; a runtime plugin reads it and opens the interface. The editor and the runtime share only that format.

```
Lienzo UI  ->  <id>.dui.json  +  resource pack  ->  runtime on the server  ->  player
```

## Start

Menu **Minecraft** turns the profile on: pick a chest of 1 to 6 rows or any of the other screens (barrel, shulker box, ender chest, dispenser, dropper, hopper, crafting table, anvil, grindstone, loom, cartography table, stonecutter, smithing table, furnaces, brewing stand, enchanting table). The canvas is in **game pixels** (a chest is 176 wide, a slot is 16 × 16) and shows the cells of the screen and the player's inventory as a guide. *Insert shop example* adds a small working shop.

## What you can place

| | |
|---|---|
| **Components** | *Item* (material, name, lore, amount, glint, model), *Inventory slot* (slot, type, item, action), *Glyph* (your picture as a character). |
| **Pieces** | Ready-made vanilla look: buttons, title, label, shadowed text, hint, panel, well, progress bar (with its own value), divider, tick box and card, with raised or sunken relief. |
| **Layout containers** | *MC row*, *column*, *grid* and *two columns* place their children themselves. |
| **Anything else** | Panels, shapes, pictures, buttons and texts are baked into **one background picture**: the title of the inventory draws it, and it may reach outside the container. Stacking order is respected: the cells sit just before the first Item or slot. |

A resource pack cannot make a drawn button clickable: a click is always a slot with an **action**, a name such as `shop.buy:sword` that a plugin registered. Documents never carry code.

## Pages

Tabs above the canvas hold several pages in one design. Each page has its own elements, screen and title. Right click a tab to rename, duplicate, move, delete or **copy the action that opens it**; paste it in the *Action* of a slot (`dui.open:<id>`). The export writes one interface per page: the first is `<design>` and the others `<design>_<page>`.

## Try it, Code and textures

- **Try it (F5):** the container over a dimmed world. Hover a slot for the tooltip of its item; click a slot with an action to see what the server would run, and `dui.open` goes to that page.
- **World behind the container:** shows the world behind the design in the normal editor too. It is a setting of the design (`targets.minecraft.world`, saved with the file), so it comes back when you reopen it.
- **Code view (HTML and CSS):** the page as boxes in game pixels. Edit it and press *Apply to design*: position, size, colours, border, text, and the `data-*` of slots and items are read back; a box without `data-id` is new, a deleted box deletes its element. `.class { ... }` rules of the `<style>` block apply under each box's own style. What cannot be applied is reported.
- **Item textures:** Minecraft's pictures belong to Mojang and Lienzo UI does not include or share them. *Minecraft > Item textures…* loads, by hand, the item and block textures of the game version you choose from **your own copy** (a client `.jar`; also `--minecraft-textures <version|jar>`). They stay in a folder of your computer, never go into a design, an export or a resource pack, and can be removed. With them the editor shows item pictures (blocks as cubes; chests, shulker boxes, heads, beds, banners and shields from their model sheets) and the material field gets a searchable list.

## Dialogs

*Minecraft > Dialog* designs the native dialog screens of **Minecraft 1.21.6+**, opened on the server by the plugin [Dialog Engine](https://resourcepack.ai/docs/dialog-engine). The pieces are text, item, text input, options, toggle, slider and button. A dialog has no free positions: **the order of the layers is the order on screen**, and the editor arranges it. *Dialog settings* holds the title, namespace, id, command, button columns and confirmation, and shows what the checks find.

- **Try it (F5):** change the inputs and press a button to read what the server would run, with `{key}` and `{key.label}` filled in. Nothing is executed.
- **Export:** to the server folder, `plugins/DialogEngine/dialogs/<namespace>/<id>.yml`. A file that Lienzo UI did not write is never replaced.
- **From an AI:** `minecraft_dialog` creates a design from a JSON model or reads it back with its problems and YAML (also `--minecraft-dialog <show|model.json>`). A model with fields the editor cannot keep (`if`, `lists`, `defaults`...) is refused.
- **Options:** conditions (`if`) on any piece, checks of text inputs (`required`, `min-length`, `pattern`, `error`), text areas (`lines`), player heads, custom item models, `escape` and `pause`. Try it applies `required` and `min-length`; it does not evaluate `if` or `pattern`. Lists (`for-each`), `args` and `defaults` are not supported.
- **Drawn dialogs (experimental):** turn on *Drawn dialog* in the dialog settings to use your own pictures (`Dialog picture` piece, up to 1024 px and 512 KB; 300 px wide fits the sheet). Only text, pictures and buttons with one action; no inputs, items, conditions or button permissions. The file goes to `plugins/DialogEngine/drawn/<namespace>/<id>/dialog.yml`; run `/de reload`. **Dialog Engine sends that file, pictures included, to its web editor (resourcepack.ai) to draw it**, builds a resource pack, and by default uploads the pack to its host (see its `config.yml`). Players must reconnect to get a new pack. There is no official format, so a newer Dialog Engine may change it. The preview only approximates the drawn look.
- **Limits:** the preview follows the layout of the client, and uses its font once you load the textures of your game (the font is only drawn on screen, never exported); MiniMessage colours are shown and other tags are hidden; item pictures need the textures loaded by hand; one design is one dialog (no pages).

## From an AI (MCP)

The MCP server (see [MCP.md](MCP.md)) has tools for Minecraft designs. `minecraft_settings` reads and changes the settings of the menu Minecraft (the *World behind the container* checkbox). `minecraft_pages` lists, adds, duplicates, moves, removes, renames and switches pages and gives the `dui.open:<id>` action that opens each one. `minecraft_screenshot` takes a picture of the design in a chosen view (the world behind the container, the code window, Try it with the tooltip of a slot, a page, a selected element) so an assistant can check the result without driving the mouse. Item textures are never loaded by a tool: that is always done by hand in the editor.

## Export

*Export to the game project* with the server folder (it has `server.properties`) writes `plugins/DalytriaUI/interfaces/<id>.dui.json` and, when the design needs one, a reproducible resource pack (`resourcepacks/<id>.zip`). Same design, same bytes. `--export <server> --engine minecraft` does it from the command line (`--dry-run` lists the files). The review checks rows, slots, actions and components before writing; an interactive slot without an action is a warning.

## How the background is drawn

The background is a font glyph written at the start of the inventory title (the title is not clipped). A glyph texture cannot be larger than 256 × 256, so the picture is cut into tiles, each with its own `ascent`, and negative spaces move the cursor. The title origin depends on the screen (8 on a chest, 60 on an anvil); furnaces and brewing stands centre it, which is computed with the width of the vanilla font (ASCII only).

## Limits

- Inventories: the `minecraft.inventory` profile (chest and the other container screens), Paper 1.20.1. Dialogs have their own section above.
- Paper 1.20.1 does not show items in the grindstone, loom, stonecutter, cartography table and enchanting table; the background, title and actions still work.
- Items the game draws only from a model and whose sheet is not loaded (dragon heads, conduits, decorated pots...) show their name. Chests, shulker boxes, heads, beds (seen from above), banners (tinted with the dye) and shields are drawn from their entity sheets.
- The code view reads only the styles it writes plus the usual CSS for colours, borders and text; other selectors, `@media` and units other than `px` are reported and ignored.
- A slot answers the left click, the right click and shift + left click (each with its own action) and can play a sound; the runtime ignores every other click (number keys, drop, double click). Hover and pressed states do not exist in a vanilla inventory (the server never learns that the pointer is over a slot), so they are not part of DUI-IR.
- The extra clicks and the sound are optional fields of DUI-IR v1 (`action_right`, `action_shift`, `sound`) and the capabilities `click_right`, `click_shift` and `sound`: an older runtime refuses such a design with a clear message instead of ignoring them.
