# Beginner tutorial

🌐 [English](TUTORIAL_BEGINNERS.md) · [Español](TUTORIAL_BEGINNERS.es.md) · [Português](TUTORIAL_BEGINNERS.pt.md) · [Français](TUTORIAL_BEGINNERS.fr.md) · [Deutsch](TUTORIAL_BEGINNERS.de.md) · [Italiano](TUTORIAL_BEGINNERS.it.md) · [Русский](TUTORIAL_BEGINNERS.ru.md) · [简体中文](TUTORIAL_BEGINNERS.zh.md) · [日本語](TUTORIAL_BEGINNERS.ja.md) · [한국어](TUTORIAL_BEGINNERS.ko.md)

Your first interface with Lienzo UI and your first export to Unity. No programming needed.

## 1. Install and open

1. Download `LienzoUI-windows.zip` from the GitHub releases or from itch.io.
2. Unzip it and open `lienzo-ui.exe`.
3. The first time, the **tutorial** opens (this same content, inside the app). When you finish it, or with «Skip and go to editor», the editor opens. To see it again: the **Tutorial** button in the top bar or **F1**.

To use the app in English: **Accessibility** button › **Language** › English.

![Tutorial inside the app](images/tutorial.png)

## 2. The screen

| Area | What is there |
|---|---|
| Top bar | File, Edit, View, Canvas, **Test**, design name, **Accessibility**, **Review**, **Themes**, **Tutorial**, **Save**, **Code…**, **Export to Unity** |
| Left bar | **Hierarchy** (layers), **Elements**, **Templates**, **Text**, **Images**, **Plugins**, **Community** |
| Center | The canvas: your game screen (1920 × 1080 by default) |
| Right | The **Inspector**: properties of the selection |

![Editor](images/editor.png)

## 3. Start from a template

In **Templates** pick one of the 15 layouts: Main menu, Game HUD, Dialog window, Settings, Inventory, Pause menu, Game over, Level select, Loading screen, Character dialogue, Leaderboard or Character select. Everything in it can be changed, and Ctrl+Z undoes the change. To start from scratch: «Blank». Two of them are in pixel art style: Pixel RPG HUD and Pixel main menu.

## 4. Edit

- Drag elements from **Elements** onto the canvas. **Ready-made components** has buttons, health and mana bars, cards, badges and inventory slots.
- **Text** has heading styles and HUD pieces: score, timer, coins, damage numbers, combo, level tag and subtitles.
- Click selects; drag moves; corners resize; the top handle rotates.
- Double-click a text to type.
- In the **Inspector** change colors, borders, shadows, fonts and anchors.

| Shortcut | Action |
|---|---|
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+D / Del | Duplicate / delete |
| Ctrl+G / Ctrl+Shift+G | Group / ungroup |
| Arrows (Shift) | Move 1 px (10 px) |
| Ctrl+S | Save |
| F5 | Test |
| Ctrl+E | Export to Unity |
| F1 | Tutorial |

## 5. Test

Press **Test** (F5): the interface becomes interactive and you can pick other screens (phone, 4:3, ultrawide) to see how it adapts. Esc leaves test mode, and the design goes back to how it was before the test.

## 6. Review

Press **Review** in the top bar. It warns about text too small to read, low contrast, buttons too small to tap, elements outside the page, repeated names and missing images. Click a warning to select that element and fix it.

## 7. Export to Unity

1. Press **Export to Unity** (Ctrl+E). The first time, choose your project folder (the one that contains `Assets`).
2. Go back to Unity: the design appears as a prefab in `Assets/EditorGUI/Prefabs`.
3. Drag it into the scene, or use the menu **Tools › Lienzo UI › Import design into scene…**.

Every time you export again, Unity updates the prefab by itself.

### Export to Unreal Engine or Godot

The same Export button (Ctrl+E) works with Unreal Engine and Godot: choose the project folder and Lienzo UI detects the engine.

• Unreal Engine 5.8: choose the folder with the .uproject. Lienzo UI writes the design to LienzoUI/ and installs the free UI Canvas plugin. When the Unreal editor opens, it creates a Widget Blueprint (WBP_…) in /Game/UICanvas/Widgets.
• Godot 4: choose the folder with project.godot. Lienzo UI writes a scene of Control nodes and its GDScript to res://lienzo_ui/. Open the .tscn or instance it in your game.
• Code… shows the Godot scene and script before exporting.

