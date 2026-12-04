# lienzo-ui-mcp

MCP server for [Lienzo UI](https://github.com/deritu-kutsut/lienzo-ui) (interface editor that exports to Unity, Unreal Engine, Godot, Roblox, RPG Maker MV, Visual Novel Maker, RPG in a Box and Fortnite). No dependencies, Node 18+.

It needs the Lienzo UI app: download it from https://deritu.itch.io/lienzo-ui and point `LIENZO_UI` to the executable.

```json
{ "mcpServers": { "lienzo-ui": { "command": "npx", "args": ["-y", "lienzo-ui-mcp"], "env": { "LIENZO_UI": "C:/path/to/lienzo-ui.exe" } } } }
```

**Safety:** `export_project` (and the older `export_unity`) writes straight into the game project, with no prompt in the editor: `Assets/EditorGUI` in Unity, `LienzoUI/` and `Plugins/UICanvas` in Unreal Engine, `lienzo_ui/` in Godot. It refuses network paths and never overwrites your own scripts. Call it with `dry_run: true` first to list what it would write. Full docs: https://github.com/deritu-kutsut/lienzo-ui/blob/main/docs/MCP.md
