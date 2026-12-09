#!/usr/bin/env node
// Lienzo UI — MCP (Model Context Protocol) server with no dependencies. Requires Node 18+.
// stdio transport (JSON-RPC 2.0, one message per line).
//
// Lets any MCP-compatible AI (Claude, Cursor, VS Code, Windsurf, etc.) create and
// edit Lienzo UI designs, export them to a Unity project and take screenshots.
// Setup: docs/MCP.md
//
// Security: designs are only read and written inside the designs folder
// (LIENZO_DESIGNS, default <repo>/designs); export only writes to
// <Unity project>/Assets/EditorGUI (done by Lienzo UI itself).
//
// Legacy names: the old Spanish tool names (info_lienzo, crear_diseno, captura…) and parameter names
// (archivo, elemento, cambios…) still work as hidden aliases; they are not listed in tools/list.
// The old LIENZO_DISENOS variable and an existing <repo>/disenos folder are still honored.

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
/** True when running from the npm package (script at the package root, not in a repository's or release's mcp/ folder): ROOT is then
 *  node_modules, so nothing is looked up or written there (an update would wipe it and another package could plant files in it). */
const FROM_NPM = path.basename(path.dirname(fileURLToPath(import.meta.url))) !== "mcp";
/** Version of the server = version of the app: Cargo.toml in the repository, or mcp/package.json inside the release package. */
function readVersion() {
  const here = path.dirname(fileURLToPath(import.meta.url));
  try {
    const m = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8").match(/^\s*version\s*=\s*"([^"]+)"/m);
    if (m) return m[1];
  } catch { /* not in the repository */ }
  try {
    const v = JSON.parse(fs.readFileSync(path.join(here, "package.json"), "utf8")).version;
    if (typeof v === "string" && v) return v;
  } catch { /* no package metadata */ }
  return "unknown";
}
const VERSION = readVersion();
/** Protocol versions this server understands, newest first (initialize answers with the client's when it is one of them). */
const PROTOCOL_VERSIONS = ["2025-06-18", "2025-03-26", "2024-11-05"];
const isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
/** Designs folder: LIENZO_DESIGNS, else the legacy LIENZO_DISENOS, else <repo>/designs (or an old <repo>/disenos if that is what exists); from the npm package, ~/LienzoUI/designs. */
function designsFolder() {
  const env = process.env.LIENZO_DESIGNS || process.env.LIENZO_DISENOS;
  if (env) return path.resolve(env);
  if (FROM_NPM) return path.join(os.homedir(), "LienzoUI", "designs");
  const fresh = path.join(ROOT, "designs"), legacy = path.join(ROOT, "disenos");
  return fs.existsSync(fresh) || !fs.existsSync(legacy) ? fresh : legacy;
}
const ENGINES = ["unity", "unreal", "godot", "roblox", "fortnite", "rpgmaker", "vnmaker", "rpginabox", "minecraft"];
const DESIGNS = designsFolder();
const EXT = ".editorgui.json";
const TYPES = ["Panel", "Ellipse", "Image", "Text", "Button", "Toggle", "Slider", "InputField", "Dropdown", "ScrollView", "Empty"];

const EDITABLE_FIELDS = {
  name: "string", text: "string", x: "number", y: "number", w: "number", h: "number", rot: "number",
  fill: "color", stroke: "color", text_color: "color", stroke_w: "number", radius: "number", opacity: "number",
  font_size: "number", bold: "boolean", italic: "boolean", underline: "boolean", visible: "boolean",
  value: "number", on_click: "string", options: "strings", interactable: "boolean", image: "image",
};

// Old Spanish names, kept working as hidden aliases (not listed in tools/list).
const LEGACY_TOOLS = {
  info_lienzo: "lienzo_info", listar_plantillas: "list_templates", crear_diseno: "create_design", ajustar_diseno: "adjust_design",
  revisar_diseno: "review_design", listar_disenos: "list_designs", leer_diseno: "read_design", modificar_elemento: "modify_element",
  agregar_elemento: "add_element", duplicar_elemento: "duplicate_element", eliminar_elemento: "delete_element",
  captura: "screenshot", exportar_unity: "export_unity",
};
const LEGACY_PARAMS = {
  archivo: "file", plantilla: "template", titulo: "title", fondo: "background", elemento: "element", cambios: "changes",
  tipo: "type", nombre: "name", padre: "parent", texto: "text", nuevo_nombre: "new_name", proyecto_unity: "unity_project",
};
/** Renames old Spanish parameters to the English ones (the English name wins if both are given). */
function normalizeArgs(args) {
  if (args === undefined || args === null) args = {};
  if (!isObject(args)) throw new Error("'arguments' must be an object.");
  const out = Object.create(null);
  for (const [k, v] of Object.entries(args || {})) {
    const key = Object.hasOwn(LEGACY_PARAMS, k) ? LEGACY_PARAMS[k] : k;
    if (key !== k && Object.hasOwn(args, key)) continue;
    out[key] = v;
  }
  return out;
}


// ---------- utilities ----------

function appBinary() {
  const exe = process.platform === "win32" ? "lienzo-ui.exe" : "lienzo-ui";
  const candidates = FROM_NPM
    ? [process.env.LIENZO_UI].filter(Boolean)
    : [process.env.LIENZO_UI, path.join(ROOT, "lienzo-ui.exe"), path.join(ROOT, "target", "release", exe), path.join(ROOT, "target", "debug", exe)].filter(Boolean);
  const found = candidates.find((c) => fs.existsSync(c));
  if (!found) throw new Error("lienzo-ui not found. Build it with \"cargo build --release\" or set LIENZO_UI to the path of the executable (download it from https://deritu.itch.io/lienzo-ui).");
  return found;
}

/** Runs the app headless. `timedOut` is true when it was killed for taking too long (callers must treat that as an error).
 *  LIENZO_UI may be a .js/.mjs script (run with this Node): used by the tests with a fake app. LIENZO_TIMEOUT_MS shortens the timeout. */
function runApp(args, timeoutMs = 120_000) {
  return new Promise((resolve) => {
    const override = Number(process.env.LIENZO_TIMEOUT_MS);
    if (Number.isFinite(override) && override > 0) timeoutMs = override;
    let bin;
    try { bin = appBinary(); } catch (e) { return resolve({ code: -1, out: "", err: e.message, timedOut: false }); }
    const script = /\.m?js$/i.test(bin);
    const p = spawn(script ? process.execPath : bin, script ? [bin, ...args] : args, { cwd: ROOT, windowsHide: true });
    let out = "", err = "", timedOut = false;
    p.stdout.on("data", (d) => (out += d));
    p.stderr.on("data", (d) => (err += d));
    const t = setTimeout(() => { timedOut = true; p.kill(); }, timeoutMs);
    p.on("error", (e) => { clearTimeout(t); resolve({ code: -1, out, err: String(e), timedOut }); });
    p.on("close", (code) => { clearTimeout(t); resolve({ code, out: out.trim(), err: err.trim(), timedOut }); });
  });
}

/** Safe path of a design: only a file name inside the designs folder. */
function designPath(name) {
  if (typeof name !== "string" || !/^[\p{L}\p{N} _.-]{1,80}$/u.test(name) || name.includes(".."))
    throw new Error("'file' must be a plain name (letters, numbers, spaces, _ . -), without folders.");
  const file = name.endsWith(EXT) ? name : name + EXT;
  if (/^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i.test(file) || /[. ]$/.test(name)) throw new Error("'file' uses a reserved Windows name or ends with a dot or space.");
  const abs = path.resolve(DESIGNS, file);
  if (path.dirname(abs) !== DESIGNS) throw new Error("Path outside the designs folder.");
  return abs;
}

/** A design file or an output folder must not be a link (symlink or junction): it could lead outside the designs folder. */
function notLinked(p) {
  let st;
  try { st = fs.lstatSync(p); } catch { return p; }
  if (st.isSymbolicLink()) throw new Error(`${path.basename(p)} is a link: it is not used, so nothing outside the designs folder is read or written.`);
  return p;
}

/** A subfolder of the designs folder for files the tools save (images, psd, screenshots): never a link. */
function outputDir(sub) {
  const dir = path.join(DESIGNS, sub);
  fs.mkdirSync(dir, { recursive: true });
  notLinked(dir);
  if (fs.realpathSync(dir) !== path.join(fs.realpathSync(DESIGNS), sub)) throw new Error(`The ${sub} folder is a link: nothing was saved.`);
  return dir;
}

function load(name) {
  const abs = notLinked(designPath(name));
  if (!fs.existsSync(abs)) throw new Error(`Design ${path.basename(abs)} does not exist. Use list_designs.`);
  let doc;
  try { doc = JSON.parse(fs.readFileSync(abs, "utf8")); } catch (err) { throw new Error(`${path.basename(abs)} is not valid JSON (${err.message}).`); }
  if (!doc || typeof doc !== "object" || !Array.isArray(doc.elements)) throw new Error(`${path.basename(abs)} does not look like a Lienzo UI design (the 'elements' list is missing).`);
  // FORMAT.md: next_id is optional. Without it (or with a value that would collide) new ids start after the highest one.
  const top = doc.elements.reduce((m, e) => (e && Number.isFinite(e.id) && e.id > m ? e.id : m), 0);
  if (!Number.isSafeInteger(doc.next_id) || doc.next_id <= top) doc.next_id = top + 1;
  return { abs, doc };
}

/** Unity-export fields that belong to ONE element (a Unity object name, a sprite, its slicing): a new or duplicated element must not inherit them. */
const PER_ELEMENT_FIELDS = ["unity_name", "sprite", "slice", "ppu", "image_mode"];
const forgetPerElement = (e) => { for (const k of PER_ELEMENT_FIELDS) delete e[k]; return e; };

/** Valid ranges for numeric fields: [min, max, exclusiveMin]. */
const RANGES = { w: [0, 100000, true], h: [0, 100000, true], font_size: [0, 1000, true], opacity: [0, 1], stroke_w: [0, 1000], radius: [0, 100000], x: [-1e6, 1e6], y: [-1e6, 1e6] };
function validateRange(k, v) {
  const r = RANGES[k];
  if (r && (v < r[0] || v > r[1] || (r[2] && v === r[0]))) throw new Error(`${k} out of range (${r[2] ? ">" : "≥"} ${r[0]} and ≤ ${r[1]}).`);
}

/** Number argument: finite, of type number and inside the same RANGES as modify_element. */
function numberArg(k, v) {
  if (typeof v !== "number" || !Number.isFinite(v)) throw new Error(`${k} must be a number`);
  validateRange(k, v);
  return v;
}
/** Optional text argument: must be a string (never coerced) and within the size limit. */
function textArg(k, v, max) {
  if (v === undefined) return undefined;
  if (typeof v !== "string") throw new Error(`${k} must be string`);
  return limit(k, v, max);
}
/** Element reference (name or id): a non-empty string or a finite number. */
function refArg(k, v) {
  if ((typeof v === "string" && v !== "") || (typeof v === "number" && Number.isFinite(v))) return v;
  throw new Error(`${k} must be the name (text) or the id (number) of an element`);
}

function save(abs, doc) {
  fs.writeFileSync(abs, JSON.stringify(doc, null, 2), "utf8");
}

function color(v) {
  if (Array.isArray(v) && v.length >= 3 && v.every((n) => Number.isInteger(n) && n >= 0 && n <= 255)) return v.length === 3 ? [...v, 255] : v.slice(0, 4);
  const m = typeof v === "string" && v.match(/^#?([0-9a-f]{6})([0-9a-f]{2})?$/i);
  if (!m) throw new Error(`Invalid color: ${JSON.stringify(v)} (use "#RRGGBB", "#RRGGBBAA" or [r,g,b,a])`);
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255, m[2] ? parseInt(m[2], 16) : 255];
}

/** Valid image path: absolute, PNG or JPG and existing (or "" to remove it). */
function imagePath(v) {
  if (typeof v !== "string") throw new Error("image must be the absolute path of a PNG or JPG, or \"\" to remove it");
  // UNC / network paths (reading them can leak credentials) and NTFS streams are never accepted
  if (/^[\\/]{2}/.test(v) || v.slice(2).includes(":") || v.includes("\0")) throw new Error("image: network (UNC) paths, streams and special paths are not allowed.");
  if (v && (!path.isAbsolute(v) || !/\.(png|jpe?g)$/i.test(v) || !fs.existsSync(v))) throw new Error(`image: does not exist or is not a PNG/JPG: ${v}`);
  return v;
}

/** Size limits: a design with huge texts or lists would leave the app unresponsive for minutes. */
const LIMITS = { name: 120, text: 5000, list: 200, item: 200 };
function limit(field, v, max) {
  if (typeof v === "string" && v.length > max) throw new Error(`${field} allows at most ${max} characters.`);
  return v;
}

function find(doc, ref) {
  // Exact name first; only if there is none is it interpreted as an id (an element named «3» must not lose to id 3).
  const e = doc.elements.find((x) => x.name === ref) ?? doc.elements.find((x) => String(x.id) === String(ref));
  if (!e) throw new Error(`There is no element «${ref}». Use read_design to see the names.`);
  return e;
}

function descendants(doc, id) {
  const ids = new Set([id]);
  let changed = true;
  while (changed) {
    changed = false;
    for (const e of doc.elements) if (e.parent != null && ids.has(e.parent) && !ids.has(e.id)) { ids.add(e.id); changed = true; }
  }
  return ids;
}

// ---------- tools ----------

/** Said to every AI client (initialize instructions, lienzo_info and the export_unity description): the export has no confirmation in the editor. */
const EXPORT_SAFETY = "Exporting (export_project or export_unity) writes straight into the game project (Unity (Assets/EditorGUI), Unreal Engine (LienzoUI + Plugins/UICanvas), Godot (lienzo_ui), Roblox (LienzoUI), Fortnite (Content/LienzoUI, experimental), RPG Maker MV (data/lienzoui, img/lienzoui, js/plugins/LienzoUI.js), Visual Novel Maker (game scripts in data/ and data/SUMMARIES.json) and RPG in a Box (widgets/)), with no prompt in the editor. Always call it with dry_run: true first, show the person the list of files and ask for their confirmation, and only then export for real.";

const TOOLS = [
  {
    name: "lienzo_info",
    description: "What Lienzo UI is, where the designs are and the recommended workflow. Call it first.",
    inputSchema: { type: "object", properties: {} },
    run: () => [
      `Lienzo UI v${VERSION} (MCP server). Visual editor for game interfaces that exports to Unity, Unreal Engine, Godot, Roblox, RPG Maker MV, Visual Novel Maker, RPG in a Box and Fortnite (experimental), and reads and writes layered PSD files (Photopea, PhotoCraft).`,
      `Designs folder: ${DESIGNS}`,
      "Workflow: list_templates → create_design → read_design → modify/duplicate/delete elements → review_design (fix_design applies the safe fixes) → screenshot → export_project with dry_run: true (show the list to the person) → export_project (export_unity still works for Unity projects). export_image saves a PNG, JPEG, WebP, PDF or layered PSD.",
      "ForgeGUI (or any AI art tool): generate the icons and interface art there, save the ZIP or folder, call import_images, place them with add_element, export to Roblox, publish the pictures, then set_roblox_image_ids and export again.",
      "Safety: " + EXPORT_SAFETY,
      "Coordinates are in pixels of the reference resolution (normally 1920×1080), origin at the top left.",
      "Element types: Panel, Ellipse, Image, Text, Button, Toggle, Slider, InputField, Dropdown, ScrollView, Empty.",
      "In Unity: the design appears as a prefab in Assets/EditorGUI/Prefabs (uGUI + TextMeshPro), plus UXML/USS (UI Toolkit) and an OnGUI script (IMGUI).",
      "Editable fields: " + Object.keys(EDITABLE_FIELDS).join(", "),
    ].join("\n"),
  },
  {
    name: "list_templates",
    description: "Lists the included templates (number and name).",
    inputSchema: { type: "object", properties: {} },
    run: async () => (await runApp(["--templates"])).out,
  },
  {
    name: "create_design",
    description: "Creates a new design from a template (use 5 for \"Blank\") and saves it in the designs folder.",
    inputSchema: {
      type: "object",
      properties: { file: { type: "string" }, template: { type: "integer", minimum: 0 }, title: { type: "string" } },
      required: ["file", "template"],
    },
    run: async ({ file, template, title }) => {
      const abs = designPath(file);
      // everything is validated BEFORE the app is started or any file is created
      if (!Number.isInteger(template) || template < 0) throw new Error("'template' must be an integer ≥ 0.");
      if (title !== undefined && (typeof title !== "string" || title.length > 80 || /[\u0000-\u001f\u007f]/.test(title))) throw new Error("'title' must be text of up to 80 characters.");
      if (fs.existsSync(abs)) throw new Error(`${path.basename(abs)} already exists.`);
      fs.mkdirSync(DESIGNS, { recursive: true });
      const r = await runApp(["--template", String(template), "--save", abs]);
      if (r.timedOut) throw new Error("The app did not answer in time while creating the design.");
      if (r.code !== 0) throw new Error(r.err || "Could not create the design.");
      if (title) {
        const doc = JSON.parse(fs.readFileSync(abs, "utf8"));
        doc.title = title;
        save(abs, doc);
      }
      return `Created ${path.basename(abs)}.`;
    },
  },
  {
    name: "adjust_design",
    description: "Canvas settings: title, pixel_art (images without smoothing, whole pixels; in Unity Canvas Pixel Perfect and Point sprites), background (\"#RRGGBB\") match (0 = width, 1 = height) and fit_text (Roblox export: longer texts shrink to fit their box).",
    inputSchema: {
      type: "object",
      properties: { file: { type: "string" }, title: { type: "string" }, pixel_art: { type: "boolean" }, background: { type: "string" }, match: { type: "number" }, fit_text: { type: "boolean" } },
      required: ["file"],
    },
    run: ({ file, title, pixel_art, background, match, fit_text }) => {
      const { abs, doc } = load(file);
      const done = [];
      if (title !== undefined) { if (typeof title !== "string" || !title.trim() || title.length > 80) throw new Error("title: text of 1 to 80 characters"); doc.title = title; done.push("title"); }
      if (pixel_art !== undefined) { if (typeof pixel_art !== "boolean") throw new Error("pixel_art must be true or false"); doc.pixel_art = pixel_art; done.push("pixel_art"); }
      if (background !== undefined) { doc.background = color(background); done.push("background"); }
      if (match !== undefined) { if (typeof match !== "number" || match < 0 || match > 1) throw new Error("match between 0 and 1"); doc.canvas_match = match; done.push("match"); }
      if (fit_text !== undefined) { if (typeof fit_text !== "boolean") throw new Error("fit_text must be true or false"); doc.canvas = { ...doc.canvas, fit_text }; done.push("fit_text"); }
      if (pixel_art) for (const e of doc.elements) { e.x = Math.round(e.x); e.y = Math.round(e.y); e.w = Math.max(1, Math.round(e.w)); e.h = Math.max(1, Math.round(e.h)); }
      save(abs, doc);
      return done.length ? `Adjusted: ${done.join(", ")}.` : "No changes.";
    },
  },
  {
    name: "review_design",
    description: "Reviews a design before exporting it: text too small, low contrast (WCAG), controls too small to tap, elements outside the page, repeated names and missing images. Returns one line per problem ([ERROR] or [WARNING]).",
    inputSchema: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    run: async ({ file }) => {
      const { abs } = load(file);
      const r = await runApp(["--open", abs, "--review"]);
      if (r.timedOut) throw new Error("The app did not answer in time: the review was not completed.");
      if (r.code === 2 || r.code === null || r.code === -1 || (!r.out && r.err)) throw new Error(r.err || "Could not review the design.");
      if (!r.out.trim()) throw new Error("The review returned nothing.");
      return r.out.trim();
    },
  },
  {
    name: "list_designs",
    description: "Lists the designs saved in the designs folder.",
    inputSchema: { type: "object", properties: {} },
    run: () => (fs.existsSync(DESIGNS) ? fs.readdirSync(DESIGNS).filter((f) => f.endsWith(EXT)).join("\n") : "") || "(no designs)",
  },
  {
    name: "read_design",
    description: "Summary of a design: title, resolution and the list of elements (id, name, type, position, size, text, parent).",
    inputSchema: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    run: ({ file }) => {
      const { doc } = load(file);
      const rows = doc.elements.map((e) =>
        `${e.id}\t${e.name}\t${e.kind}\t(${Math.round(e.x)}, ${Math.round(e.y)})\t${Math.round(e.w)}×${Math.round(e.h)}\t${e.text ? JSON.stringify(e.text) : ""}\t${e.parent ?? ""}${e.visible === false ? "\thidden" : ""}`);
      return [`«${doc.title}» · ${doc.width}×${doc.height} · ${doc.elements.length} elements`, "id\tname\ttype\tposition\tsize\ttext\tparent", ...rows].join("\n");
    },
  },
  {
    name: "modify_element",
    description: "Changes properties of an element (by name or id). 'changes' accepts: " + Object.keys(EDITABLE_FIELDS).join(", ") + ". Colors as \"#RRGGBB\".",
    inputSchema: {
      type: "object",
      properties: { file: { type: "string" }, element: { type: "string" }, changes: { type: "object" } },
      required: ["file", "element", "changes"],
    },
    run: ({ file, element, changes }) => {
      refArg("element", element);
      const { abs, doc } = load(file);
      const e = find(doc, element);
      if (!changes || typeof changes !== "object" || Array.isArray(changes)) throw new Error("'changes' must be an object.");
      const done = [];
      for (const [k, v] of Object.entries(changes)) {
        const kind = Object.hasOwn(EDITABLE_FIELDS, k) ? EDITABLE_FIELDS[k] : null;
        if (!kind) throw new Error(`Field not editable: ${k}`);
        if (kind === "color") e[k] = color(v);
        else if (kind === "image") {
          if (e.kind !== "Image") throw new Error(`«${e.name}» is ${e.kind}: only Image elements show an image. Use add_element with type Image (for example inside «${e.name}»).`);
          e[k] = imagePath(v);
        }
        else if (kind === "strings") { if (!Array.isArray(v) || !v.every((s) => typeof s === "string")) throw new Error(`${k} must be a list of texts`);
          if (v.length > LIMITS.list || v.some((s) => s.length > LIMITS.item)) throw new Error(`${k} allows at most ${LIMITS.list} items of ${LIMITS.item} characters.`); e[k] = v; }
        else if (typeof v !== kind || (kind === "number" && !Number.isFinite(v))) throw new Error(`${k} must be ${kind}`);
        else {
          if (kind === "string") limit(k, v, k === "name" ? LIMITS.name : LIMITS.text);
          if (kind === "number") validateRange(k, v);
          if (k === "name") {
            if (!v.trim()) throw new Error("name cannot be empty.");
            if (doc.elements.some((x) => x !== e && x.name === v)) throw new Error(`An element «${v}» already exists.`);
          }
          e[k] = v;
        }
        done.push(k);
      }
      save(abs, doc);
      return `«${e.name}» updated: ${done.join(", ")}. (Anchors do not change; if you move a child, its coordinates are still absolute.)`;
    },
  },
  {
    name: "add_element",
    description: "Adds a new element, optionally inside another one (parent). Types: " + TYPES.join(", ") + ". For icons or pixel art use type Image with 'image' (absolute path to a PNG/JPG). Position and size in canvas pixels.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" }, type: { type: "string", enum: TYPES }, name: { type: "string" }, parent: { type: "string" },
        x: { type: "number" }, y: { type: "number" }, w: { type: "number" }, h: { type: "number" },
        text: { type: "string" }, image: { type: "string" }, color: { type: "string" },
      },
      required: ["file", "type", "name", "x", "y", "w", "h"],
    },
    run: ({ file, type, name, parent, x, y, w, h, text, image, color: c }) => {
      // same type and range rules as modify_element, checked before touching the design
      if (typeof type !== "string" || !TYPES.includes(type)) throw new Error(`invalid type. Use: ${TYPES.join(", ")}`);
      if (typeof name !== "string" || !name.trim()) throw new Error("'name' is missing.");
      limit("name", name, LIMITS.name);
      textArg("text", text, LIMITS.text);
      for (const [k, v] of Object.entries({ x, y, w, h })) numberArg(k, v);
      if (parent !== undefined) refArg("parent", parent);
      if (image !== undefined && type !== "Image") throw new Error("'image' is only used with type Image.");
      if (image !== undefined) imagePath(image);
      if (c !== undefined) color(c);
      const { abs, doc } = load(file);
      if (doc.elements.some((e) => e.name === name)) throw new Error(`An element «${name}» already exists.`);
      const p = parent !== undefined ? find(doc, parent) : null;
      // Base: an element of the same type (same defaults) or, if none, any existing one.
      const base = doc.elements.find((e) => e.kind === type) || doc.elements[0];
      if (!base) throw new Error("The design is empty: create the design from a template that has elements.");
      const e = structuredClone(base);
      Object.assign(e, {
        id: doc.next_id++, name, kind: type, x, y, w, h, rot: 0, parent: p ? p.id : null, group: null,
        visible: true, locked: false, collapsed: false, text: text ?? (type === "Text" || type === "Button" ? name : ""),
        image: image !== undefined ? imagePath(image) : "", anchor_min: [0.5, 0.5], anchor_max: [0.5, 0.5], pivot: [0.5, 0.5],
        on_click: "", opacity: 1,
      });
      forgetPerElement(e);
      e.layout = { ...e.layout, mode: "None" };
      if (e.shadow) e.shadow.on = false;
      if (type === "Image") { e.fill = [255, 255, 255, 255]; e.fill2 = [255, 255, 255, 255]; e.stroke_w = 0; e.radius = 0; e.raycast = false; }
      if (c !== undefined) e.fill = color(c);
      if (doc.pixel_art) { e.x = Math.round(e.x); e.y = Math.round(e.y); e.w = Math.round(e.w); e.h = Math.round(e.h); }
      // Drawn on top of the parent and its current children.
      const ids = p ? descendants(doc, p.id) : null;
      const last = ids ? Math.max(...doc.elements.map((x, i) => (ids.has(x.id) ? i : -1))) : doc.elements.length - 1;
      doc.elements.splice(last + 1, 0, e);
      save(abs, doc);
      return `Added «${name}» (${type})${p ? ` inside «${p.name}»` : ""}.`;
    },
  },
  {
    name: "duplicate_element",
    description: "Duplicates an element (with its children) under another name and moves it dx, dy pixels. Useful to add buttons, checkboxes, etc. of the same style.",
    inputSchema: {
      type: "object",
      properties: { file: { type: "string" }, element: { type: "string" }, new_name: { type: "string" }, dx: { type: "number" }, dy: { type: "number" }, text: { type: "string" } },
      required: ["file", "element", "new_name"],
    },
    run: ({ file, element, new_name, dx = 0, dy = 0, text }) => {
      refArg("element", element);
      if (typeof new_name !== "string" || !new_name.trim()) throw new Error("'new_name' is missing.");
      limit("new_name", new_name, LIMITS.name);
      textArg("text", text, LIMITS.text);
      for (const [k, v] of Object.entries({ dx, dy })) {
        if (typeof v !== "number" || !Number.isFinite(v)) throw new Error(`${k} must be a number`);
        if (Math.abs(v) > 1e6) throw new Error(`${k} out of range (between -1000000 and 1000000).`);
      }
      const { abs, doc } = load(file);
      const base = find(doc, element);
      if (doc.elements.some((x) => x.name === new_name)) throw new Error(`An element «${new_name}» already exists.`);
      const ids = descendants(doc, base.id);
      const idMap = new Map();
      for (const id of ids) idMap.set(id, doc.next_id++);
      const copies = doc.elements.filter((x) => ids.has(x.id)).map((x) => {
        const c = structuredClone(x);
        c.id = idMap.get(x.id);
        forgetPerElement(c);
        if (c.parent != null && idMap.has(c.parent)) c.parent = idMap.get(c.parent);
        if (c.group != null && idMap.has(c.group)) c.group = idMap.get(c.group);
        c.x += dx; c.y += dy;
        validateRange("x", c.x); validateRange("y", c.y);
        return c;
      });
      copies[0].name = new_name;
      if (text !== undefined) copies[0].text = text;
      const pos = doc.elements.findIndex((x) => x.id === base.id);
      const last = Math.max(...doc.elements.map((x, i) => (ids.has(x.id) ? i : -1)));
      doc.elements.splice(Math.max(pos, last) + 1, 0, ...copies);
      save(abs, doc);
      return `Created «${new_name}» (${copies.length} element(s)) from «${base.name}».`;
    },
  },
  {
    name: "delete_element",
    description: "Deletes an element and its children.",
    inputSchema: { type: "object", properties: { file: { type: "string" }, element: { type: "string" } }, required: ["file", "element"] },
    run: ({ file, element }) => {
      refArg("element", element);
      const { abs, doc } = load(file);
      const e = find(doc, element);
      const ids = descendants(doc, e.id);
      doc.elements = doc.elements.filter((x) => !ids.has(x.id));
      save(abs, doc);
      return `Deleted «${e.name}» (${ids.size} element(s)).`;
    },
  },
  {
    name: "fix_design",
    description: "Applies the safe fixes of review_design to the design and saves it: bigger text, bigger touch targets, elements moved inside the page, unique names and better contrast. Returns how many problems were fixed and the review of what is left.",
    inputSchema: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    run: async ({ file }) => {
      const { abs } = load(file);
      const r = await runApp(["--open", abs, "--fix", "--save", abs]);
      if (r.timedOut) throw new Error("The app did not answer in time: the design was not changed.");
      if (r.code !== 0) throw new Error(r.err || "Could not fix the design.");
      const fixed = (r.out.split("\n").find((l) => l.startsWith("Fixed ")) || "").trim();
      const left = await runApp(["--open", abs, "--review"]);
      return [fixed || "Fixed.", "Review now:", (left.out || "").trim() || "(no review)"].join("\n");
    },
  },
  {
    name: "export_image",
    description: "Saves the design as a picture or document: png, jpg, webp, bmp, pdf, or psd (layered, for Photopea and PhotoCraft). scale 0.5 to 4 (default 1); transparent for png and webp. Returns the path of the file, inside the designs folder.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        format: { type: "string", enum: ["png", "jpg", "webp", "bmp", "pdf", "psd"] },
        scale: { type: "number", minimum: 0.5, maximum: 4 },
        transparent: { type: "boolean" },
      },
      required: ["file", "format"],
    },
    run: async ({ file, format, scale, transparent }) => {
      if (!["png", "jpg", "webp", "bmp", "pdf", "psd"].includes(format)) throw new Error("'format' must be png, jpg, webp, bmp, pdf or psd.");
      if (scale !== undefined && (typeof scale !== "number" || !Number.isFinite(scale) || scale < 0.5 || scale > 4)) throw new Error("'scale' must be a number from 0.5 to 4.");
      if (transparent !== undefined && typeof transparent !== "boolean") throw new Error("'transparent' must be true or false.");
      const { abs } = load(file);
      const out = path.join(outputDir("images"), path.basename(abs, EXT) + "." + format);
      fs.rmSync(out, { force: true });
      const args = ["--open", abs, "--no-tutorial", "--export-image", out, ...(scale ? ["--image-scale", String(scale)] : []), ...(transparent ? ["--image-transparent"] : [])];
      const r = await runApp(args, 240_000);
      if (r.timedOut) throw new Error("The app did not answer in time: no file was saved.");
      if (r.code !== 0 || !fs.existsSync(out)) throw new Error("Could not save the file. " + r.err);
      return `Saved ${out}`;
    },
  },
  {
    name: "import_images",
    description: "Copies every picture of a ZIP file or folder (for example a ForgeGUI export or an icon pack) into the Lienzo UI image library and returns each file name and absolute path. Use a path with add_element (type Image) or modify_element (changes.image).",
    inputSchema: { type: "object", properties: { source: { type: "string", description: "Absolute path of the ZIP file or folder." } }, required: ["source"] },
    run: async ({ source }) => {
      if (typeof source !== "string" || !path.isAbsolute(source) || /^[\\/]{2}/.test(source) || source.includes("\0")) throw new Error("'source' must be the absolute path of a local ZIP file or folder.");
      if (!fs.existsSync(source)) throw new Error(`'source' does not exist: ${source}`);
      const r = await runApp(["--import-images", path.resolve(source)]);
      if (r.timedOut) throw new Error("The app did not answer in time.");
      if (r.code !== 0) throw new Error(r.err || "Could not import the pictures.");
      return "Imported into the library (file name, then path):\n" + r.out + (r.err ? "\n" + r.err : "");
    },
  },
  {
    name: "set_roblox_image_ids",
    description: "Writes the Roblox asset ids of uploaded pictures (for example after publishing them with ForgeGUI or the Asset Manager) into LienzoUI/<Class>/images.luau of a Roblox project that was already exported. Call export_project again afterwards so the ids go into the ScreenGui.",
    inputSchema: {
      type: "object",
      properties: {
        project: { type: "string", description: "Folder of the Roblox project." },
        design: { type: "string", description: "Name of the folder inside LienzoUI (the design's class name)." },
        ids: { type: "object", description: "Picture file name (as written in images.luau) -> asset id (number or rbxassetid://number).", additionalProperties: { type: ["string", "integer"] } },
      },
      required: ["project", "design", "ids"],
    },
    run: ({ project, design, ids }) => {
      if (typeof project !== "string" || !project.trim() || project.includes("\0") || /^[\\/]{2}/.test(project.trim())) throw new Error("'project' must be a local Roblox project folder.");
      if (typeof design !== "string" || !/^[A-Za-z0-9_]{1,128}$/.test(design)) throw new Error("'design' must be the folder name inside LienzoUI (letters, digits and _).");
      if (!ids || typeof ids !== "object" || Array.isArray(ids) || !Object.keys(ids).length) throw new Error("'ids' must map picture file names to asset ids.");
      const file = path.join(path.resolve(project), "LienzoUI", design, "images.luau");
      if (!fs.existsSync(file)) throw new Error(`There is no ${file}: export the design to that project first.`);
      // a link inside the project must not make this write somewhere else
      if (fs.realpathSync(file) !== path.join(fs.realpathSync(path.resolve(project)), "LienzoUI", design, "images.luau")) throw new Error("images.luau is reached through a link: it was left as it is.");
      let text = fs.readFileSync(file, "utf8");
      if (!text.includes("Generated by Lienzo UI")) throw new Error("images.luau was not made by Lienzo UI: it was left as it is.");
      const done = [], unknown = [];
      for (const [name, value] of Object.entries(ids)) {
        const m = /^(?:rbxassetid:\/\/)?([1-9]\d{0,19})$/.exec(String(value));
        if (!m) throw new Error(`invalid asset id for «${name}»: use a number or rbxassetid://number.`);
        // the same escaping the exporter uses for the file name
        const key = `["${name.replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"] = "`;
        const at = text.indexOf(key);
        if (at < 0) { unknown.push(name); continue; }
        const from = at + key.length;
        text = text.slice(0, from) + `rbxassetid://${m[1]}` + text.slice(text.indexOf('"', from));
        done.push(name);
      }
      if (done.length) fs.writeFileSync(file, text);
      return `Asset ids written: ${done.length}${done.length ? " (" + done.join(", ") + ")" : ""}.` + (unknown.length ? ` Not in images.luau: ${unknown.join(", ")}.` : "") + (done.length ? " Now call export_project again (dry_run first) so they go into the ScreenGui." : "");
    },
  },
  {
    name: "import_psd",
    description: "Creates a design from the layers of a PSD file (made in Photopea, PhotoCraft or any editor): each layer becomes a picture element and groups are kept. Never overwrites an existing design.",
    inputSchema: { type: "object", properties: { file: { type: "string" }, source: { type: "string", description: "Absolute path of the .psd file." } }, required: ["file", "source"] },
    run: async ({ file, source }) => {
      if (typeof source !== "string" || !path.isAbsolute(source) || !/\.psd$/i.test(source) || /^[\\/]{2}/.test(source) || !fs.existsSync(source)) throw new Error("'source' must be the absolute path of an existing local .psd file.");
      const abs = designPath(file);
      if (fs.existsSync(abs)) throw new Error("That design already exists: use another name.");
      const r = await runApp(["--import-psd", path.resolve(source), "--save", abs]);
      if (r.timedOut) throw new Error("The app did not answer in time.");
      if (r.code !== 0) throw new Error(r.err || "Could not import the PSD.");
      return r.out;
    },
  },
  {
    name: "export_psd",
    description: "Saves the design as a layered PSD (one layer per element, groups as in the hierarchy) to open in Photopea or PhotoCraft. Texts are exported as pixels.",
    inputSchema: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    run: async ({ file }) => {
      const { abs } = load(file);
      const out = path.join(outputDir("psd"), path.basename(abs, EXT) + ".psd");
      fs.rmSync(out, { force: true });
      const r = await runApp(["--open", abs, "--no-tutorial", "--export-image", out], 180_000);
      if (r.timedOut) throw new Error("The app did not answer in time: no PSD was saved.");
      if (r.code !== 0 || !fs.existsSync(out)) throw new Error("Could not save the PSD. " + r.err);
      return `PSD saved to ${out}`;
    },
  },
  {
    name: "screenshot",
    description: "Opens the design in Lienzo UI and saves a PNG screenshot of the editor in the designs folder (screenshots/<file>.png).",
    inputSchema: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    run: async ({ file }) => {
      const { abs } = load(file);
      const out = path.join(outputDir("screenshots"), path.basename(abs, EXT) + ".png");
      const r = await runApp(["--open", abs, "--no-tutorial", "--screenshot", out], 90_000);
      if (r.timedOut) throw new Error("The app did not answer in time: no screenshot was taken.");
      if (r.code !== 0 || !fs.existsSync(out)) throw new Error("Could not take the screenshot. " + r.err);
      return `Screenshot saved to ${out}`;
    },
  },
  {
    name: "minecraft_pages",
    description: "Pages of a Minecraft design (several inventory interfaces in one file; the tabs above the canvas in the editor). Operations: list (the pages: id, name, whether it is on screen, the interface id it exports as and the action that opens it), add (a new empty page, optional name), duplicate, move (step -1 earlier or 1 later; the first page is the one /dui open <design> opens), remove (the last page cannot be removed), rename, switch (brings a page on screen) and open_action (the action to put in the Action of a slot so that the player opens that page: dui.open:<interface id>). It edits the design file on disk, so close it in the editor first or reopen it afterwards. Always answers with the pages as JSON.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        op: { type: "string", enum: ["list", "add", "duplicate", "move", "remove", "rename", "switch", "open_action"] },
        id: { type: "string", description: "Page id (lowercase letters, digits, - and _), from list. Not needed for list and add." },
        name: { type: "string", description: "Name of the page, for add (optional) and rename." },
        step: { type: "integer", minimum: -31, maximum: 31, description: "For move: -1 earlier, 1 later." },
      },
      required: ["file", "op"],
    },
    run: async ({ file, op, id, name, step }) => {
      const OPS = ["list", "add", "duplicate", "move", "remove", "rename", "switch", "open_action"];
      if (!OPS.includes(op)) throw new Error(`'op' must be one of ${OPS.join(", ")}.`);
      const { abs } = load(file);
      name = textArg("name", name, 64);
      if (["duplicate", "move", "remove", "rename", "switch", "open_action"].includes(op)) {
        if (typeof id !== "string" || !/^[a-z0-9_-]{1,32}$/.test(id)) throw new Error("'id' must be a page id (lowercase letters, digits, - and _), see op list.");
      }
      let spec;
      if (op === "list") spec = "list";
      else if (op === "add") spec = `add:${name ?? ""}`;
      else if (op === "move") {
        if (!Number.isInteger(step) || step === 0 || Math.abs(step) > 31) throw new Error("'step' must be a whole number between -31 and 31, not 0.");
        spec = `move:${id}:${step}`;
      } else if (op === "rename") {
        if (!name || !name.trim()) throw new Error("rename needs a 'name'.");
        spec = `rename:${id}:${name}`;
      } else spec = `${op === "open_action" ? "open-action" : op}:${id}`;
      const writes = !["list", "open_action"].includes(op);
      const r = await runApp(["--open", abs, "--minecraft-pages", spec, ...(writes ? ["--save", abs] : [])], 60_000);
      if (r.timedOut) throw new Error("The app did not answer in time: nothing was changed.");
      if (r.code !== 0) throw new Error(r.err || "Could not run the page operation.");
      return r.out;
    },
  },
  {
    name: "minecraft_dialog",
    description: "Minecraft dialogs (the native screens of 1.21.6+, opened by the plugin Dialog Engine). With 'model' it creates or replaces the design <file> from a JSON model: { namespace, id, title, columns (1-4), type ('confirmation' needs confirm and cancel), command, permission, escape, pause, body: [text | { text, width } | { item, name, description, amount, model, custom_model_data, glow } | { head, description }], inputs: [{ type: text|options|toggle|slider, key, label, ... text: initial, max_length, lines, required, min_length, pattern, error; toggle: initial, on_true, on_false; slider: min, max, step, initial; options: [{ id, text, initial }] }], buttons: [{ label, tooltip, permission, validate, actions: ['[message] ...', '[close]'] }], exit }. Every body entry, input and button also takes 'if' (a condition). 'drawn': true makes an experimental drawn dialog with pictures: body takes { image: <picture file> } and { text, style: body|accent|title|heading|muted }, buttons take look: light|ribbon and run one action; no inputs, items, conditions or button permissions. Dialog Engine sends a drawn dialog to its web editor (resourcepack.ai) to draw it: tell the user. A model with errors or with fields the editor cannot keep is refused. Without 'model' it reads the design. Answers with the model, the problems found and the YAML. Export it with export_project into a server folder.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        model: { type: "object", description: "The dialog model. Leave out to read the design." },
      },
      required: ["file"],
    },
    run: async ({ file, model }) => {
      let args;
      let tmp;
      if (model === undefined) {
        args = ["--open", load(file).abs, "--minecraft-dialog", "show"];
      } else {
        if (!model || typeof model !== "object" || Array.isArray(model)) throw new Error("'model' must be an object.");
        tmp = fs.mkdtempSync(path.join(os.tmpdir(), "lienzo-dialog-"));
        const json = path.join(tmp, "model.json");
        fs.writeFileSync(json, JSON.stringify(model));
        const abs = notLinked(designPath(file));
        // only a dialog design can be replaced: any other design would be lost
        if (fs.existsSync(abs) && load(file).doc?.targets?.minecraft?.profile !== "dialog") throw new Error(`${path.basename(abs)} already exists and is not a dialog: use another name.`);
        fs.mkdirSync(DESIGNS, { recursive: true });
        args = ["--minecraft-dialog", json, "--save", abs];
      }
      try {
        const r = await runApp(args, 60_000);
        if (r.timedOut) throw new Error("The app did not answer in time.");
        if (r.code !== 0) throw new Error(r.err || "Could not read the dialog.");
        return r.out;
      } finally {
        if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
      }
    },
  },
  {
    name: "minecraft_settings",
    description: "Reads or changes the Minecraft settings of a design that the editor menu Minecraft has: 'world' is the checkbox World behind the container (the editor shows the game world behind the container; it is saved with the design). Without 'world' it only reads. Answers with the settings as JSON: profile (is the Minecraft profile on), screen, rows, title and world. It edits the design file on disk, so close it in the editor first or reopen it afterwards. The design must use the Minecraft profile.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        world: { type: "boolean", description: "true shows the world behind the container, false hides it." },
      },
      required: ["file"],
    },
    run: async ({ file, world }) => {
      const { abs } = load(file);
      if (world !== undefined && typeof world !== "boolean") throw new Error("'world' must be true or false.");
      const r = await runApp(["--open", abs, "--minecraft-set", world === undefined ? "show" : `world=${world}`, ...(world === undefined ? [] : ["--save", abs])], 60_000);
      if (r.timedOut) throw new Error("The app did not answer in time: nothing was changed.");
      if (r.code !== 0) throw new Error(r.err || "Could not change the setting.");
      return r.out;
    },
  },
  {
    name: "minecraft_screenshot",
    description: "PNG of a Minecraft design in a chosen view, saved in the designs folder (screenshots/<file>_minecraft.png). 'views' is a list: world (the game world behind the container, the same as the checkbox World behind the container of the menu Minecraft; the design setting set with minecraft_settings shows it too), code (the window with the page as HTML and CSS), try (Try it: the container over the world; try:<slot> acts as if the pointer were over that slot and shows its tooltip), page:<id> (brings that page on screen first; combine with try), select:<element name> (selects an element, so the inspector shows it) and picker or picker:<text> (the list of the item picker, with that search typed; needs item textures loaded by the person). 'window' sets the size of the window (for example 1500x2600 shows a long inspector).",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        views: { type: "array", items: { type: "string" }, description: "world, code, try, try:<slot number>, page:<page id>, select:<element name>, picker, picker:<text>." },
        window: { type: "string", description: "Optional WIDTHxHEIGHT between 960x600 and 8000x8000, for example 1500x900." },
      },
      required: ["file"],
    },
    run: async ({ file, views, window }) => {
      const { abs } = load(file);
      const list = views === undefined ? [] : views;
      if (!Array.isArray(list) || list.length > 8) throw new Error("'views' must be a list of at most 8 views.");
      const OK = /^(world|code|try(:\d{1,3})?|page:[a-z0-9_-]{1,32}|select:[^,;\n]{1,80}|picker(:[^,;\n]{0,40})?)$/;
      for (const v of list) if (typeof v !== "string" || !OK.test(v)) throw new Error(`Invalid view ${JSON.stringify(v)}: use world, code, try, try:<slot>, page:<id>, select:<element name> or picker[:<text>].`);
      if (window !== undefined && (typeof window !== "string" || !/^\d{3,4}x\d{3,4}$/.test(window))) throw new Error("'window' must be WIDTHxHEIGHT, for example 1500x900.");
      // the page is brought on screen before the others (try needs it)
      const ordered = [...list.filter((v) => v.startsWith("page:")), ...list.filter((v) => !v.startsWith("page:"))];
      const out = path.join(outputDir("screenshots"), path.basename(abs, EXT) + "_minecraft.png");
      const args = ["--open", abs, "--no-tutorial", ...(window ? ["--window", window] : []), ...(ordered.length ? ["--minecraft-view", ordered.join(",")] : []), "--screenshot", out];
      const r = await runApp(args, 90_000);
      if (r.timedOut) throw new Error("The app did not answer in time: no screenshot was taken.");
      if (r.code !== 0 || !fs.existsSync(out)) throw new Error("Could not take the screenshot. " + r.err);
      return `Screenshot saved to ${out}`;
    },
  },
  {
    name: "export_project",
    description: "Exports the design to a game project: Unity (the folder that contains Assets), Unreal Engine (the folder with the .uproject), Godot 4 (the folder with project.godot), Roblox (the folder with default.project.json or a .rbxl/.rbxlx place file) or Fortnite (the UEFN folder with the .uefnproject). The engine is detected from the folder; 'engine' forces it. Unity: writes to Assets/EditorGUI and Unity creates the prefab. Unreal Engine: writes the design to LienzoUI/ and installs or updates the UI Canvas plugin in Plugins/UICanvas, which creates a UMG Widget Blueprint. Godot: writes a .tscn scene of Control nodes and its GDScript to lienzo_ui/. Roblox: writes a .rbxmx ScreenGui and its Luau to LienzoUI/. Fortnite: writes Verse UI code to Content/LienzoUI/ (experimental: not yet compiled in UEFN). RPG Maker MV (the folder with Game.rpgproject): writes data/lienzoui/, img/lienzoui/ and the js/plugins/LienzoUI.js plugin, which the person turns on in the Plugin Manager. Visual Novel Maker (the folder with the .vnproject; closed in its editor): adds game scripts to data/ and data/SUMMARIES.json. RPG in a Box (the folder with game.config): writes a widget to widgets/. IMPORTANT: it writes directly, with no confirmation in the editor (your approval is the MCP client's tool approval). Call it with dry_run: true first: nothing is written and it lists each file that would be created, updated, left the same or removed; show that list to the person, ask for their confirmation, then call it again without dry_run.",
    inputSchema: {
      type: "object",
      properties: {
        file: { type: "string" },
        project: { type: "string", description: "Folder of the Unity, Unreal Engine, Godot, Roblox, Fortnite (UEFN), RPG Maker MV, Visual Novel Maker or RPG in a Box project." },
        engine: { type: "string", enum: ENGINES, description: "Optional: force the engine instead of detecting it." },
        dry_run: { type: "boolean", description: "List what would be written without writing anything." },
      },
      required: ["file", "project"],
    },
    run: async ({ file, project, engine, dry_run }) => {
      if (dry_run !== undefined && typeof dry_run !== "boolean") throw new Error("'dry_run' must be true or false.");
      if (engine !== undefined && !ENGINES.includes(engine)) throw new Error("'engine' must be unity, unreal, godot, roblox, fortnite, rpgmaker, vnmaker, rpginabox or minecraft.");
      const { abs } = load(file);
      if (typeof project !== "string" || !project.trim() || project.includes("\0"))
        throw new Error("'project' must be the folder of a Unity, Unreal Engine, Godot, Roblox, Fortnite (UEFN), RPG Maker MV, Visual Novel Maker or RPG in a Box project.");
      if (/^[\\/]{2}/.test(project.trim())) throw new Error("'project' cannot be a network (UNC) path.");
      // resolved to an absolute path BEFORE checking it, and the same absolute path is what the app receives
      const dir = path.resolve(project);
      if (!fs.existsSync(dir) || !fs.statSync(dir).isDirectory()) throw new Error("'project' must be an existing folder.");
      const args = ["--open", abs, "--export", dir, ...(engine ? ["--engine", engine] : []), ...(dry_run ? ["--dry-run"] : [])];
      const r = await runApp(args);
      if (r.timedOut) throw new Error(dry_run ? "The app did not answer in time." : "The app did not answer in time: the export may be incomplete.");
      if (r.code !== 0) throw new Error(r.err || "Could not export.");
      if (dry_run) return "Dry run: nothing was written. Each line is <new|update|same|remove> and the path, relative to the project:\n" + r.out + "\n\nShow this list to the person and ask for their confirmation. To export for real, call export_project again without dry_run.";
      return "Files written:\n" + r.out + "\n\nTip: call export_project with dry_run: true first next time to preview what it writes.";
    },
  },
  {
    name: "export_unity",
    description: "Exports the design to a Unity project (the folder that contains Assets). Writes to Assets/EditorGUI: design, importer, UXML/USS, IMGUI script and views. Unity creates the prefab when you return to its window. IMPORTANT: it writes directly, with no confirmation in the editor (your approval is the MCP client's tool approval). Call it with dry_run: true first: nothing is written and it lists each file that would be created, updated, left the same or removed; show that list to the person, ask for their confirmation, then call it again without dry_run.",
    inputSchema: { type: "object", properties: { file: { type: "string" }, unity_project: { type: "string" }, dry_run: { type: "boolean", description: "List what would be written without writing anything." } }, required: ["file", "unity_project"] },
    run: async ({ file, unity_project, dry_run }) => {
      if (dry_run !== undefined && typeof dry_run !== "boolean") throw new Error("'dry_run' must be true or false.");
      const { abs } = load(file);
      if (typeof unity_project !== "string" || !unity_project.trim() || unity_project.includes("\0"))
        throw new Error("'unity_project' must be the folder of a Unity project (with an Assets folder).");
      if (/^[\\/]{2}/.test(unity_project.trim())) throw new Error("'unity_project' cannot be a network (UNC) path.");
      // resolved to an absolute path BEFORE looking for Assets, and the same absolute path is what the app receives
      const project = path.resolve(unity_project);
      if (!fs.existsSync(path.join(project, "Assets")))
        throw new Error("'unity_project' must be the folder of a Unity project (with an Assets folder).");
      const r = await runApp(["--open", abs, "--export", project, ...(dry_run ? ["--dry-run"] : [])]);
      if (r.timedOut) throw new Error(dry_run ? "The app did not answer in time." : "The app did not answer in time: the export may be incomplete.");
      if (r.code !== 0) throw new Error(r.err || "Could not export.");
      if (dry_run) return "Dry run: nothing was written. Each line is <new|update|same|remove> and the path, relative to the Unity project:\n" + r.out + "\n\nShow this list to the person and ask for their confirmation. To export for real, call export_unity again without dry_run.";
      return "Files written:\n" + r.out + "\n\nTip: call export_unity with dry_run: true first next time to preview what it writes.";
    },
  },
];