Guides: docs/UNREAL.md and docs/GODOT.md.

## Built-in images

The Images tab in the left bar includes ready-made art, no files needed:

- The chips at the top filter by Your images, Backgrounds, Frames, Buttons, Icons, Pixel art and Gradients. The search box finds items by name or tag.
- Click an item to add it, or drag it onto the canvas. Frames and buttons come with their 9-slice border, so they stretch without distorting the corners. Backgrounds go behind everything else.
- The picture is copied to your library the first time you use it, and it is exported to Unity with the design.
- With the pixel art sprites, tick “Pixel art” in the canvas Inspector (nothing selected) so they stay crisp.

## Vertical (portrait) screens

Phones are often held upright. Lienzo UI keeps a second layout for that, without touching the first one:

- Switch the view with the Landscape / Portrait buttons in the top bar.
- With nothing selected, open “Portrait layout” in the Inspector and press “Create portrait layout”. Elements start where they are in landscape.
- In Portrait view, whatever you move or resize changes only the portrait layout. Right-click an element › “Reset to landscape” to undo one change.
- The export carries both layouts: in Unity the prefab switches to the vertical one by itself when the screen is taller than it is wide.

Every template already comes with its own portrait layout: apply a template, then press Portrait to see it laid out for phones (1080 × 1920).

## Import from Unity

Already have an interface in Unity? Bring it into Lienzo UI:

- File › Import from Unity…
- Choose a uGUI prefab (.prefab) or a design that Lienzo UI exported before (Assets/EditorGUI/Designs/….json).
- It opens as a new, unsaved design: save it as a project to keep it.
- If something could not be converted exactly, a window lists the warnings, so nothing is lost silently.
- If it finds your Unity project folder, the images of the design are found automatically.

## Never lose your work

- Autosave: about every minute Lienzo UI saves a recovery copy. You can turn it off in Accessibility › Autosave.
- If the app closes unexpectedly, the next time it asks “Recover unsaved work…?”. Press Restore to get it back or Discard to drop it. Recovered work is not a saved file yet: press Ctrl+S to keep it.
- Ctrl+S still saves your project as usual.
- Undo (Ctrl+Z) remembers up to 200 steps (and a memory limit). If the oldest ones are dropped, the status bar says “History trimmed”.

## Community

The Community tab in the left bar is a shared catalog of plugins, images, fonts, templates, elements and themes:

- Browsing and installing needs no account: search and press Install.
- To upload, report or give hearts you sign in with GitHub or Google and choose a public name. No passwords: the app only keeps that name.
- When you create your profile you accept the rules: no malware, hate, plagiarism or unmarked 18+ content. The full text is in docs/TERMS.md and docs/COMMUNITY_GUIDELINES.md.
- 18+ content is hidden unless you sign in and turn on “Show 18+ content”.
- Everything shared is reviewed before it is published, and you can report anything that breaks the rules.

On fonts and plugins, press Preview to see sample text, or to read what a plugin does and its code, before installing; nothing is installed. Press Translate to read any description in your language. It uses a free online service, only when you press it, and “Show original” goes back.

## Next steps

- [Pro tutorial](TUTORIAL_PROS.md): what the export generates and where to put your logic.
- [MCP server](MCP.md): ask an AI for changes in plain language.

<!-- lienzo-ui:whats-new -->

## Export to Roblox and Fortnite

Press Export (Ctrl+E) and choose the project folder: the engine is detected.

- Roblox (a Rojo project or a folder with a place file): you get a .rbxmx ScreenGui to insert into StarterGui, your own View script and the pictures. Upload the pictures and write their ids in images.luau. The portrait layout is applied on tall screens.
- For translations, tick “Fit text to its box (Roblox)” in the canvas settings: longer texts shrink to fit.
- Fortnite (UEFN), experimental: Verse UI code that has not been compiled in UEFN yet.

Guides: docs/ROBLOX.md and docs/FORTNITE.md.