/** MCP tool annotations (hints for the client: what reads, what writes, what writes outside the designs folder). */
const READ_ONLY = new Set(["lienzo_info", "list_templates", "review_design", "list_designs", "read_design", "screenshot", "minecraft_screenshot"]);
const OUTSIDE = new Set(["export_project", "export_unity", "set_roblox_image_ids", "import_images"]);
const DESTRUCTIVE = new Set(["delete_element", "export_project", "export_unity", "set_roblox_image_ids"]);
const TITLES = {
  lienzo_info: "About Lienzo UI", list_templates: "List templates", create_design: "Create design", adjust_design: "Adjust canvas",
  review_design: "Review design", fix_design: "Fix design", list_designs: "List designs", read_design: "Read design",
  modify_element: "Modify element", add_element: "Add element", duplicate_element: "Duplicate element", delete_element: "Delete element",
  export_image: "Export image or PSD", import_images: "Import image pack", set_roblox_image_ids: "Set Roblox image ids",
  import_psd: "Import PSD", export_psd: "Export PSD", screenshot: "Screenshot", minecraft_pages: "Minecraft pages", minecraft_settings: "Minecraft settings", minecraft_screenshot: "Minecraft screenshot", export_project: "Export to game project", export_unity: "Export to Unity",
};
function annotations(name) {
  return {
    title: TITLES[name] || name,
    readOnlyHint: READ_ONLY.has(name),
    destructiveHint: DESTRUCTIVE.has(name),
    idempotentHint: READ_ONLY.has(name) || ["adjust_design", "modify_element", "export_project", "export_unity", "export_image", "export_psd", "set_roblox_image_ids", "fix_design"].includes(name),
    openWorldHint: OUTSIDE.has(name),
  };
}