## RPG Maker MV, Visual Novel Maker, RPG in a Box

- RPG Maker MV: turn on the LienzoUI plugin in the Plugin Manager and use the plugin command “LienzoUI open Name” (menu) or “LienzoUI hud Name”. The events file connects controls to switches, variables and common events.
- Visual Novel Maker: close the project before exporting; then edit any script and save so the editor rebuilds the game. Show it from a Script command with LienzoUI.open("Name").
- RPG in a Box: the design becomes a widget; show it with show_widget("name"). Buttons use the theme of your game.

Keep a copy of your project. Guides: docs/RPGMAKER.md, docs/VNMAKER.md and docs/RPGINABOX.md.

## Photopea, PhotoCraft and ForgeGUI

- PSD out: “Image…” and choose PSD. Each element is a layer and the hierarchy becomes groups; texts are saved as pixels.
- PSD in: File › Import PSD…. Each layer becomes a picture element, groups are kept.
- Art packs: in Images, “Import pack (ZIP)…” or “Import folder…” bring in everything a ForgeGUI export (or any icon pack) holds.

Guides: docs/PSD_AND_TOOLS.md and docs/FORGEGUI.md.

## Editing tools

- Copy style / paste style: Ctrl+Alt+C and Ctrl+Alt+V.
- Eyedropper: press I and click a colour; with Shift it goes to the border.
- History: Ctrl+H lists your steps; click one to jump to it.
- Adjust picture…: brightness, contrast, saturation, hue, flip, rotate and trim. Your original picture stays in the library.
- Image… (Ctrl+Alt+E): save the design as PNG, JPEG, WebP, BMP, PDF or PSD.

## Work with AI assistants

Lienzo UI includes an MCP server (the mcp folder) for Claude, Cursor, VS Code and other assistants. They can create designs from templates, edit elements, review them, take screenshots and export to any engine.

- Extra tools bring in image packs and PSD files, save PSD files and write Roblox picture ids.
- Exports write straight into the project: ask for a dry run first and read the list.

Guide: docs/MCP.md.

## Your AI assistant, inside Lienzo UI

Lienzo UI includes an MCP server: a small program that lets an assistant such as Claude, Cursor, VS Code or Windsurf work on your designs with you.

It can create designs from templates, change elements, review them, take screenshots and export to any engine.

You only need Node.js 18 or newer. The next pages connect it step by step; each one has a button to copy what you need.

## Step 1: connect Claude Code

Open a terminal, paste the command below and press Enter. It registers the server under the name “lienzo-ui”.

Then start Claude Code and type /mcp to check that it is connected.

```powershell
claude mcp add lienzo-ui -- node "PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"
```

## Step 2: or connect another app

Claude Desktop, Cursor and Windsurf use a JSON settings file (claude_desktop_config.json, .cursor/mcp.json…). Add the block below, save and restart the app.

VS Code uses .vscode/mcp.json with “servers” instead of “mcpServers” and "type": "stdio".

```json
{ "mcpServers": { "lienzo-ui": { "command": "node", "args": ["PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"] } } }
```

## Step 3: your first design

Copy this request and paste it into the chat of your assistant:

> Call lienzo_info, then create a design called Shop from a template, with a title, three item cards and a Buy button. Show me a screenshot.

Designs are saved in the server's designs folder; open them in Lienzo UI with File › Open.

## Step 4: refine and review

Ask for changes in your own words. For example:

> Make the Buy button bigger and green, then run review_design on Shop and fix every problem it reports.

The review checks small text, low contrast, small touch targets, elements outside the page and missing images.

## Step 5: export safely

Exporting writes straight into your game project: the only confirmation is the one your assistant asks for. Always start with a dry run:

> Export Shop to my project at C:\Games\MyGame with dry_run true, show me the list of files and wait for my OK before exporting.

Use version control on your project so any export can be undone.

## Step 6: art, PSD and Roblox

The server also brings in art and files:

> Import the pictures of C:\Downloads\icons.zip and use the coin icon in Shop.

> Create a design from C:\Art\menu.psd.

> Save Shop as a PSD.

> Write these Roblox asset ids into the exported Shop design and export again.

All the tools and their parameters are in docs/MCP.md.