// ---------- MCP protocol (JSON-RPC 2.0 over stdio) ----------

let queue = Promise.resolve();
const send = (m) => { if (!process.stdout.destroyed) process.stdout.write(JSON.stringify(m) + "\n"); };
process.stdout.on("error", () => process.exit(0)); // the client closed the connection
const respond = (id, result) => send({ jsonrpc: "2.0", id, result });
const fail = (id, code, message) => send({ jsonrpc: "2.0", id, error: { code, message } });

/** Finds a tool by its English name or by its legacy Spanish alias (hidden: not in tools/list). */
function findTool(name) {
  const canonical = Object.hasOwn(LEGACY_TOOLS, name) ? LEGACY_TOOLS[name] : name;
  return TOOLS.find((x) => x.name === canonical);
}

async function handle(m) {
  if (!isObject(m)) return fail(null, -32600, "Invalid Request: a JSON-RPC message must be an object.");
  const { id, method } = m;
  const params = isObject(m.params) ? m.params : {};
  const isNotification = id === undefined || id === null;
  try {
    if (id !== undefined && id !== null && typeof id !== "string" && typeof id !== "number") return fail(null, -32600, "Invalid Request: 'id' must be a string or a number.");
    if (typeof method !== "string") return fail(isNotification ? null : id, -32600, "Invalid Request: 'method' must be a string.");
    if (m.params !== undefined && m.params !== null && typeof m.params !== "object") return fail(isNotification ? null : id, -32602, "Invalid params: 'params' must be an object.");
    switch (method) {
      case "initialize":
        if (isNotification) return;
        return respond(id, {
          protocolVersion: PROTOCOL_VERSIONS.includes(params.protocolVersion) ? params.protocolVersion : PROTOCOL_VERSIONS[0],
          capabilities: { tools: { listChanged: false } },
          serverInfo: { name: "lienzo-ui", version: VERSION },
          instructions: "Lienzo UI server (visual editor for game interfaces: Unity, Unreal Engine, Godot, Roblox, RPG Maker MV, Visual Novel Maker, RPG in a Box). Start with lienzo_info. Safety: " + EXPORT_SAFETY,
        });
      case "notifications/initialized":
      case "notifications/cancelled":
        return;
      case "ping":
        if (isNotification) return;
        return respond(id, {});
      case "tools/list":
        if (isNotification) return;
        return respond(id, { tools: TOOLS.map(({ name, description, inputSchema }) => ({ name, title: TITLES[name] || name, description, inputSchema, annotations: annotations(name) })) });
      case "tools/call": {
        // A call needs an id to be answered: without one it is refused (and never run).
        if (isNotification) return fail(null, -32600, "Invalid Request: tools/call needs an 'id'.");
        if (typeof params.name !== "string") return fail(id, -32602, "Invalid params: 'name' must be the tool name (text).");
        const tool = findTool(params.name);
        if (!tool) return fail(id, -32602, `Unknown tool: ${params.name}`);
        // Calls run one at a time: two simultaneous commands on the same design do not overwrite each other.
        const turn = queue.then(async () => {
          try {
            respond(id, { content: [{ type: "text", text: String(await tool.run(normalizeArgs(params.arguments))) }] });
          } catch (e) {
            respond(id, { content: [{ type: "text", text: `Error: ${e?.message ?? e}` }], isError: true });
          }
        });
        queue = turn;
        return turn;
      }
      default:
        if (!isNotification) fail(id, -32601, `Method not supported: ${method}`);
    }
  } catch (e) {
    if (!isNotification) fail(id, -32603, String(e?.message || e));
  }
}

// Nothing may bring the server down: a stray rejection or exception is reported on stderr and the loop goes on.
process.on("unhandledRejection", (e) => { try { console.error("lienzo-ui-mcp: unhandled rejection:", e); } catch { /* stderr closed */ } });
process.on("uncaughtException", (e) => { try { console.error("lienzo-ui-mcp: uncaught exception:", e); } catch { /* stderr closed */ } });

const handleSafely = (m) => handle(m).catch((e) => { try { console.error("lienzo-ui-mcp:", e); } catch { /* stderr closed */ } });

function onLine(l) {
  if (!l.trim()) return;
  let m;
  try { m = JSON.parse(l); } catch { return fail(null, -32700, "Invalid JSON"); }
  if (Array.isArray(m)) {
    if (!m.length) return fail(null, -32600, "Invalid Request: empty batch.");
    m.forEach(handleSafely);
  } else handleSafely(m);
}

// Lines are split by hand (not with readline) so that a line without a newline cannot grow in memory without bound:
// past MAX_LINE bytes the rest of that line is discarded and one error is answered.
const MAX_LINE = 8 * 1024 * 1024;
let pending = [];
let pendingBytes = 0;
let skipping = false;
process.stdin.on("data", (chunk) => {
  let start = 0;
  for (;;) {
    const nl = chunk.indexOf(10, start);
    const end = nl === -1 ? chunk.length : nl;
    if (!skipping) {
      pendingBytes += end - start;
      if (pendingBytes > MAX_LINE) {
        pending = []; pendingBytes = 0; skipping = true;
        fail(null, -32600, `Request line too large (limit ${MAX_LINE} bytes).`);
      } else pending.push(chunk.subarray(start, end));
    }
    if (nl === -1) break;
    if (skipping) skipping = false;
    else { const line = Buffer.concat(pending).toString("utf8"); pending = []; pendingBytes = 0; onLine(line); }
    start = nl + 1;
  }
});
process.stdin.on("end", () => { if (!skipping && pendingBytes) { const line = Buffer.concat(pending).toString("utf8"); pending = []; pendingBytes = 0; onLine(line); } });
