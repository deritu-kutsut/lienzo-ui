//! Editor state, undo history and editing commands.

use std::collections::{HashMap, HashSet};
use crate::docext::{ElementOverride, Orientation};
use crate::model::{self, Doc, Element, Frame, Kind};
use eframe::egui::{self, Event, Key, Modifiers, Pos2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Templates,
    Elements,
    Text,
    Images,
    Layers,
    Plugins,
    Community,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DragKind {
    Move,
    Resize(i8, i8),
    Rotate,
    Marquee,
    Pan,
}

#[derive(Clone, Debug)]
pub struct Drag {
    pub kind: DragKind,
    pub start_screen: Pos2,
    pub start_page: [f32; 2],
    pub cur_page: [f32; 2],
    /// whole document at drag start (every frame starts again from it)
    pub orig: Vec<Element>,
    /// selection frame at drag start: centre, w, h, rotation
    pub frame: SelFrame,
    pub moved: bool,
    /// element to select on release when the press did not turn into a drag
    pub click_select: Option<u64>,
    pub start_pan: Vec2,
    /// Alt+drag: duplicate the selection once the drag really starts.
    pub duplicate: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct SelFrame {
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Guide {
    pub vertical: bool,
    pub pos: f32,
    pub from: f32,
    pub to: f32,
}

/// Where a hierarchy row is dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drop {
    Before(u64),
    Into(u64),
    After(u64),
    Root,
}

/// Something the user asked for that replaces the open design. With unsaved changes it waits for the answer of the
/// Save / Discard / Cancel dialog and runs afterwards.
#[derive(Clone)]
pub enum Pending {
    /// A built-in template (the blank design is one of them).
    Template(usize),
    /// A template from "My templates".
    UserTemplate(Box<Doc>),
    /// Open a project file.
    Open(String),
    /// Import a Unity prefab / Lienzo design file.
    Import(std::path::PathBuf),
}

pub struct EditorApp {
    pub doc: Doc,
    pub sel: Vec<u64>,
    pub(crate) undo: crate::history::History,
    pub(crate) redo: crate::history::History,
    /// "History trimmed" was already shown in the status bar.
    history_trim_notified: bool,
    /// Autosave / crash recovery bookkeeping.
    pub recovery: crate::recovery::Session,
    /// A request that replaces the design and waits for the "unsaved changes" dialog.
    pub pending_action: Option<Pending>,
    committed: Doc,
    settle: u32,
    pub zoom: f32,
    pub pan: Vec2,
    pub fit_pending: bool,
    pub drag: Option<Drag>,
    pub editing: Option<u64>,
    pub editing_new: bool,
    pub tab: Tab,
    pub drawer_open: bool,
    pub inspector_open: bool,
    /// Floating «Layers» panel (flat list of the top-level layers, front first).
    pub layers_open: bool,
    pub clipboard: Vec<Element>,
    /// Portrait overrides of the copied elements (landscape view: pasting carries them along).
    pub clipboard_ov: Vec<ElementOverride>,
    /// the tutorial page «Try it» left, to come back to
    pub tutorial_resume: Option<crate::tutorial::Tutorial>,
    /// style clipboard, history panel, picture adjustments and eyedropper
    pub tools: crate::tools::Tools,
    /// text to put on the system clipboard at the end of the frame
    pub pending_copy: Option<String>,
    /// Portrait view: element created / duplicated / pasted since the last fold -> the element it was copied from.
    pub portrait_src: std::collections::HashMap<u64, u64>,
    /// Portrait view: elements created from scratch (or grouped) since the last fold.
    pub portrait_new: std::collections::HashSet<u64>,
    pub guides: Vec<Guide>,
    pub drag_label: Option<String>,
    pub hover: Option<u64>,
    pub dnd: Option<Vec<Element>>,
    /// Portrait overrides that go with `dnd` (library elements saved with them).
    pub dnd_ov: Vec<ElementOverride>,
    pub export_open: bool,
    pub export_tab: u8,
    pub img_open: bool,
    /// Header bar density: 0 = every button, 1 = secondary buttons in a "More" menu, 2 = also without the update button.
    pub hdr_level: u8,
    /// Window width at which the header last had to shrink from level 0 / 1.
    pub hdr_up_w: [f32; 2],
    /// `--export-image`: file, scale and transparency of an export that starts by itself (automation and tests).
    pub img_auto: Option<(std::path::PathBuf, f32, bool)>,
    pub img_fmt: crate::image_export::Fmt,
    pub img_scale: f32,
    pub img_quality: u8,
    pub img_transparent: bool,
    pub img_job: Option<crate::image_export::Job>,
    pub project_path: String,
    pub status: String,
    pub renaming: Option<u64>,
    pub search: String,
    pub canvas_rect: egui::Rect,
    pub screenshot: Option<crate::Shot>,
    pub frame_no: u64,
    pub grid: GridSettings,
    pub rulers: bool,
    pub preview: bool,
    /// Minecraft designs: the editor canvas shows the world behind the container (menu Minecraft).
    /// Minecraft designs: the window with the page as HTML and CSS (read-only) is open.
    pub mc_code_open: bool,
    /// The text being edited in the code window, whether it has edits not applied yet, and the result of the last Apply.
    pub mc_code_text: String,
    pub mc_code_dirty: bool,
    pub mc_code_msg: String,
    /// Screenshots only (`--minecraft-view try:<slot>`): Try it behaves as if the pointer were over this slot.
    pub mc_hover_slot: Option<i64>,
    /// What was chosen in the inputs while trying a Minecraft dialog.
    pub mc_dialog_values: crate::mcdialogdoc::Values,
    /// Window to load the item textures from the user's own Minecraft (see `mcicons.rs`), the version chosen in it and its last message.
    pub mc_tex_open: bool,
    pub mc_tex_sel: Option<(String, std::path::PathBuf)>,
    pub mc_tex_msg: String,
    /// Page being renamed (id and the name typed so far), in its small window.
    pub mc_page_rename: Option<(String, String)>,
    /// Screenshots only (`--minecraft-view picker[:text]`): the list of the item picker in a window, with this search typed.
    pub mc_picker_demo: Option<String>,
    pub preview_backup: Option<Doc>,
    /// Screen simulated in test mode (None = the reference resolution).
    pub preview_screen: Option<[f32; 2]>,
    pub console: Vec<String>,
    pub library: crate::library::Library,
    pub settings: crate::library::Settings,
    pub save_open: bool,
    /// Warnings of the last «Import from Unity…» (shown in a window until closed).
    pub import_warnings: Vec<String>,
    /// Unity project folder detected from the last imported file (this session only; images of the imported design resolve against it).
    pub detected_unity_project: Option<String>,
    pub template_name: String,
    pub element_name: String,
    /// Thumbnails of the built-in templates for the current page size (generated once).
    pub template_thumbs: Option<((f32, f32), Vec<Option<model::Doc>>)>,
    /// Hierarchy drag & drop.
    pub tree_drag: Option<u64>,
    pub tutorial: Option<crate::tutorial::Tutorial>,
    pub plugins: Vec<crate::plugins::Plugin>,
    pub community: crate::community::Community,
    pub accessibility_open: bool,
    pub review_open: bool,
    pub review_cache: Option<crate::review::ReviewCache>,
    pub themes_open: bool,
    pub updater: crate::updater::Updater,
    pub long_screenshot: bool,
    pub theme_name: String,
    /// Portrait view: `Some(full design)` while the portrait layout is being edited. In that case `doc` is the
    /// resolved portrait design (`Doc::resolved_for(Portrait)`) and edits are folded back into `real` as overrides.
    real: Option<Doc>,
    /// The working copy (`doc`) as it was when it was last folded into `real`.
    folded: Doc,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridSettings {
    pub show: bool,
    pub snap: bool,
    pub w: f32,
    pub h: f32,
    pub color: [u8; 4],
}

pub const SIZE_PRESETS: &[(&str, f32, f32)] = &[
    ("PC / console Full HD", 1920.0, 1080.0),
    ("PC HD", 1280.0, 720.0),
    ("PC 4K", 3840.0, 2160.0),
    ("Ultrawide 21:9", 2560.0, 1080.0),
    ("Phone portrait", 1080.0, 1920.0),
    ("Phone landscape", 1920.0, 1080.0),
    ("Tablet 4:3", 2048.0, 1536.0),
    ("Square", 1080.0, 1080.0),
];

/// Screens offered in test mode to check how the anchors adapt.
pub const SCREEN_PRESETS: &[(&str, f32, f32)] = &[
    ("Reference resolution", 0.0, 0.0),
    ("1280 × 720 (16:9)", 1280.0, 720.0),
    ("2560 × 1080 (21:9)", 2560.0, 1080.0),
    ("1024 × 768 (4:3)", 1024.0, 768.0),
    ("2732 × 2048 (iPad)", 2732.0, 2048.0),
    ("2400 × 1080 (phone landscape)", 2400.0, 1080.0),
    ("1080 × 2400 (phone portrait)", 1080.0, 2400.0),
    ("1080 × 1080 (square)", 1080.0, 1080.0),
];

/// Suggested file name of a project that was never saved.
pub const DEFAULT_PROJECT_NAME: &str = "proyecto.editorgui.json";

impl EditorApp {
    pub fn new(screenshot: Option<crate::Shot>) -> Self {
        let mut doc = model::template(0, 1920.0, 1080.0);
        lock_backgrounds(&mut doc);
        let first_button = doc.elements.iter().find(|e| e.kind == Kind::Button).map(|e| e.id);
        let settings = crate::library::Settings::load();
        crate::library::set_unity_project(&settings.unity_project);
        let data_fallback = crate::library::data_dir_is_fallback();
        let mut app = EditorApp {
            committed: doc.clone(),
            folded: doc.clone(),
            real: None,
            doc,
            sel: first_button.into_iter().collect(),
            undo: Default::default(),
            redo: Default::default(),
            tools: Default::default(),
            tutorial_resume: None,
            pending_copy: None,
            history_trim_notified: false,
            recovery: Default::default(),
            pending_action: None,
            settle: 3,
            zoom: 0.5,
            pan: Vec2::ZERO,
            fit_pending: true,
            drag: None,
            editing: None,
            editing_new: false,
            tab: Tab::Layers,
            drawer_open: true,
            inspector_open: true,
            layers_open: false,
            clipboard: Vec::new(),
            clipboard_ov: Vec::new(),
            portrait_src: Default::default(),
            portrait_new: Default::default(),
            guides: Vec::new(),
            drag_label: None,
            hover: None,
            dnd: None,
            dnd_ov: Vec::new(),
            export_open: false,
            export_tab: 0,
            img_open: false,
            hdr_level: 0,
            hdr_up_w: [0.0; 2],
            img_auto: None,
            img_fmt: crate::image_export::Fmt::Png,
            img_scale: 1.0,
            img_quality: 92,
            img_transparent: false,
            img_job: None,
            // Only a suggested name: the Save destination is decided by `recovery.bound`, never by the last project.
            project_path: DEFAULT_PROJECT_NAME.into(),
            status: "Ready. Drag elements onto the canvas, organise them in the Hierarchy and export to Unity.".into(),
            renaming: None,
            search: String::new(),
            canvas_rect: egui::Rect::NOTHING,
            screenshot,
            frame_no: 0,
            grid: GridSettings { show: false, snap: false, w: 60.0, h: 60.0, color: [0, 170, 255, 70] },
            rulers: true,
            preview: false,
            mc_code_open: false,
            mc_code_text: String::new(),
            mc_code_dirty: false,
            mc_code_msg: String::new(),
            mc_hover_slot: None,
            mc_dialog_values: Default::default(),
            mc_tex_open: false,
            mc_tex_sel: None,
            mc_tex_msg: String::new(),
            mc_page_rename: None,
            mc_picker_demo: None,
            preview_backup: None,
            preview_screen: None,
            console: Vec::new(),
            library: crate::library::Library::load(),
            settings,
            save_open: false,
            import_warnings: Vec::new(),
            detected_unity_project: None,
            template_name: String::new(),
            element_name: String::new(),
            template_thumbs: None,
            tree_drag: None,
            tutorial: None,
            plugins: crate::plugins::load_all(),
            community: crate::community::Community::new(),
            accessibility_open: false,
            review_open: false,
            review_cache: None,
            themes_open: false,
            updater: crate::updater::Updater::new(),
            long_screenshot: false,
            theme_name: String::new(),
        };
        if data_fallback {
            app.status = crate::i18n::tf("No application data folder was found: settings and recovery are stored in {}", &[&crate::library::root_dir().parent().map(|p| p.display().to_string()).unwrap_or_default()]);
        }
        app
    }

    // ------------------------------------------------------------------ undo

    // History is frozen in test mode: the document on screen is a throw-away copy.
    pub fn can_undo(&self) -> bool {
        !self.preview && !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.preview && !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        if self.preview {
            return;
        }
        self.fold();
        // Changes made while a field had focus are not a step yet: they are saved before undoing.
        if *self.real_doc() != self.committed {
            let cur = self.real_doc().clone();
            let prev = std::mem::replace(&mut self.committed, cur);
            self.undo.push(prev);
        }
        if let Some(prev) = self.undo.pop() {
            let cur = self.real_doc().clone();
            self.redo.push(cur);
            self.committed = prev.clone();
            self.load_full(prev);
            self.recovery.note_edit();
            self.after_history();
        }
    }

    pub fn redo(&mut self) {
        if self.preview {
            return;
        }
        if let Some(next) = self.redo.pop() {
            let cur = self.real_doc().clone();
            self.undo.push(cur);
            self.committed = next.clone();
            self.load_full(next);
            self.recovery.note_edit();
            self.after_history();
        }
    }

    fn after_history(&mut self) {
        self.sel.retain(|id| self.doc.get(*id).is_some());
        self.editing = None;
        self.drag = None;
        self.refresh_clean();
    }

    /// Fingerprint of the full design (what Save would write).
    pub fn doc_hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(self.doc_real()).unwrap_or_default().hash(&mut h);
        h.finish()
    }

    /// The design as it is now is the baseline of "unsaved changes" (just saved or opened).
    fn set_clean_baseline(&mut self) {
        self.recovery.saved_hash = Some(self.doc_hash());
    }

    /// Back at the saved design (undo / redo got there, or an edit was reverted): it is not dirty any more.
    fn refresh_clean(&mut self) {
        if self.recovery.saved_hash.is_some() && self.recovery.dirty() && self.recovery.is_saved_state(self.doc_hash()) {
            self.recovery.mark_saved();
        }
    }

    /// Edits that are not an undo step yet (a text field still has the focus). In test mode the design that counts
    /// is the one from before the test.
    pub fn pending_edits(&self) -> bool {
        self.settle == 0 && *self.doc_real() != self.committed
    }

    /// Called at the end of each frame: layout groups and text boxes are updated,
    /// then (when nothing is being dragged or typed) any change becomes one undo step.
    pub fn commit(&mut self, ctx: &egui::Context) {
        layout_texts(ctx, &mut self.doc);
        self.doc.apply_layouts();
        crate::mcdialogdoc::sync(&mut self.doc);
        let pointer = ctx.input(|i| i.pointer.any_down()) || self.drag.is_some();
        let focused = ctx.memory(|m| m.focused().is_some());
        if self.preview {
            // test-mode changes are thrown away on exit, but the real design is still autosaved
            let b = self.recovery.autosave_busy(pointer, focused, std::time::Instant::now());
            self.autosave_tick(b);
            return;
        }
        self.commit_state(pointer || focused);
        let b = self.recovery.autosave_busy(pointer, focused, std::time::Instant::now());
        self.autosave_tick(b);
    }

    /// The state half of [`commit`] (no egui): folds the portrait edits and records the undo step.
    pub fn commit_state(&mut self, busy: bool) {
        self.fold();
        if self.settle > 0 {
            self.settle -= 1;
            self.committed = self.real_doc().clone();
            if self.settle == 0 && self.recovery.saved_hash.is_some() && !self.recovery.dirty() {
                // the layouts settled after opening: this is the design "as saved" that undo can come back to
                self.set_clean_baseline();
            }
            return;
        }
        if self.doc.pixel_art && !busy {
            for e in &mut self.doc.elements {
                e.x = e.x.round();
                e.y = e.y.round();
                e.w = e.w.round().max(1.0);
                e.h = e.h.round().max(1.0);
            }
        }
        if !busy && *self.real_doc() != self.committed {
            let cur = self.real_doc().clone();
            let prev = std::mem::replace(&mut self.committed, cur);
            self.undo.push(prev);
            self.redo.clear();
            self.recovery.note_edit();
            self.note_history_trim();
            self.refresh_clean();
        }
    }

    /// Says once in the status bar that the oldest undo steps were dropped (step or memory budget).
    fn note_history_trim(&mut self) {
        let trimmed = self.undo.take_trimmed();
        if trimmed && !self.history_trim_notified {
            self.history_trim_notified = true;
            self.status = crate::i18n::t("History trimmed: the oldest undo steps were dropped");
        }
    }

    // ------------------------------------------------------------- portrait / landscape view

    /// The full design (landscape values + portrait overrides), whichever view is open.
    pub fn real_doc(&self) -> &Doc {
        self.real.as_ref().unwrap_or(&self.doc)
    }

    pub fn orientation(&self) -> Orientation {
        if self.real.is_some() { Orientation::Portrait } else { Orientation::Landscape }
    }

    /// Replaces the full design (undo / redo) keeping the current view when it still makes sense.
    fn load_full(&mut self, d: Doc) {
        if self.real.is_some() && d.portrait.is_some() {
            self.doc = d.resolved_for(Orientation::Portrait);
            self.folded = self.doc.clone();
            self.real = Some(d);
            self.settle = self.settle.max(1);
        } else {
            // Undo / redo keep the zoom; only a switch from the portrait view to landscape re-fits it.
            if self.real.take().is_some() {
                self.fit_pending = true;
            }
            self.doc = d;
        }
    }

    /// Leaves the portrait view (folding what was edited) without changing the design.
    fn leave_portrait(&mut self) {
        self.fold();
        if let Some(r) = self.real.take() {
            self.doc = r;
        }
    }

    /// Switch between editing the landscape and the portrait layout. Entering the portrait view creates the
    /// portrait layout (landscape height x width) when the design has none. The view only changes what is shown:
    /// the design is the same; edits in portrait are stored as per-element overrides.
    pub fn set_orientation(&mut self, o: Orientation) {
        if self.preview || o == self.orientation() {
            return;
        }
        self.drag = None;
        self.editing = None;
        match o {
            Orientation::Landscape => self.leave_portrait(),
            Orientation::Portrait => {
                let mut full = std::mem::take(&mut self.doc);
                if full.portrait.is_none() {
                    full.portrait = Some(crate::docext::PortraitLayout { width: full.height, height: full.width, overrides: Vec::new() });
                }
                self.doc = full.resolved_for(Orientation::Portrait);
                self.folded = self.doc.clone();
                self.real = Some(full);
                self.settle = self.settle.max(1);
            }
        }
        self.fit_pending = true;
        self.status = crate::i18n::t(if o == Orientation::Portrait { "Portrait view: edits are stored as overrides of the landscape layout" } else { "Landscape view" });
    }

    /// Folds the edits made on the working copy since the last fold into the full design.
    pub fn fold(&mut self) {
        if self.preview {
            return; // the working copy is a throw-away clone in test mode: it never reaches the real design
        }
        let Some(real) = self.real.as_mut() else { return };
        if self.settle > 0 {
            self.folded = self.doc.clone();
            return;
        }
        if self.doc != self.folded {
            fold_portrait_edit_with(real, &self.folded, &self.doc, &self.portrait_src, &self.portrait_new);
            self.folded = self.doc.clone();
        }
        self.portrait_src.clear();
        self.portrait_new.clear();
    }

    /// Edit the full design (landscape values, canvas, portrait layout...) from any view. In the portrait view the
    /// change is applied to the full design as one undo step and the working copy is rebuilt.
    pub fn edit_full(&mut self, f: impl FnOnce(&mut Doc)) {
        if self.real.is_none() {
            f(&mut self.doc);
            return;
        }
        self.fold();
        let mut real = self.real.take().unwrap_or_default();
        f(&mut real);
        real.prune_overrides();
        if real != self.committed {
            let prev = std::mem::replace(&mut self.committed, real.clone());
            self.undo.push(prev);
            self.redo.clear();
            self.recovery.note_edit();
            self.note_history_trim();
        }
        self.real = Some(Doc::default());
        self.load_full(real);
        if self.real.is_none() {
            // the portrait layout was removed: the working copy is the landscape design
            self.committed = self.doc.clone();
        }
    }

    /// Portrait view: drop the portrait overrides of these elements (they follow the landscape layout again).
    pub fn reset_to_landscape(&mut self, ids: &[u64]) {
        let ids = ids.to_vec();
        self.edit_full(move |d| {
            for id in &ids {
                d.clear_override(*id);
            }
        });
        self.status = crate::i18n::t("Back to the landscape layout");
    }

    /// Creates the portrait layout (landscape height x width) when the design has none.
    pub fn create_portrait_layout(&mut self) {
        self.edit_full(|d| {
            if d.portrait.is_none() {
                d.portrait = Some(crate::docext::PortraitLayout { width: d.height, height: d.width, overrides: Vec::new() });
            }
        });
    }

    /// Portrait reference resolution (from any view).
    pub fn set_portrait_size(&mut self, w: f32, h: f32) {
        if self.real.is_some() {
            self.resize_page(w, h);
            return;
        }
        self.edit_full(|d| {
            if let Some(p) = d.portrait.as_mut() {
                p.width = w;
                p.height = h;
            }
        });
    }

    /// Portrait overrides of an element (portrait view only).
    pub fn portrait_override(&self, id: u64) -> Option<&ElementOverride> {
        self.real.as_ref()?.override_of(id)
    }

    /// True when the element has portrait overrides (portrait view only).
    pub fn is_overridden(&self, id: u64) -> bool {
        self.real.as_ref().and_then(|r| r.override_of(id)).is_some()
    }

    // ------------------------------------------------------------- selection

    pub fn selected(&self) -> Vec<&Element> {
        self.doc.elements.iter().filter(|e| self.sel.contains(&e.id)).collect()
    }

    pub fn is_selected(&self, id: u64) -> bool {
        self.sel.contains(&id)
    }

    /// What a click on `id` selects: the outermost unselected "Container" (Empty)
    /// around it, unless `deep` (Ctrl) is held — like groups in a design editor.
    pub fn click_target(&self, id: u64, deep: bool) -> u64 {
        if deep {
            return id;
        }
        let mut t = id;
        for a in self.doc.ancestors(id) {
            let Some(e) = self.doc.get(a) else { break };
            if e.kind == Kind::Empty && !self.sel.contains(&a) && !e.locked {
                t = a;
            } else {
                break;
            }
        }
        t
    }

    pub fn select_only(&mut self, id: u64) {
        self.sel = vec![id];
    }

    pub fn toggle_select(&mut self, id: u64) {
        if self.sel.contains(&id) {
            self.sel.retain(|s| *s != id);
        } else {
            self.sel.push(id);
        }
    }

    /// Selected elements whose ancestors are not selected (what transforms act on).
    pub fn sel_top(&self) -> Vec<u64> {
        self.doc.top_level(&self.sel)
    }

    /// The frame drawn around the selection: the rotated box for one element,
    /// otherwise the axis-aligned bounds of everything selected.
    pub fn sel_frame(&self) -> Option<SelFrame> {
        let mut items = self.selected();
        if items.iter().any(|e| !e.locked) {
            items.retain(|e| !e.locked);
        }
        match items.len() {
            0 => None,
            1 => {
                let e = items[0];
                let [cx, cy] = e.center();
                Some(SelFrame { cx, cy, w: e.w, h: e.h, rot: e.rot })
            }
            _ => {
                let b = bounds(&items);
                Some(SelFrame { cx: (b[0] + b[2]) / 2.0, cy: (b[1] + b[3]) / 2.0, w: b[2] - b[0], h: b[3] - b[1], rot: 0.0 })
            }
        }
    }

    /// Container new elements go into: a single selected Panel / Container / ScrollView.
    pub fn insert_parent(&self) -> Option<u64> {
        if self.sel.len() != 1 {
            return None;
        }
        let e = self.doc.get(self.sel[0])?;
        matches!(e.kind, Kind::Panel | Kind::Empty | Kind::ScrollView).then_some(e.id)
    }

    // -------------------------------------------------------------- commands

    pub fn insert(&mut self, e: Element, at: Option<[f32; 2]>) {
        // Library / community elements may carry absurd values (1e9 px letter, NaN, control characters...).
        let mut e = crate::library::sanitize_items(std::slice::from_ref(&e)).into_iter().next().unwrap_or(e);
        e.parent = None;
        let parent = match at {
            Some(p) => self.container_at(p),
            None => self.insert_parent(),
        };
        let pf = self.doc.frame_of(parent);
        match at {
            Some([x, y]) => {
                e.x = x - e.w / 2.0;
                e.y = y - e.h / 2.0;
            }
            None => {
                let c = pf.to_world([0.0, 0.0]);
                e.x = c[0] - e.w / 2.0;
                e.y = c[1] - e.h / 2.0;
                let mut n = 0;
                while n < 20 && self.doc.elements.iter().any(|o| (o.x - e.x).abs() < 1.0 && (o.y - e.y).abs() < 1.0) {
                    e.x += 30.0;
                    e.y += 30.0;
                    n += 1;
                }
            }
        }
        e.rot = (pf.rot + e.rot) % 360.0;
        e.group = None;
        e.parent = parent;
        let kind = e.kind;
        let id = self.doc.add(e);
        if self.real.is_some() {
            self.portrait_new.insert(id);
        }
        self.doc.normalize();
        if let Some(el) = self.doc.get_mut(id) {
            if el.name.is_empty() || el.name == kind.label() {
                el.name = format!("{} {}", kind.label(), id);
            }
        }
        self.sel = vec![id];
        let pname = parent.and_then(|p| self.doc.get(p)).map(|p| format!(" inside “{}”", p.name)).unwrap_or_default();
        self.status = crate::i18n::tf("Added: {}{}", &[&crate::i18n::t(kind.label()), &pname]);
    }

    /// Topmost Panel / Container / ScrollView under a page point (drop target).
    pub fn container_at(&self, p: [f32; 2]) -> Option<u64> {
        self.doc
            .elements
            .iter()
            .rev()
            .find(|e| matches!(e.kind, Kind::Panel | Kind::Empty | Kind::ScrollView) && self.doc.shown(e.id) && !e.locked && e.contains(p[0], p[1], 0.0))
            .map(|e| e.id)
    }

    pub fn delete_selection(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        let of: Vec<u64> = self.sel_top().into_iter().filter(|id| !self.doc.get(*id).map(|e| e.locked).unwrap_or(true)).collect();
        let n = of.len();
        self.doc.remove_subtrees(&of);
        self.sel.retain(|id| self.doc.get(*id).is_some());
        self.sel.clear();
        self.editing = None;
        self.status = crate::i18n::tf("Deleted {} element(s) with their contents (locked ones are kept)", &[&n.to_string()]);
    }

    pub fn duplicate_selection(&mut self, offset: f32) {
        let tops = self.sel_top();
        if tops.is_empty() {
            return;
        }
        let mut new_ids = Vec::new();
        // one pass over the whole document: the copies are appended and the order fixed once at the end
        let cmap = self.doc.child_map();
        let idx = self.doc.index_map();
        let mut placed: Vec<(Option<u64>, u64, Vec<u64>)> = Vec::new(); // (parent, original, new roots)
        for t in tops {
            let parent = self.doc.parent_of(t);
            let mut items: Vec<Element> = Doc::subtree_in(&cmap, t).iter().filter_map(|i| idx.get(i).map(|k| self.doc.elements[*k].clone())).collect();
            if let Some(first) = items.first_mut() {
                first.parent = None;
            }
            for e in items.iter_mut() {
                e.x += offset;
                e.y += offset;
                e.locked = false;
            }
            if let Some(first) = items.first_mut() {
                first.name = format!("{} (copia)", first.name);
            }
            let (roots, map) = self.doc.insert_items_raw(&items, parent);
            if self.real.is_some() {
                // portrait view: the copies start from the landscape values of what they were copied from
                self.portrait_src.extend(map.iter().map(|(old, new)| (*new, *old)));
            } else if self.doc.portrait.is_some() {
                let ovs = self.doc.overrides_of(&map.keys().copied().collect::<Vec<_>>());
                self.doc.copy_overrides(&ovs, &map, offset, offset);
            }
            placed.push((parent, t, roots.clone()));
            new_ids.extend(roots);
        }
        // place each copy right after its original among the siblings
        let all_roots: HashSet<u64> = new_ids.iter().copied().collect();
        let mut orders: Vec<(Option<u64>, Vec<u64>)> = Vec::new();
        let mut parents: Vec<Option<u64>> = Vec::new();
        for (p, _, _) in &placed {
            if !parents.contains(p) {
                parents.push(*p);
            }
        }
        let cm = self.doc.child_map();
        for p in parents {
            let mut sibs: Vec<u64> = cm.get(&p).map(|v| v.iter().copied().filter(|s| !all_roots.contains(s)).collect()).unwrap_or_default();
            let mut after: HashMap<u64, Vec<u64>> = HashMap::new();
            for (pp, t, roots) in &placed {
                if *pp == p {
                    after.entry(*t).or_default().extend(roots.iter().copied());
                }
            }
            let mut out = Vec::with_capacity(sibs.len() + all_roots.len());
            for s in sibs.drain(..) {
                out.push(s);
                if let Some(r) = after.remove(&s) {
                    out.extend(r);
                }
            }
            for (_, r) in after {
                out.extend(r);
            }
            orders.push((p, out));
        }
        self.doc.normalize_orders(&orders);
        self.sel = new_ids;
        self.status = crate::i18n::t("Duplicated (with its contents)");
    }

    pub fn copy(&mut self) {
        // Ctrl+C with nothing selected keeps what is on the clipboard.
        let copied = self.doc.collect_subtrees(&self.sel);
        if copied.is_empty() {
            return;
        }
        self.clipboard = copied;
        let ids: Vec<u64> = self.clipboard.iter().map(|e| e.id).collect();
        self.clipboard_ov = self.real_doc().overrides_of(&ids);
        if !self.clipboard.is_empty() {
            self.status = crate::i18n::tf("Copied {} element(s)", &[&self.doc.top_level(&self.sel).len().to_string()]);
        }
    }

    pub fn paste(&mut self) {
        if self.clipboard.is_empty() {
            return;
        }
        for e in self.clipboard.iter_mut() {
            e.x += 40.0;
            e.y += 40.0;
        }
        let items = self.clipboard.clone();
        let mut parent = self.insert_parent();
        if let Some(p) = parent {
            if items.iter().any(|e| e.id == p) || self.doc.ancestors(p).iter().any(|a| items.iter().any(|e| e.id == *a)) {
                parent = self.doc.parent_of(p);
            }
        }
        let (roots, map) = self.doc.insert_items_map(&items, parent);
        self.sel = roots;
        if self.real.is_some() {
            self.portrait_src.extend(map.iter().filter(|(old, _)| self.real.as_ref().is_some_and(|r| r.get(**old).is_some())).map(|(old, new)| (*new, *old)));
        } else if self.doc.portrait.is_some() {
            let ovs = std::mem::take(&mut self.clipboard_ov);
            self.doc.copy_overrides(&ovs, &map, 40.0, 40.0);
            self.clipboard_ov = ovs;
        }
        self.doc.sanitize();
        self.status = crate::i18n::t("Pasted");
    }

    /// Wrap the selection in a new "Container" (an empty RectTransform), like grouping in Unity.
    pub fn group_selection(&mut self) {
        // A locked element inside a new (unlocked) Container could be moved or deleted along with it.
        let tops: Vec<u64> = self.sel_top().into_iter().filter(|i| !self.doc.get(*i).map(|e| e.locked).unwrap_or(true)).collect();
        if tops.is_empty() {
            return;
        }
        let parent = self.doc.parent_of(tops[0]);
        let items: Vec<&Element> = tops.iter().filter_map(|i| self.doc.get(*i)).collect();
        let b = bounds(&items);
        let mut g = Element::new(0, Kind::Empty);
        g.name = format!("Group {}", self.doc.next_id);
        g.x = b[0];
        g.y = b[1];
        g.w = (b[2] - b[0]).max(1.0);
        g.h = (b[3] - b[1]).max(1.0);
        g.parent = parent;
        let gid = self.doc.add(g);
        if self.real.is_some() {
            self.portrait_new.insert(gid);
        }
        let mut sibs: Vec<u64> = self.doc.children(parent).into_iter().filter(|s| *s != gid).collect();
        let at = sibs.iter().position(|s| *s == tops[0]).unwrap_or(sibs.len());
        sibs.insert(at, gid);
        self.doc.set_sibling_order(parent, &sibs);
        for t in &tops {
            if let Some(e) = self.doc.get_mut(*t) {
                e.parent = Some(gid);
            }
        }
        self.doc.set_sibling_order(Some(gid), &tops);
        self.sel = vec![gid];
        self.status = crate::i18n::t("Grouped into a Container (empty RectTransform in Unity)");
    }

    /// Remove selected "Containers", keeping their children where they are.
    pub fn ungroup_selection(&mut self) {
        let mut freed = Vec::new();
        for id in self.sel.clone() {
            let Some(e) = self.doc.get(id) else { continue };
            if e.kind != Kind::Empty || e.locked {
                continue;
            }
            let parent = self.doc.parent_of(id);
            let kids = self.doc.children(Some(id));
            let mut sibs = self.doc.children(parent);
            let at = sibs.iter().position(|s| *s == id).unwrap_or(sibs.len());
            sibs.retain(|s| *s != id);
            for (k, c) in kids.iter().enumerate() {
                sibs.insert((at + k).min(sibs.len()), *c);
                if let Some(ce) = self.doc.get_mut(*c) {
                    ce.parent = parent;
                }
            }
            self.doc.elements.retain(|x| x.id != id);
            self.doc.set_sibling_order(parent, &sibs);
            freed.extend(kids);
        }
        freed.retain(|id| self.doc.get(*id).is_some());
        if !freed.is_empty() {
            self.sel = freed;
            self.status = crate::i18n::t("Ungrouped");
        } else {
            self.status = crate::i18n::t("Select a Container to ungroup");
        }
    }

    pub fn selection_grouped(&self) -> bool {
        self.sel.len() == 1 && self.doc.get(self.sel[0]).map(|e| e.kind == Kind::Empty).unwrap_or(false)
    }

    /// Move the selection out of its parent (one level up), keeping its place on the page.
    pub fn unparent_selection(&mut self) {
        for id in self.sel_top() {
            if let Some(p) = self.doc.parent_of(id) {
                let gp = self.doc.parent_of(p);
                let idx = self.doc.children(gp).iter().position(|s| *s == p).map(|i| i + 1);
                self.doc.reparent(id, gp, idx);
            }
        }
        self.status = crate::i18n::t("Moved up one level in the hierarchy");
    }

    pub fn toggle_lock(&mut self) {
        let sel = self.sel.clone();
        let any_unlocked = self.selected().iter().any(|e| !e.locked);
        for e in self.doc.elements.iter_mut().filter(|e| sel.contains(&e.id)) {
            e.locked = any_unlocked;
        }
        self.status = crate::i18n::t(if any_unlocked { "Locked: it can't be moved or deleted" } else { "Unlocked" });
    }

    /// Move the selection among its siblings. `to_front`: Some(true) last (drawn on top), Some(false) first.
    pub fn reorder(&mut self, to_front: Option<bool>, step: i32) {
        let mut tops = self.sel_top();
        // Moving forward (or to the back, inserting at 0) is traversed in reverse: so two adjacent siblings do not cancel out.
        if step > 0 || to_front == Some(false) {
            tops.reverse();
        }
        for id in tops {
            let parent = self.doc.parent_of(id);
            let mut sibs = self.doc.children(parent);
            let Some(i) = sibs.iter().position(|s| *s == id) else { continue };
            sibs.remove(i);
            let j = match to_front {
                Some(true) => sibs.len(),
                Some(false) => 0,
                None => (i as i32 + step).clamp(0, sibs.len() as i32) as usize,
            };
            sibs.insert(j, id);
            self.doc.set_sibling_order(parent, &sibs);
        }
    }

    /// Hierarchy drag & drop.
    pub fn drop_in_tree(&mut self, id: u64, target: Drop) {
        let ok = match target {
            Drop::Root => self.doc.reparent(id, None, None),
            Drop::Into(p) => self.doc.reparent(id, Some(p), None),
            Drop::Before(t) | Drop::After(t) => {
                if t == id {
                    return;
                }
                let parent = self.doc.parent_of(t);
                let sibs: Vec<u64> = self.doc.children(parent).into_iter().filter(|s| *s != id).collect();
                let i = sibs.iter().position(|s| *s == t).unwrap_or(sibs.len());
                let at = if matches!(target, Drop::After(_)) { i + 1 } else { i };
                self.doc.reparent(id, parent, Some(at))
            }
        };
        if ok {
            if let Drop::Into(p) = target {
                if let Some(pe) = self.doc.get_mut(p) {
                    pe.collapsed = false;
                }
            }
            self.status = crate::i18n::t("Hierarchy updated (the on-screen position is kept)");
        } else {
            self.status = crate::i18n::t("An element can't be placed inside itself");
        }
    }

    /// Align selection: axis 0 = horizontal, 1 = vertical; where 0 = start, 1 = centre, 2 = end.
    /// One element aligns to its parent, several align to their common bounds.
    pub fn align(&mut self, axis: usize, where_: usize) {
        let tops = self.sel_top();
        if tops.is_empty() {
            return;
        }
        let refb = if tops.len() == 1 {
            self.doc.parent_frame(tops[0]).aabb()
        } else {
            bounds(&tops.iter().filter_map(|i| self.doc.get(*i)).collect::<Vec<_>>())
        };
        for id in tops {
            let Some(e) = self.doc.get(id) else { continue };
            if e.locked {
                continue;
            }
            let b = e.aabb();
            let (lo, hi, rlo, rhi) = if axis == 0 { (b[0], b[2], refb[0], refb[2]) } else { (b[1], b[3], refb[1], refb[3]) };
            let target = match where_ {
                0 => rlo,
                2 => rhi - (hi - lo),
                _ => (rlo + rhi) / 2.0 - (hi - lo) / 2.0,
            };
            let d = target - lo;
            if axis == 0 { self.doc.translate_subtree(id, d, 0.0) } else { self.doc.translate_subtree(id, 0.0, d) }
        }
    }

    pub fn distribute(&mut self, axis: usize) {
        // Locked elements do not move (same as with the arrow keys).
        let mut items: Vec<Element> = self.sel_top().iter().filter_map(|i| self.doc.get(*i).cloned()).filter(|e| !e.locked).collect();
        if items.len() < 3 {
            return;
        }
        let key = |e: &Element| {
            let b = e.aabb();
            if axis == 0 { b[0] } else { b[1] }
        };
        items.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal));
        let sizes: Vec<f32> = items
            .iter()
            .map(|e| {
                let b = e.aabb();
                if axis == 0 { b[2] - b[0] } else { b[3] - b[1] }
            })
            .collect();
        let all = bounds(&items.iter().collect::<Vec<_>>());
        let (lo, hi) = if axis == 0 { (all[0], all[2]) } else { (all[1], all[3]) };
        let gap = (hi - lo - sizes.iter().sum::<f32>()) / (items.len() - 1) as f32;
        let mut cursor = lo;
        for (it, s) in items.iter().zip(sizes) {
            let d = cursor - key(it);
            if axis == 0 { self.doc.translate_subtree(it.id, d, 0.0) } else { self.doc.translate_subtree(it.id, 0.0, d) }
            cursor += s + gap;
        }
    }

    pub fn nudge(&mut self, dx: f32, dy: f32) {
        for id in self.sel_top() {
            if !self.doc.get(id).map(|e| e.locked).unwrap_or(true) {
                self.doc.translate_subtree(id, dx, dy);
            }
        }
    }

    /// Set the box of an element from the inspector; children follow their anchors.
    pub fn set_frame(&mut self, id: u64, f: Frame) {
        self.doc.set_frame_keep_children(id, &f);
    }

    pub fn load_template(&mut self, i: usize) {
        self.set_preview(false);
        self.leave_portrait();
        let mut d = model::template_with_portrait(i, self.doc.width, self.doc.height);
        lock_backgrounds(&mut d);
        self.doc = d;
        self.unbind_design();
        self.sel.clear();
        self.editing = None;
        self.fit_pending = true;
        self.status = crate::i18n::tf("Template applied: {} (Ctrl+Z to undo)", &[&model::template_label(i)]);
    }

    /// The open design is no longer a project file: a template, a recovered or an imported design. Save asks for a new
    /// file (Save as…) instead of overwriting whatever project was open before.
    fn unbind_design(&mut self) {
        self.recovery_flush();
        if !self.recovery.dirty() {
            // the old design was saved (or its changes were discarded): its recovery copy is no longer needed
            crate::recovery::remove(&self.recovery.dir, &self.recovery.key());
        }
        self.recovery.bound = None;
        self.recovery.saved_hash = None;
        self.recovery.discard_ok = false;
        self.project_path = DEFAULT_PROJECT_NAME.into();
        self.recovery.note_edit();
    }

    /// Runs `a` now when nothing would be lost; otherwise asks "Save / Discard / Cancel" first and runs it afterwards.
    /// Returns true when it ran immediately.
    pub fn guard(&mut self, a: Pending) -> bool {
        if self.has_unsaved_changes() {
            self.pending_action = Some(a);
            self.recovery.close_prompt = true;
            return false;
        }
        self.run_pending(a);
        true
    }

    fn run_pending(&mut self, a: Pending) {
        match a {
            Pending::Template(i) => self.load_template(i),
            Pending::UserTemplate(d) => self.load_user_template(&d),
            Pending::Open(p) => {
                self.project_path = p;
                self.open_project();
            }
            Pending::Import(p) => self.import_unity_path(&p),
        }
    }

    /// The project file Save writes to: only the one the open design is bound to (opened from, or saved to), else None.
    pub fn save_target(&self) -> Option<String> {
        self.recovery.bound.clone().filter(|p| !p.trim().is_empty())
    }

    /// Save (Ctrl+S, File > Save, the Save button): writes to the project the design is bound to, or asks where
    /// (Save as…) when it was never saved. Never decided by a remembered path.
    pub fn save_current(&mut self) {
        match self.save_target() {
            Some(p) => {
                self.project_path = p;
                self.save_project();
            }
            None => self.save_project_as(),
        }
    }

    /// Change the reference resolution: every element keeps its anchors (like Unity).
    pub fn resize_page(&mut self, w: f32, h: f32) {
        let old = self.doc.page_frame();
        self.doc.width = w;
        self.doc.height = h;
        self.doc.reapply_children(None, old);
        self.doc.apply_layouts();
        self.fit_pending = true;
        self.status = crate::i18n::tf("Reference resolution: {} × {} (elements follow their anchors)", &[&w.to_string(), &h.to_string()]);
    }

    fn remember_project(&mut self) {
        self.settings.last_project_file = self.project_path.clone();
        self.settings.save();
    }

    /// Makes the edits that are not an undo step yet (a text field still has the focus) one, so that what is about to be
    /// saved is also what the history considers committed.
    fn commit_pending(&mut self) {
        self.fold();
        if self.settle == 0 && *self.doc_real() != self.committed {
            let cur = self.doc_real().clone();
            let prev = std::mem::replace(&mut self.committed, cur);
            self.undo.push(prev);
            self.redo.clear();
            self.note_history_trim();
        }
    }

    pub fn save_project(&mut self) {
        self.commit_pending();
        match serde_json::to_string_pretty(self.doc_real()).map_err(|e| e.to_string()).and_then(|s| crate::library::write_atomic(std::path::Path::new(&self.project_path), s.as_bytes()).map_err(|e| e.to_string())) {
            Ok(()) => {
                crate::library::clean_tmp_orphans(std::path::Path::new(&self.project_path), crate::library::TMP_ORPHAN_AGE);
                self.status = crate::i18n::tf("Project saved to {}", &[&self.project_path]);
                self.recovery_after_save();
                self.remember_project();
            }
            Err(e) => self.status = crate::i18n::tf("Could not save: {}", &[&e.to_string()]),
        }
    }

    pub fn open_project(&mut self) {
        match crate::library::read_project_text(std::path::Path::new(&self.project_path)).and_then(|s| Doc::from_json_str(&s)) {
            Ok(d) => {
                self.set_preview(false);
                crate::library::set_design_folder(std::path::Path::new(&self.project_path));
                crate::library::clean_tmp_orphans(std::path::Path::new(&self.project_path), crate::library::TMP_ORPHAN_AGE);
                self.real = None;
                self.doc = d;
                // A different document: undo must not bring the previous one back.
                self.undo.clear();
                self.redo.clear();
                self.committed = self.doc.clone();
                self.settle = 3;
                self.sel.clear();
                self.editing = None;
                self.drag = None;
                self.fit_pending = true;
                self.recovery.bound = Some(self.project_path.clone());
                self.recovery.discard_ok = false;
                self.recovery.reset();
                self.set_clean_baseline();
                self.status = format!("{} {}", crate::i18n::t("Project opened:"), self.project_path);
                self.remember_project();
                // LIENZO_SELECT=<element id>: start with that element selected (screenshots and tests).
                if let Some(id) = std::env::var("LIENZO_SELECT").ok().and_then(|v| v.parse::<u64>().ok()) {
                    if self.doc.get(id).is_some() {
                        self.sel = vec![id];
                    }
                }
                // LIENZO_START_PORTRAIT=1: start in the portrait view (screenshots and tests).
                if std::env::var("LIENZO_START_PORTRAIT").map(|v| v == "1").unwrap_or(false) {
                    self.set_orientation(Orientation::Portrait);
                }
            }
            Err(e) => self.status = crate::i18n::tf("Could not open: {}", &[&e.to_string()]),
        }
    }

    // ------------------------------------------------------------- library / uploads

    fn report(&mut self, what: &str, results: Vec<Result<String, String>>) {
        let ok = results.iter().filter(|r| r.is_ok()).count();
        let errs: Vec<String> = results.into_iter().filter_map(|r| r.err()).collect();
        self.status = if errs.is_empty() {
            crate::i18n::tf("{}: {} added to your library", &[what, &ok.to_string()])
        } else {
            crate::i18n::tf("{}: {} added, {} failed ({})", &[what, &ok.to_string(), &errs.len().to_string(), &errs.join("; ")])
        };
    }

    pub fn upload_images(&mut self) {
        let Some(files) = rfd::FileDialog::new().set_title("Upload images").add_filter("Images", crate::library::IMAGE_EXTS).pick_files() else { return };
        let r = files.iter().map(|f| self.library.add_image(f)).collect();
        self.report("Images", r);
    }

    /// Imports every picture of a ZIP file or folder (for example a ForgeGUI export).
    pub fn import_pack(&mut self, folder: bool) {
        let dialog = rfd::FileDialog::new().set_title(crate::i18n::t("Import an image pack (ForgeGUI or any ZIP / folder of pictures)"));
        let picked = if folder { dialog.pick_folder() } else { dialog.add_filter("ZIP", &["zip"]).pick_file() };
        let Some(src) = picked else { return };
        self.status = match self.library.add_pack(&src) {
            Ok(r) if r.skipped.is_empty() => crate::i18n::tf("{} pictures imported into your library", &[&r.added.len().to_string()]),
            Ok(r) => crate::i18n::tf("{} pictures imported, {} skipped ({})", &[&r.added.len().to_string(), &r.skipped.len().to_string(), &r.skipped[0]]),
            Err(e) => crate::i18n::tf("Could not import the pack: {}", &[&e]),
        };
    }

    pub fn upload_elements(&mut self) {
        let mut exts: Vec<&str> = crate::library::IMAGE_EXTS.to_vec();
        exts.push("json");
        let Some(files) = rfd::FileDialog::new()
            .set_title("Upload elements (PNG images with transparency or .json elements)")
            .add_filter("Elements", &exts)
            .pick_files()
        else {
            return;
        };
        let r = files.iter().map(|f| self.library.add_element_file(f)).collect();
        self.report("Elements", r);
    }

    pub fn upload_templates(&mut self) {
        let Some(files) = rfd::FileDialog::new().set_title("Upload templates (.json from this editor)").add_filter("Templates", &["json"]).pick_files() else { return };
        let r = files.iter().map(|f| self.library.add_template_file(f)).collect();
        self.report("Templates", r);
    }

    pub fn add_fonts(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title("Add fonts (.ttf / .otf)").add_filter("Fonts", crate::library::FONT_EXTS);
        if cfg!(target_os = "windows") {
            dialog = dialog.set_directory("C:/Windows/Fonts");
        }
        let Some(files) = dialog.pick_files() else { return };
        let mut r = Vec::new();
        for f in files {
            r.push(crate::library::add_font_file(&f).map(|(name, bytes, path)| {
                crate::render::add_font(ctx, &name, bytes, path);
                name
            }));
        }
        self.report("Fonts", r);
    }

    pub fn insert_library_image(&mut self, file: &str, at: Option<[f32; 2]>) {
        let (w, h) = crate::library::image_size(&crate::library::resolve_image(file)).unwrap_or((400, 300));
        let max = (self.doc.width.min(self.doc.height) * 0.5).max(100.0);
        let e = crate::library::image_element(file, w, h, max);
        self.insert(e, at);
    }

    /// Puts a picture (RGBA) from the clipboard into the library and uses it: it replaces the sprite of the selected
    /// Image element, or becomes a new Image element.
    pub fn paste_image_data(&mut self, w: u32, h: u32, rgba: &[u8]) {
        let file = match self.library.add_pasted_image(w, h, rgba) {
            Ok(f) => f,
            Err(e) => {
                self.status = crate::i18n::tf("Could not paste the image: {}", &[&crate::i18n::t(&e)]);
                return;
            }
        };
        let target = (self.sel.len() == 1).then(|| self.sel[0]).filter(|i| self.doc.get(*i).is_some_and(|e| e.kind == Kind::Image && !e.locked));
        if let Some(el) = target.and_then(|i| self.doc.get_mut(i)) {
            el.image = file;
            self.status = crate::i18n::t("Image pasted into the selected element and saved in your library");
        } else {
            self.insert_library_image(&file, None);
            self.status = crate::i18n::t("Image pasted and saved in your library");
        }
    }

    /// Reads the picture on the system clipboard and uses it (button «Paste image» and Ctrl+V).
    pub fn paste_image_from_clipboard(&mut self) {
        match crate::library::read_clipboard_image() {
            Some((w, h, rgba)) => self.paste_image_data(w, h, &rgba),
            None => self.status = crate::i18n::t("The clipboard has no image. Copy an image first (for example «Copy image» in your browser)"),
        }
    }

    /// Insert a saved library element (one or more elements, with their hierarchy).
    #[allow(dead_code)]
    pub fn insert_items(&mut self, items: &[Element], at: Option<[f32; 2]>) {
        self.insert_items_with(items, &[], at);
    }

    /// [`EditorApp::insert_items`] that also carries the portrait overrides of the elements (library elements saved
    /// from a design with a portrait layout): they are copied to the new ids when this design has a portrait layout.
    pub fn insert_items_with(&mut self, items: &[Element], overrides: &[ElementOverride], at: Option<[f32; 2]>) {
        if items.is_empty() {
            return;
        }
        // Untrusted: cleaned before anything is measured (NaN would poison the bounds).
        let items = crate::library::sanitize_items(items);
        let items = &items[..];
        let b = bounds(&items.iter().collect::<Vec<_>>());
        let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
        let parent = match at {
            Some(p) => self.container_at(p),
            None => self.insert_parent(),
        };
        let (cx, cy) = match at {
            Some(p) => (p[0], p[1]),
            None => {
                let c = self.doc.frame_of(parent);
                (c.cx, c.cy)
            }
        };
        let mut items = items.to_vec();
        for e in items.iter_mut() {
            e.x = cx - bw / 2.0 + (e.x - b[0]);
            e.y = cy - bh / 2.0 + (e.y - b[1]);
            e.locked = false;
        }
        // several loose elements arrive wrapped in a Container
        let ids: Vec<u64> = items.iter().map(|e| e.id).collect();
        let loose = items.iter().filter(|e| e.parent.map(|p| !ids.contains(&p)).unwrap_or(true)).count();
        if loose > 1 {
            let mut g = Element::new(u64::MAX, Kind::Empty);
            g.name = "Grupo".into();
            g.x = cx - bw / 2.0;
            g.y = cy - bh / 2.0;
            g.w = bw.max(1.0);
            g.h = bh.max(1.0);
            for e in items.iter_mut() {
                if e.parent.map(|p| !ids.contains(&p)).unwrap_or(true) {
                    e.parent = Some(u64::MAX);
                }
            }
            items.insert(0, g);
        }
        let (roots, map) = self.doc.insert_items_map(&items, parent);
        self.sel = roots;
        if self.real.is_none() && self.doc.portrait.is_some() && !overrides.is_empty() {
            let (dx, dy) = (cx - bw / 2.0 - b[0], cy - bh / 2.0 - b[1]);
            self.doc.copy_overrides(overrides, &map, dx, dy);
        }
        // What arrives from the library or the community may carry absurd values (1e9 px letter, NaN…).
        self.doc.sanitize();
        self.status = crate::i18n::t("Element from your library added");
    }

    pub fn save_selection_as_element(&mut self, name: &str) {
        let items = self.doc.collect_subtrees(&self.sel);
        let name = if name.trim().is_empty() { items.first().map(|e| e.name.clone()).unwrap_or_else(|| "Element".into()) } else { name.trim().to_string() };
        let ids: Vec<u64> = items.iter().map(|e| e.id).collect();
        let ovs = self.real_doc().overrides_of(&ids);
        match self.library.save_element_with(&name, &items, &ovs) {
            Ok(_) => self.status = crate::i18n::tf("“{}” saved to My elements", &[&name]),
            Err(e) => self.status = crate::i18n::tf("Could not save the element: {}", &[&e.to_string()]),
        }
    }

    pub fn save_as_template(&mut self, name: &str) {
        self.fold();
        let name = if name.trim().is_empty() { self.doc.title.clone() } else { name.trim().to_string() };
        let doc = self.doc_real().clone();
        match self.library.save_template(&name, &doc) {
            Ok(_) => self.status = crate::i18n::tf("Template “{}” saved (Templates tab › My templates)", &[&name]),
            Err(e) => self.status = crate::i18n::tf("Could not save the template: {}", &[&e.to_string()]),
        }
    }

    pub fn load_user_template(&mut self, doc: &Doc) {
        self.set_preview(false);
        self.leave_portrait();
        let mut d = doc.clone();
        d.migrate_groups();
        lock_backgrounds(&mut d);
        self.doc = d;
        self.unbind_design();
        self.sel.clear();
        self.editing = None;
        self.fit_pending = true;
        self.status = crate::i18n::tf("Template applied: {} (Ctrl+Z to undo)", &[&doc.title]);
    }

    pub fn save_project_as(&mut self) {
        let name = format!("{}.editorgui.json", self.doc.title.trim());
        if let Some(path) = rfd::FileDialog::new().set_title("Save project").set_file_name(&name).add_filter("Proyecto", &["json"]).save_file() {
            self.project_path = path.to_string_lossy().to_string();
            self.save_project();
        }
    }

    /// «Import from Unity…»: a `.prefab` (uGUI) or a Lienzo `Designs/*.json` becomes a new, unsaved design.
    pub fn import_unity_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new().set_title("Import from Unity").add_filter("Unity UI", &["prefab", "json"]).pick_file() else { return };
        self.guard(Pending::Import(path));
    }

    /// Imports the file as a new, unsaved design (see [`EditorApp::import_unity_dialog`]).
    pub fn import_unity_path(&mut self, path: &std::path::Path) {
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("psd")) {
            self.import_psd_path(path);
            return;
        }
        let path = path.to_path_buf();
        match crate::unity_import::import_file(&path) {
            Ok(imp) => {
                // The file was opened by the user from disk: absolute image paths are allowed.
                crate::library::set_trusted_source(true);
                // Images resolve against the project that holds the imported file (this session only);
                // the saved setting is only filled when it was empty, and the status line says which root was found.
                let detected = crate::library::find_unity_project(&path).map(|r| r.to_string_lossy().to_string());
                match &detected {
                    Some(root) => {
                        crate::library::set_unity_project(root);
                        if self.settings.unity_project.is_empty() {
                            self.settings.unity_project = root.clone();
                            self.settings.save();
                        }
                    }
                    None => crate::library::set_unity_project(&self.settings.unity_project),
                }
                crate::library::set_design_folder(&path);
                self.detected_unity_project = detected;
                self.set_preview(false);
                self.leave_portrait();
                self.doc = imp.doc;
                self.unbind_design();
                self.sel.clear();
                self.editing = None;
                self.fit_pending = true;
                let n = imp.warnings.len();
                self.import_warnings = imp.warnings.iter().map(|w| crate::unity_import::clean_msg(w)).collect();
                self.status = crate::i18n::tf("Imported {} ({} warnings). Save it as a project to keep it.", &[&crate::unity_import::clean_msg(&path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), &n.to_string()]);
                if let Some(root) = &self.detected_unity_project {
                    self.status = format!("{} {}", self.status, crate::i18n::tf("Unity project detected: {}", &[&crate::unity_import::clean_msg(root)]));
                }
            }
            Err(e) => self.status = crate::i18n::tf("Could not import: {}", &[&e]),
        }
    }

    /// «Import PSD…»: the layers of a PSD (Photopea, PhotoCraft...) become a new, unsaved design.
    pub fn import_psd_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new().set_title("Import PSD").add_filter("PSD", &["psd"]).pick_file() else { return };
        self.guard(Pending::Import(path));
    }

    fn import_psd_path(&mut self, path: &std::path::Path) {
        match crate::psd_design::import(path) {
            Ok((doc, warnings)) => {
                self.library.refresh();
                self.set_preview(false);
                self.leave_portrait();
                self.doc = doc;
                self.unbind_design();
                self.sel.clear();
                self.editing = None;
                self.fit_pending = true;
                let n = warnings.len();
                self.import_warnings = warnings;
                let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.status = crate::i18n::tf("Imported {} ({} warnings). Save it as a project to keep it.", &[&name, &n.to_string()]);
            }
            Err(e) => self.status = crate::i18n::tf("Could not import: {}", &[&e]),
        }
    }

    pub fn open_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new().set_title("Open project").add_filter("Proyecto", &["json"]).pick_file() {
            self.guard(Pending::Open(path.to_string_lossy().to_string()));
        }
    }

    // ------------------------------------------------------------- test mode / code

    /// The design that is saved or exported: in test mode, the one from before the test (clicks do not count).
    pub fn doc_real(&self) -> &Doc {
        if let Some(r) = &self.real {
            return r; // portrait view: the full design (the working copy is a resolved view of it)
        }
        self.preview_backup.as_ref().filter(|_| self.preview).unwrap_or(&self.doc)
    }

    /// Enter or leave test mode. Changes made by click code are undone on exit.
    pub fn set_preview(&mut self, on: bool) {
        if on && !self.preview {
            self.preview_backup = Some(self.doc.clone());
            self.preview = true;
            self.sel.clear();
            self.editing = None;
            self.drag = None;
            self.fit_pending = true;
            if crate::mcdialogdoc::is_dialog(&self.doc) {
                self.mc_dialog_values = crate::mcdialogdoc::initial_values(&self.doc);
                self.console.push(crate::i18n::t("▶ Try it: change the inputs and press the buttons. Nothing is run."));
            } else if crate::mcprofile::of_doc(&self.doc).is_some() {
                self.console.push(crate::i18n::t("▶ Try it: hover the slots to see their tooltips, click the ones with an action."));
            } else {
                self.console.push("▶ Test mode: click the elements with ⚡ to run their code.".into());
            }
            self.status = crate::i18n::t("Test mode on · Esc to go back to editing");
        } else if !on && self.preview {
            if let Some(d) = self.preview_backup.take() {
                self.doc = d;
            }
            self.preview = false;
            self.fit_pending = true;
            self.status = crate::i18n::t("Back to edit mode (the design is as it was before the test)");
        }
    }

    pub fn run_click(&mut self, id: u64) {
        let Some(e) = self.doc.get(id) else { return };
        let code = e.on_click.clone();
        if code.trim().is_empty() {
            return;
        }
        crate::script::run(&mut self.doc, id, &code, &mut self.console);
        if self.console.len() > 200 {
            let n = self.console.len() - 200;
            self.console.drain(..n);
        }
    }

    // ------------------------------------------------------------- export

    /// The game project the next export goes to: the last one used, or the Unity project of older settings.
    pub fn export_target(&self) -> String {
        if self.settings.export_project.is_empty() { self.settings.unity_project.clone() } else { self.settings.export_project.clone() }
    }

    /// The engine of [`Self::export_target`], when that folder is still a Unity, Unreal Engine or Godot project.
    pub fn export_engine(&self) -> Option<crate::export::engine::Engine> {
        let dir = self.export_target();
        if dir.is_empty() {
            return None;
        }
        crate::export::engine::detect(std::path::Path::new(&dir)).map(|(e, _)| e)
    }

    /// Write the whole package into the game project chosen before (Unity, Unreal Engine or Godot), or ask for one.
    pub fn export_to_project(&mut self, ask: bool) {
        use crate::export::engine::{self, Engine};
        self.fold();
        let mut dir = self.export_target();
        if ask || dir.is_empty() || engine::detect(std::path::Path::new(&dir)).is_none() {
            let mut dlg = rfd::FileDialog::new().set_title(crate::i18n::t("Game project folder (Unity, Unreal Engine, Godot, Roblox, Fortnite, RPG Maker MV, Visual Novel Maker or RPG in a Box)"));
            if !dir.is_empty() {
                dlg = dlg.set_directory(&dir);
            }
            match dlg.pick_folder() {
                Some(p) => dir = p.to_string_lossy().to_string(),
                None => return,
            }
        }
        match engine::write_package_plan(self.doc_real(), std::path::Path::new(&dir), None, false) {
            Ok((eng, root, plan)) => {
                let files = plan.iter().filter(|(_, c)| *c != crate::export::Change::Removed).count();
                let root_s = root.to_string_lossy().to_string();
                self.settings.export_project = root_s.clone();
                if eng == Engine::Unity {
                    self.settings.unity_project = root_s.clone();
                    crate::library::set_unity_project(&root_s);
                }
                self.settings.save();
                let rel = match eng {
                    Engine::Fortnite => format!("{}/{}", crate::export::fortnite::content_dir(&root), eng.export_folder()),
                    _ => eng.export_folder().to_string(),
                };
                let folder = format!("{}\\{}", root_s, rel.replace('/', "\\"));
                let n = files.to_string();
                self.status = match eng {
                    Engine::Unity => crate::i18n::tf(
                        "Exported to Unity ({} files) in {} · Unity creates the prefab in Assets/EditorGUI/Prefabs when you return to the window",
                        &[&n, &folder],
                    ),
                    Engine::Unreal => crate::i18n::tf(
                        "Exported to Unreal Engine ({} files) in {} · the UI Canvas plugin creates the Widget Blueprint when the editor opens or notices the change",
                        &[&n, &folder],
                    ),
                    Engine::Godot => crate::i18n::tf("Exported to Godot ({} files) in {} · open the .tscn scene in the Godot editor", &[&n, &folder]),
                    Engine::Roblox => crate::i18n::tf(
                        "Exported to Roblox ({} files) in {} · in Studio, right-click StarterGui > Insert from File and pick the .rbxmx (with Rojo, sync it into StarterGui)",
                        &[&n, &folder],
                    ),
                    Engine::RpgMakerMv => crate::i18n::tf(
                        "Exported to RPG Maker MV ({} files) in {} · turn on the LienzoUI plugin in the Plugin Manager and open a design with the plugin command LienzoUI open <Name>",
                        &[&n, &folder],
                    ),
                    Engine::VisualNovelMaker => crate::i18n::tf(
                        "Exported to Visual Novel Maker ({} files) in {} · open the project in the editor and call LienzoUI.open(\"Name\") from a Script command",
                        &[&n, &folder],
                    ),
                    Engine::RpgInABox => crate::i18n::tf(
                        "Exported to RPG in a Box ({} files) in {} · reopen the project and show the widget with the Show Widget function",
                        &[&n, &folder],
                    ),
                    Engine::Minecraft if crate::mcdialogdoc::is_dialog(&self.doc) => crate::i18n::tf("Exported the dialog ({} files) in {} · reload Dialog Engine on the server", &[&n, &folder]),
                    Engine::Minecraft => crate::i18n::tf(
                        "Exported to Minecraft ({} files) in {} · the Dalytria UI plugin reads the interface and its resource pack from this folder",
                        &[&n, &folder],
                    ),
                    Engine::Fortnite => crate::i18n::tf(
                        "Exported to Fortnite ({} files) in {} · in UEFN, build Verse code and drag the new device from the Content Browser into your island",
                        &[&n, &folder],
                    ),
                };
            }
            Err(e) => self.status = crate::i18n::tf("Could not export: {}", &[&e.to_string()]),
        }
    }

    pub fn save_text_file(&mut self, title: &str, name: &str, ext: &str, text: &str) {
        if let Some(path) = rfd::FileDialog::new().set_title(title).set_file_name(name).add_filter(ext, &[ext]).save_file() {
            match std::fs::write(&path, text) {
                Ok(()) => self.status = crate::i18n::tf("Saved: {}", &[&path.display().to_string()]),
                Err(e) => self.status = format!("Could not save: {}", e),
            }
        }
    }

    // ------------------------------------------------------------- keyboard

    pub fn keyboard(&mut self, ctx: &egui::Context) {
        if self.tutorial.is_some() {
            return; // the tutorial handles its own keys
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.reopen_tutorial(crate::tutorial::Track::Beginner);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) {
            self.set_preview(!self.preview);
            return;
        }
        if self.preview {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.set_preview(false);
            }
            return;
        }
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        if ctx.input_mut(|i| i.consume_key(cmd, Key::S)) {
            self.save_current();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::ALT, Key::E)) {
            self.img_open = true;
        } else if ctx.input_mut(|i| i.consume_key(cmd_shift, Key::E)) {
            self.export_open = true;
        } else if ctx.input_mut(|i| i.consume_key(cmd, Key::E)) {
            self.export_to_project(false);
        }
        let typing = ctx.memory(|m| m.focused().is_some()) || self.editing.is_some();
        if typing {
            if self.editing.is_some() && ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.editing = None;
            }
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in &events {
            match ev {
                Event::Copy if ctx.input(|i| i.modifiers.alt) => self.copy_style(),
                Event::Paste(_) if ctx.input(|i| i.modifiers.alt) => self.paste_style(),
                Event::Copy => self.copy(),
                Event::Cut => {
                    self.copy();
                    self.delete_selection();
                }
                Event::Paste(text) => {
                    // A text that names an image: the picture itself may be on the clipboard too; if not, explain.
                    if crate::library::text_looks_like_image_ref(text) {
                        if let Some((w, h, rgba)) = crate::library::read_clipboard_image() {
                            self.paste_image_data(w, h, &rgba);
                        } else {
                            self.status = crate::i18n::t("The clipboard has the address of an image, not the image. Right-click it in the browser and choose «Copy image»");
                        }
                    } else {
                        self.paste();
                    }
                }
                Event::PasteImage(img) => {
                    let [w, h] = img.size;
                    let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
                    self.paste_image_data(w as u32, h as u32, &rgba);
                }
                _ => {}
            }
        }
        ctx.input_mut(|i| {
            if i.consume_key(cmd_shift, Key::Z) || i.consume_key(cmd, Key::Y) {
                self.redo();
            } else if i.consume_key(cmd, Key::Z) {
                self.undo();
            }
            if i.consume_key(cmd, Key::D) {
                self.duplicate_selection(30.0);
            }
            if i.consume_key(cmd, Key::A) {
                self.sel = self.doc.elements.iter().filter(|e| !e.locked && e.visible && e.parent.is_none()).map(|e| e.id).collect();
            }
            if i.consume_key(cmd_shift, Key::G) {
                self.ungroup_selection();
            } else if i.consume_key(cmd, Key::G) {
                self.group_selection();
            }
            if i.consume_key(cmd_shift, Key::L) {
                self.toggle_lock();
            }
            if i.consume_key(cmd, Key::CloseBracket) {
                self.reorder(None, 1);
            }
            if i.consume_key(cmd, Key::OpenBracket) {
                self.reorder(None, -1);
            }
            if i.consume_key(cmd, Key::Num0) {
                self.fit_pending = true;
            }
            if i.consume_key(cmd, Key::Plus) || i.consume_key(cmd, Key::Equals) {
                self.zoom = (self.zoom * 1.25).min(4.0);
            }
            if i.consume_key(cmd, Key::Minus) {
                self.zoom = (self.zoom / 1.25).max(0.05);
            }
            if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                self.delete_selection();
            }
            if i.key_pressed(Key::Escape) {
                // Esc climbs to the parent, then clears
                match self.sel.as_slice() {
                    [one] => match self.doc.parent_of(*one) {
                        Some(p) => self.sel = vec![p],
                        None => self.sel.clear(),
                    },
                    _ => self.sel.clear(),
                }
            }
            let step = if i.modifiers.shift { 10.0 } else { 1.0 };
            let mut d = (0.0, 0.0);
            if i.key_pressed(Key::ArrowLeft) {
                d.0 -= step
            }
            if i.key_pressed(Key::ArrowRight) {
                d.0 += step
            }
            if i.key_pressed(Key::ArrowUp) {
                d.1 -= step
            }
            if i.key_pressed(Key::ArrowDown) {
                d.1 += step
            }
            if d != (0.0, 0.0) {
                self.nudge(d.0, d.1);
            }
            if i.key_pressed(Key::Enter) && self.sel.len() == 1 {
                if let Some(e) = self.doc.get(self.sel[0]) {
                    if e.kind.has_text() && e.kind != Kind::Dropdown && !e.locked {
                        self.editing = Some(e.id);
                        self.editing_new = true;
                    }
                }
            }
        });
    }
}

impl EditorApp {
    // ------------------------------------------------------------- autosave / crash recovery

    /// Called every frame from `commit`: writes the recovery file when it is time (never in test mode, mid-gesture or when disabled).
    pub fn autosave_tick(&mut self, busy: bool) {
        if let Some(r) = self.recovery.poll_write() {
            self.autosave_finished(r);
        }
        if self.screenshot.is_some() || self.recovery.offer.is_some() {
            return;
        }
        // Edits that are not an undo step yet (a text field has the focus) count as changes too.
        if self.pending_edits() {
            if !self.recovery.pending_noted {
                self.recovery.pending_noted = true;
                self.recovery.note_edit();
            }
        } else {
            self.recovery.pending_noted = false;
        }
        if self.recovery.writing() {
            return;
        }
        let now = std::time::Instant::now();
        if self.recovery.due(now, busy, !self.settings.no_autosave) {
            match self.autosave_payload() {
                Some((json, meta)) => self.recovery.spawn_write(json, meta),
                None => self.autosave_finished(Err(std::io::Error::other("the design could not be serialised"))),
            }
        }
    }

    /// The recovery file contents: the REAL design (landscape + portrait overrides; in test mode the one from before the
    /// test) serialised now, on the UI thread, so the write itself can happen on another one.
    fn autosave_payload(&mut self) -> Option<(String, crate::recovery::Meta)> {
        self.fold();
        let doc = self.doc_real();
        let json = serde_json::to_string(doc).ok()?;
        let meta = crate::recovery::Meta { path: self.recovery.bound.clone().unwrap_or_default(), title: doc.title.clone(), saved_at_ms: crate::recovery::now_ms(), pid: std::process::id() };
        Some((json, meta))
    }

    /// Records the outcome of an autosave: a failure is retried soon and announced once in the status bar.
    fn autosave_finished(&mut self, r: std::io::Result<()>) {
        let msg = r.as_ref().err().map(|e| e.to_string());
        if self.recovery.finish_write(r, std::time::Instant::now()) {
            self.status = crate::i18n::tf("Autosave failed ({}). Your work is not being backed up: save the project.", &[&msg.unwrap_or_default()]);
        }
    }

    /// Waits for the background autosave (before its file is deleted or the editor exits).
    pub(crate) fn recovery_flush(&mut self) {
        if let Some(r) = self.recovery.flush_write() {
            self.autosave_finished(r);
        }
    }

    /// Writes the full real design now (landscape + portrait overrides), waiting for the disk. Used on exit; one retry.
    /// Returns true when the recovery file was written.
    pub fn autosave_now(&mut self) -> bool {
        self.recovery_flush();
        let Some((json, meta)) = self.autosave_payload() else { return false };
        let key = self.recovery.key();
        let mut r = crate::recovery::write(&self.recovery.dir, &key, &json, &meta);
        if r.is_err() {
            r = crate::recovery::write(&self.recovery.dir, &key, &json, &meta);
        }
        let ok = r.is_ok();
        if ok {
            self.recovery.wrote(std::time::Instant::now());
        } else {
            self.autosave_finished(r);
        }
        ok
    }

    /// After a successful Save: the recovery is no longer needed and the design is bound to the saved file.
    fn recovery_after_save(&mut self) {
        self.recovery_flush();
        let old = self.recovery.key();
        crate::recovery::remove(&self.recovery.dir, &old);
        self.recovery.bound = Some(self.project_path.clone());
        crate::recovery::remove(&self.recovery.dir, &self.recovery.key());
        self.recovery.mark_saved();
        self.recovery.discard_ok = false;
        self.set_clean_baseline();
    }

    /// Clean exit: the recovery of this design is deleted, but only when nothing unsaved would be lost
    /// (the design is saved, or the user chose "Discard changes"). A dirty design is autosaved one last time.
    pub fn recovery_clean_exit(&mut self) {
        if self.screenshot.is_some() || self.recovery.offer.is_some() {
            return; // the user never answered the offer: keep it for the next start
        }
        self.recovery_flush();
        if (self.recovery.dirty() || self.pending_edits()) && !self.recovery.discard_ok {
            self.autosave_now();
            return;
        }
        crate::recovery::remove(&self.recovery.dir, &self.recovery.key());
    }

    /// True when closing the window (or restarting into a new version) would lose unsaved changes.
    pub fn has_unsaved_changes(&self) -> bool {
        self.screenshot.is_none() && !self.recovery.discard_ok && (self.recovery.dirty() || self.pending_edits())
    }

    /// Updater "Restart now": asks first when there are unsaved changes. Returns true when it may proceed now.
    pub fn request_restart(&mut self, exe: &std::path::Path) -> bool {
        if self.has_unsaved_changes() {
            self.recovery.pending_restart = Some(exe.to_path_buf());
            self.recovery.close_prompt = true;
            return false;
        }
        true
    }

    /// Shows the save / discard / cancel dialog when a close (or restart) was requested with unsaved changes.
    pub fn close_prompt_window(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.has_unsaved_changes() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.recovery.close_prompt = true;
            self.pending_action = None; // the window closes, not the request that was waiting
        }
        if !self.recovery.close_prompt {
            return;
        }
        let mut action = 0; // 1 save, 2 discard, 3 cancel
        egui::Window::new(crate::i18n::t("Unsaved changes")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(crate::i18n::t("You have unsaved changes. What do you want to do?"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::t("Save")).clicked() {
                    action = 1;
                }
                if ui.button(crate::i18n::t("Discard changes")).clicked() {
                    action = 2;
                }
                if ui.button(crate::i18n::t("Cancel")).clicked() {
                    action = 3;
                }
            });
        });
        self.answer_prompt(ctx, action);
    }

    /// Applies the answer to the "unsaved changes" dialog: 1 Save, 2 Discard changes, 3 Cancel.
    pub(crate) fn answer_prompt(&mut self, ctx: &egui::Context, action: u8) {
        match action {
            1 => {
                self.save_current();
                if self.has_unsaved_changes() {
                    return; // the save was cancelled or failed: stay in the dialog
                }
                self.finish_prompt(ctx);
            }
            2 => {
                if self.pending_action.is_some() {
                    // Discard the changes of the open design: its recovery copy goes too; the requested action replaces it.
                    self.recovery_flush();
                    crate::recovery::remove(&self.recovery.dir, &self.recovery.key());
                    self.recovery.mark_saved();
                } else {
                    self.recovery.discard_ok = true;
                }
                self.finish_prompt(ctx);
            }
            3 => {
                self.recovery.close_prompt = false;
                self.recovery.pending_restart = None;
                self.pending_action = None;
            }
            _ => {}
        }
    }

    /// The dialog was answered with Save or Discard: runs the request that opened it (new / open / import / template),
    /// or closes the window / restarts into the new version.
    fn finish_prompt(&mut self, ctx: &egui::Context) {
        match self.pending_action.take() {
            Some(a) => {
                self.recovery.close_prompt = false;
                self.run_pending(a);
            }
            None => self.finish_close(ctx),
        }
    }

    fn finish_close(&mut self, ctx: &egui::Context) {
        self.recovery.close_prompt = false;
        match self.recovery.pending_restart.take() {
            Some(exe) => crate::updater::restart(ctx, &exe),
            None => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// Startup: removes stale recoveries and looks for one to offer (`project` = design given on the command line).
    pub fn recovery_startup(&mut self, project: Option<&str>) {
        if self.screenshot.is_some() {
            return;
        }
        crate::recovery::cleanup_stale(&self.recovery.dir, crate::recovery::now_ms());
        let key = project.map(|p| crate::recovery::key_for(Some(p)));
        self.recovery.offer = crate::recovery::pick_offer(&self.recovery.dir, key.as_deref());
    }

    /// Restore: the saved copy becomes the open design, unsaved (it stays marked as changed and the file is kept until Save / exit).
    pub fn recovery_restore(&mut self) {
        let Some(e) = self.recovery.offer.take() else { return };
        self.recovery_flush();
        let Some(s_json) = crate::recovery::read_capped(&e.design) else {
            self.status = crate::i18n::tf("The recovery copy is too large to open automatically; it stays in the recovery folder: {}", &[&self.recovery.dir.display().to_string()]);
            return;
        };
        match Doc::from_json_str(&s_json) {
            Ok(d) => {
                self.set_preview(false);
                // The path stored next to a recovery is untrusted data: the design is always restored as unsaved
                // (not bound to any file); the user picks where to save it.
                self.real = None;
                self.doc = d;
                self.undo.clear();
                self.redo.clear();
                self.committed = self.doc.clone();
                self.settle = 3;
                self.sel.clear();
                self.editing = None;
                self.drag = None;
                self.fit_pending = true;
                // A recovered design is never bound to a file: Ctrl+S opens Save as (the tutorial says so).
                self.recovery.bound = None;
                self.recovery.saved_hash = None;
                self.recovery.discard_ok = false;
                // keep the file under this instance's key, so a second crash does not lose it
                if self.recovery.key() != e.key {
                    let meta = crate::recovery::Meta { path: String::new(), title: e.meta.title.clone(), saved_at_ms: crate::recovery::now_ms(), pid: std::process::id() };
                    let copied = crate::recovery::write(&self.recovery.dir, &self.recovery.key(), &s_json, &meta).is_ok();
                    if copied {
                        crate::recovery::remove(&self.recovery.dir, &e.key);
                    }
                }
                self.recovery.note_edit();
                self.status = crate::i18n::t("Unsaved work recovered. Save it to keep it.");
            }
            Err(err) => self.status = crate::i18n::tf("Could not open: {}", &[&err]),
        }
    }

    pub fn recovery_discard(&mut self) {
        self.recovery_flush();
        if let Some(e) = self.recovery.offer.take() {
            crate::recovery::remove(&self.recovery.dir, &e.key);
        }
    }

    pub fn recovery_window(&mut self, ctx: &egui::Context) {
        let Some(e) = self.recovery.offer.clone() else { return };
        let mut action = 0; // 1 restore, 2 discard
        egui::Window::new(crate::i18n::t("Recover unsaved work")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(crate::i18n::tf("Recover unsaved work from {}?", &[&crate::recovery::format_time(e.meta.saved_at_ms)]));
            let what = if e.meta.path.is_empty() { e.meta.title.clone() } else { format!("{} ({})", e.meta.title, e.meta.path) };
            ui.label(egui::RichText::new(what).small().weak());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::t("Restore")).clicked() {
                    action = 1;
                }
                if ui.button(crate::i18n::t("Discard")).clicked() {
                    action = 2;
                }
                if ui.button(crate::i18n::t("Open the folder")).clicked() {
                    let _ = std::fs::create_dir_all(&self.recovery.dir);
                    let _ = webbrowser::open(&self.recovery.dir.to_string_lossy());
                }
            });
        });
        match action {
            1 => self.recovery_restore(),
            2 => self.recovery_discard(),
            _ => {}
        }
    }
}

pub fn bounds(items: &[&Element]) -> [f32; 4] {
    model::bounds_of(items.iter().copied())
}

fn lock_backgrounds(doc: &mut Doc) {
    let (w, h) = (doc.width, doc.height);
    for e in doc.elements.iter_mut() {
        if e.parent.is_none() && e.kind == Kind::Image && e.x <= 0.5 && e.y <= 0.5 && e.w >= w - 0.5 && e.h >= h - 0.5 {
            e.locked = true;
        }
    }
}

/// Text boxes grow and shrink in height with their content (like a design editor's text box).
pub fn layout_texts(ctx: &egui::Context, doc: &mut Doc) {
    let ids: Vec<u64> = doc.elements.iter().filter(|e| e.kind == Kind::Text).map(|e| e.id).collect();
    for id in ids {
        if doc.driven_by_layout(id) {
            continue;
        }
        let Some(e) = doc.get(id) else { continue };
        let job = crate::render::text_job(e, if e.text.is_empty() { " " } else { &e.text }, 1.0, e.w.max(1.0), Some(egui::Color32::WHITE));
        let g = ctx.fonts_mut(|f| f.layout_job(job));
        let h = g.size().y.max(e.font_size * 0.8);
        if (e.h - h).abs() > 0.5 {
            let mut f = e.frame();
            // keep the top edge in place (in the element's own rotation)
            let top = f.to_world([0.0, -f.h / 2.0]);
            f.h = h;
            let (s, c) = f.rot.to_radians().sin_cos();
            f.cx = top[0] - (h / 2.0) * s;
            f.cy = top[1] + (h / 2.0) * c;
            doc.set_frame_keep_children(id, &f);
        }
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

fn near2(a: [f32; 2], b: [f32; 2]) -> bool {
    near(a[0], b[0]) && near(a[1], b[1])
}

fn layout_eq(a: &model::LayoutGroup, b: &model::LayoutGroup) -> bool {
    a == b
}

/// Folds the edit `old` -> `new` of a portrait working copy (`Doc::resolved_for(Portrait)`) into the full design `real`:
/// * page size changes become the portrait resolution;
/// * a value of an overridable property (box, rotation, anchors, pivot, visibility, font size, layout) that the edit
///   changed becomes a portrait override (or removes it when it equals the landscape value); the landscape value is untouched;
/// * everything else (names, texts, colours, hierarchy, new / deleted elements, canvas, Unity options) is shared and
///   is written to the design itself.
///
/// Children of a layout group keep following their group: their box is never turned into an override.
pub fn fold_portrait_edit(real: &mut Doc, old: &Doc, new: &Doc) {
    fold_portrait_edit_with(real, old, new, &Default::default(), &Default::default());
}

/// [`fold_portrait_edit`] that also knows which new elements were copied from an existing one (`sources`: new id -> id of
/// the element it was copied from) and which were created from scratch or grouped (`created`). Such an element takes its
/// landscape values from the landscape source (or from the defaults of its kind; a group takes its landscape box from
/// the landscape boxes of its children) and only what differs becomes a portrait override: portrait values never leak
/// into the landscape layout.
pub fn fold_portrait_edit_with(real: &mut Doc, old: &Doc, new: &Doc, sources: &std::collections::HashMap<u64, u64>, created: &std::collections::HashSet<u64>) {
    if !near(new.width, old.width) || !near(new.height, old.height) {
        let (lw, lh) = (real.height, real.width);
        let p = real.portrait.get_or_insert_with(|| crate::docext::PortraitLayout { width: lw, height: lh, overrides: Vec::new() });
        p.width = new.width;
        p.height = new.height;
    }
    real.title = new.title.clone();
    real.background = new.background;
    real.canvas_match = new.canvas_match;
    real.pixel_art = new.pixel_art;
    real.canvas = new.canvas.clone();
    real.unity = new.unity.clone();
    real.next_id = real.next_id.max(new.next_id);

    let mut overrides: std::collections::HashMap<u64, ElementOverride> = real.portrait.as_ref().map(|p| p.overrides.iter().cloned().map(|o| (o.id, o)).collect()).unwrap_or_default();
    let mut landscape: std::collections::HashMap<u64, Element> = real.elements.drain(..).map(|e| (e.id, e)).collect();
    // landscape values of the sources (copies and groups) before they are consumed below
    let wanted: std::collections::HashSet<u64> = sources.values().copied().collect();
    let land_src: std::collections::HashMap<u64, Element> = landscape.iter().filter(|(id, _)| wanted.contains(*id)).map(|(k, v)| (*k, v.clone())).collect();
    let land_all: std::collections::HashMap<u64, [f32; 4]> = landscape.iter().map(|(k, e)| (*k, [e.x, e.y, e.x + e.w, e.y + e.h])).collect();
    let old_by: std::collections::HashMap<u64, &Element> = old.elements.iter().map(|e| (e.id, e)).collect();
    let (lw, lh) = (real.width, real.height);
    // Unity keeps the landscape RectTransform of an element without override and re-evaluates it against the
    // portrait parent: the "inherited" portrait box of an element is that re-evaluation, not its landscape box.
    let land_page = Frame::page(lw, lh);
    let mut land_frames: std::collections::HashMap<u64, Frame> = landscape.iter().map(|(k, e)| (*k, e.frame())).collect();
    let old_frames: std::collections::HashMap<u64, Frame> = old.elements.iter().map(|e| (e.id, e.frame())).collect();
    let new_frames: std::collections::HashMap<u64, Frame> = new.elements.iter().map(|e| (e.id, e.frame())).collect();
    let (old_page, new_page) = (old.page_frame(), new.page_frame());
    let parent_frame = |frames: &std::collections::HashMap<u64, Frame>, page: Frame, p: Option<u64>| -> Frame { p.and_then(|p| frames.get(&p).copied()).unwrap_or(page) };
    // `e` (landscape values) re-evaluated from the landscape parent box `from` into the portrait parent box `to`
    let rebase = |e: &Element, from: &Frame, to: &Frame| -> Element {
        let mut b = e.clone();
        let rt = model::rect_transform_in(e, from);
        model::apply_rect_transform(&mut b, &rt, to);
        b
    };
    let mut out = Vec::with_capacity(new.elements.len());
    let mut final_ov: Vec<ElementOverride> = Vec::new();
    for ne in &new.elements {
        let id = ne.id;
        let mut ov = overrides.remove(&id).unwrap_or_else(|| ElementOverride::new(id));
        let driven = new.driven_by_layout(id);
        let merged = match landscape.remove(&id) {
            Some(le) => {
                let oe = old_by.get(&id).copied();
                // shared properties come from the edit, the overridable ones keep the landscape value
                let mut m = ne.clone();
                m.x = le.x;
                m.y = le.y;
                m.w = le.w;
                m.h = le.h;
                m.rot = le.rot;
                m.anchor_min = le.anchor_min;
                m.anchor_max = le.anchor_max;
                m.pivot = le.pivot;
                m.visible = le.visible;
                m.font_size = le.font_size;
                m.layout = le.layout.clone();
                // inherited portrait box of the element (landscape RectTransform under the portrait parent)
                let new_pf = parent_frame(&new_frames, new_page, ne.parent);
                let land_pf = match ne.parent {
                    None => Some(land_page),
                    Some(p) => land_frames.get(&p).copied(),
                };
                let be = match &land_pf {
                    Some(lp) => rebase(&le, lp, &new_pf),
                    None => le.clone(),
                };
                let reparented = oe.map(|o| o.parent != ne.parent).unwrap_or(true);
                // moved only because its parent (or the page) changed and it follows its anchors: not an edit
                let inherited_move = !reparented
                    && oe
                        .map(|o| {
                            let opf = parent_frame(&old_frames, old_page, o.parent);
                            !opf.close_to(&new_pf) && rebase(o, &opf, &new_pf).frame().close_to(&ne.frame())
                        })
                        .unwrap_or(false);
                // a box property counts as edited when it differs from what the element had before the edit
                macro_rules! geo {
                    ($f:ident, $skip:expr) => {
                        if !$skip {
                            let edited = reparented || (!inherited_move && oe.map(|o| !near(o.$f, ne.$f)).unwrap_or(true));
                            if edited {
                                ov.$f = if near(ne.$f, be.$f) { None } else { Some(ne.$f) };
                            } else if let Some(v) = ov.$f {
                                // an overridden absolute value follows the parent it was resolved against
                                if !near(v, ne.$f) {
                                    ov.$f = Some(ne.$f);
                                }
                            }
                        }
                    };
                }
                macro_rules! num {
                    ($f:ident, $skip:expr) => {
                        if !$skip && oe.map(|o| !near(o.$f, ne.$f)).unwrap_or(true) {
                            ov.$f = if near(ne.$f, le.$f) { None } else { Some(ne.$f) };
                        }
                    };
                }
                macro_rules! pair {
                    ($f:ident) => {
                        if oe.map(|o| !near2(o.$f, ne.$f)).unwrap_or(true) {
                            ov.$f = if near2(ne.$f, le.$f) { None } else { Some(ne.$f) };
                        }
                    };
                }
                // an element with overridden anchors / pivot that moved with its parent keeps its box explicit
                // (the portrait box is evaluated with the landscape anchors)
                if inherited_move && !driven && (ov.anchor_min.is_some() || ov.anchor_max.is_some() || ov.pivot.is_some()) {
                    ov.x = Some(ne.x);
                    ov.y = Some(ne.y);
                    ov.w = Some(ne.w);
                    ov.h = Some(ne.h);
                    ov.rot = Some(ne.rot);
                }
                geo!(x, driven);
                geo!(y, driven);
                geo!(w, driven);
                geo!(h, driven);
                geo!(rot, false);
                num!(font_size, false);
                pair!(anchor_min);
                pair!(anchor_max);
                pair!(pivot);
                if oe.map(|o| o.visible != ne.visible).unwrap_or(true) {
                    ov.visible = if ne.visible == le.visible { None } else { Some(ne.visible) };
                }
                if oe.map(|o| !layout_eq(&o.layout, &ne.layout)).unwrap_or(true) {
                    ov.layout = if layout_eq(&ne.layout, &le.layout) { None } else { Some(ne.layout.clone()) };
                }
                m
            }
            None => {
                // An element created while the portrait view is open: its landscape box is the portrait box kept
                // inside the landscape page, and the portrait box is an override.
                let mut m = ne.clone();
                let from = sources.get(&id).and_then(|s| land_src.get(s).map(|le| (*s, le)));
                if let Some((sid, le)) = from {
                    // a copy: starts from the landscape values of its source, moved by the same shift
                    let (dx, dy) = old_by.get(&sid).map(|o| (ne.x - o.x, ne.y - o.y)).unwrap_or((0.0, 0.0));
                    m.x = le.x + dx;
                    m.y = le.y + dy;
                    m.w = le.w;
                    m.h = le.h;
                    m.rot = le.rot;
                    m.anchor_min = le.anchor_min;
                    m.anchor_max = le.anchor_max;
                    m.pivot = le.pivot;
                    m.visible = le.visible;
                    m.font_size = le.font_size;
                    m.layout = le.layout.clone();
                } else if created.contains(&id) {
                    let d = Element::new(id, ne.kind);
                    m.rot = d.rot;
                    m.anchor_min = d.anchor_min;
                    m.anchor_max = d.anchor_max;
                    m.pivot = d.pivot;
                    m.visible = d.visible;
                    m.font_size = d.font_size;
                    m.layout = d.layout.clone();
                    // a new group: its landscape box wraps the landscape boxes of its children
                    let kids: Vec<[f32; 4]> = new.elements.iter().filter(|k| k.parent == Some(id)).filter_map(|k| land_all.get(&k.id).copied()).collect();
                    if ne.kind == Kind::Empty && !kids.is_empty() {
                        let b = kids.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, k| [a[0].min(k[0]), a[1].min(k[1]), a[2].max(k[2]), a[3].max(k[3])]);
                        m.x = b[0];
                        m.y = b[1];
                        m.w = (b[2] - b[0]).max(1.0);
                        m.h = (b[3] - b[1]).max(1.0);
                    }
                }
                let keep_box = from.is_some() || (created.contains(&id) && ne.kind == Kind::Empty && new.elements.iter().any(|k| k.parent == Some(id) && land_all.contains_key(&k.id)));
                if !keep_box {
                    m.w = ne.w.min(lw).max(0.0);
                    m.h = ne.h.min(lh).max(0.0);
                    m.x = ne.x.clamp(0.0, (lw - m.w).max(0.0));
                    m.y = ne.y.clamp(0.0, (lh - m.h).max(0.0));
                }
                // everything of the portrait element that differs from what Unity would show (its landscape values
                // re-evaluated under the portrait parent) is an override
                let driven_new = new.driven_by_layout(id);
                let new_pf = parent_frame(&new_frames, new_page, ne.parent);
                let land_pf = match ne.parent {
                    None => Some(land_page),
                    Some(p) => land_frames.get(&p).copied(),
                };
                // landscape parent unknown (a new parent that comes later): write the box explicitly
                let be = land_pf.as_ref().map(|lp| rebase(&m, lp, &new_pf));
                let differs = |a: f32, b: Option<f32>| b.map(|b| !near(a, b)).unwrap_or(true);
                if !driven_new {
                    ov.x = if differs(ne.x, be.as_ref().map(|b| b.x)) { Some(ne.x) } else { None };
                    ov.y = if differs(ne.y, be.as_ref().map(|b| b.y)) { Some(ne.y) } else { None };
                    ov.w = if differs(ne.w, be.as_ref().map(|b| b.w)) { Some(ne.w) } else { None };
                    ov.h = if differs(ne.h, be.as_ref().map(|b| b.h)) { Some(ne.h) } else { None };
                }
                if differs(ne.rot, be.as_ref().map(|b| b.rot).or(Some(m.rot))) {
                    ov.rot = Some(ne.rot);
                }
                land_frames.insert(id, m.frame());
                if !near(m.font_size, ne.font_size) {
                    ov.font_size = Some(ne.font_size);
                }
                if !near2(m.anchor_min, ne.anchor_min) {
                    ov.anchor_min = Some(ne.anchor_min);
                }
                if !near2(m.anchor_max, ne.anchor_max) {
                    ov.anchor_max = Some(ne.anchor_max);
                }
                if !near2(m.pivot, ne.pivot) {
                    ov.pivot = Some(ne.pivot);
                }
                if m.visible != ne.visible {
                    ov.visible = Some(ne.visible);
                }
                if !layout_eq(&m.layout, &ne.layout) {
                    ov.layout = Some(ne.layout.clone());
                }
                m
            }
        };
        out.push(merged);
        ov.sanitize();
        if !ov.is_empty() {
            final_ov.push(ov);
        }
    }
    real.elements = out;
    if let Some(p) = real.portrait.as_mut() {
        p.overrides = final_ov;
    }
    real.prune_overrides();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(template: usize) -> EditorApp {
        let mut a = EditorApp::new(None);
        a.doc = model::template(template, 1920.0, 1080.0);
        a.committed = a.doc.clone();
        a.sel.clear();
        a
    }

    fn id(a: &EditorApp, n: &str) -> u64 {
        a.doc.elements.iter().find(|e| e.name == n).unwrap().id
    }

    fn flat_doc(n: usize) -> EditorApp {
        let mut a = EditorApp::new(None);
        a.doc = Doc::empty(1920.0, 1080.0);
        let mut c = Element::new(0, Kind::Panel);
        c.w = 1000.0;
        c.h = 1000.0;
        let cid = a.doc.add(c);
        for i in 0..n {
            let mut e = Element::new(0, Kind::Panel);
            e.parent = Some(cid);
            e.x = (i % 50) as f32;
            e.y = (i / 50 % 50) as f32;
            e.w = 10.0;
            e.h = 10.0;
            a.doc.add(e);
        }
        a.doc.normalize();
        a.committed = a.doc.clone();
        a.sel.clear();
        a
    }

    #[test]
    fn copy_with_an_empty_selection_keeps_the_clipboard() {
        let mut a = app_with(0);
        let menu = id(&a, "Menu");
        a.sel = vec![menu];
        a.copy();
        let n = a.clipboard.len();
        assert!(n > 1);
        a.sel.clear();
        a.copy();
        assert_eq!(a.clipboard.len(), n, "Ctrl+C with nothing selected does not clear it");
    }

    #[test]
    fn delete_keeps_locked_descendants_and_says_so() {
        let mut a = app_with(0);
        let menu = id(&a, "Menu");
        let lock = id(&a, "Play button");
        a.doc.get_mut(lock).unwrap().locked = true;
        let parent = a.doc.parent_of(menu);
        a.sel = vec![menu];
        a.delete_selection();
        assert!(a.doc.get(menu).is_none());
        let l = a.doc.get(lock).expect("the locked button survives its deleted container");
        assert_eq!(l.parent, parent);
        assert!(a.doc.elements.iter().all(|e| e.parent.is_none_or(|p| a.doc.get(p).is_some())), "no dangling parents");
    }

    #[test]
    fn library_insert_is_sanitized_and_carries_portrait_overrides() {
        let mut a = app_with(0);
        a.doc.portrait = Some(crate::docext::PortraitLayout { width: 1080.0, height: 1920.0, overrides: Vec::new() });
        let mut t = Element::new(7, Kind::Text);
        t.text = "hola".into();
        t.w = 100.0;
        t.h = 30.0;
        t.font_size = 5.0e8;
        let mut o = ElementOverride::new(7);
        o.x = Some(10.0);
        o.y = Some(20.0);
        a.insert_items_with(&[t], &[o], Some([500.0, 500.0]));
        let nid = a.sel[0];
        let e = a.doc.get(nid).unwrap();
        assert!(e.font_size <= 1000.0, "sanitized: {}", e.font_size);
        let ov = a.doc.override_of(nid).expect("override copied to the new id");
        assert!(ov.x.is_some() && ov.y.is_some());
        // single insert path is sanitized as well
        let mut s = Element::new(1, Kind::Text);
        s.font_size = f32::NAN;
        s.text = "x\u{0}".into();
        a.insert(s, Some([100.0, 100.0]));
        let e = a.doc.get(a.sel[0]).unwrap();
        assert!(e.font_size.is_finite() && !e.text.contains('\u{0}'));
    }

    #[test]
    fn save_project_is_atomic() {
        let mut a = app_with(0);
        let dir = std::env::temp_dir().join(format!("lienzo-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        a.settings.read_only = true;
        a.project_path = dir.join("p.editorgui.json").to_string_lossy().to_string();
        a.save_project();
        a.save_project();
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert_eq!(names, vec!["p.editorgui.json".to_string()], "{:?}", names);
        assert!(Doc::from_json_str(&std::fs::read_to_string(&a.project_path).unwrap()).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn perf_duplicate_2000_elements() {
        let mut a = flat_doc(2000);
        a.sel = a.doc.elements.iter().skip(1).map(|e| e.id).collect();
        let t = std::time::Instant::now();
        a.duplicate_selection(10.0);
        assert!(t.elapsed().as_secs_f32() < 2.0, "duplicate took {:?}", t.elapsed());
        assert_eq!(a.doc.elements.len(), 1 + 4000);
        // and a single container with 2000 children
        let mut a = flat_doc(2000);
        a.sel = vec![a.doc.elements[0].id];
        let t = std::time::Instant::now();
        a.duplicate_selection(10.0);
        assert!(t.elapsed().as_secs_f32() < 2.0, "duplicate took {:?}", t.elapsed());
        assert_eq!(a.doc.elements.len(), 2 * 2001);
    }

    #[test]
    fn perf_move_container_with_3000_children() {
        let mut a = flat_doc(3000);
        a.sel = vec![a.doc.elements[0].id];
        let t = std::time::Instant::now();
        for _ in 0..3 {
            a.nudge(1.0, 1.0);
        }
        assert!(t.elapsed().as_millis() < 300, "3 nudges took {:?}", t.elapsed());
        let cid = a.doc.elements[0].id;
        let t = std::time::Instant::now();
        a.doc.translate_subtree(cid, 5.0, 5.0);
        assert!(t.elapsed().as_millis() < 100, "translate took {:?}", t.elapsed());
        let t = std::time::Instant::now();
        a.align(0, 0);
        assert!(t.elapsed().as_millis() < 300, "align took {:?}", t.elapsed());
    }

    #[test]
    fn reordering_several_siblings_is_not_undone() {
        let mut a = app_with(0);
        let (j, o) = (id(&a, "Play button"), id(&a, "Options button"));
        let menu = a.doc.parent_of(j);
        a.sel = vec![j, o];
        a.reorder(None, 1);
        let order: Vec<String> = a.doc.children(menu).iter().map(|c| a.doc.get(*c).unwrap().name.clone()).collect();
        assert_eq!(order, ["Credits button", "Play button", "Options button", "Exit button"]);
        a.reorder(Some(false), 0);
        let order: Vec<String> = a.doc.children(menu).iter().map(|c| a.doc.get(*c).unwrap().name.clone()).collect();
        assert_eq!(&order[..2], ["Play button", "Options button"], "the background keeps its order");
    }

    #[test]
    fn ungroup_nested_no_leaves_ids_deleted() {
        let mut a = app_with(0);
        let menu = id(&a, "Menu");
        let head = id(&a, "Header");
        a.sel = vec![head, menu];
        a.group_selection();
        let g = a.sel[0];
        a.sel = vec![g, head];
        a.ungroup_selection();
        assert!(!a.sel.is_empty() && a.sel.iter().all(|s| a.doc.get(*s).is_some()), "{:?}", a.sel);
    }

    #[test]
    fn locked_are_not_grouped_or_ungrouped() {
        let mut a = app_with(0);
        let background = id(&a, "Background");
        let moon = id(&a, "Moon");
        a.doc.get_mut(background).unwrap().locked = true;
        a.sel = vec![background, moon];
        a.group_selection();
        assert_eq!(a.doc.parent_of(background), None, "the locked background does not enter the group");
        let menu = id(&a, "Menu");
        a.doc.get_mut(menu).unwrap().locked = true;
        a.sel = vec![menu];
        a.ungroup_selection();
        assert!(a.doc.get(menu).is_some(), "a locked Container is not undone");
    }

    #[test]
    fn pasting_a_container_puts_it_beside_itself() {
        let mut a = app_with(4);
        let win = id(&a, "Inventory");
        a.sel = vec![win];
        a.copy();
        a.paste();
        let new = a.sel[0];
        assert_ne!(new, win);
        assert_eq!(a.doc.parent_of(new), a.doc.parent_of(win), "hermano, no hijo");
    }

    #[test]
    fn insert_keeps_rotation_and_name() {
        let mut a = app_with(5);
        let mut e = Element::new(0, Kind::Button);
        e.name = "Pill button".into();
        e.rot = -8.0;
        a.insert(e, None);
        let n = a.doc.get(a.sel[0]).unwrap();
        assert_eq!(n.name, "Pill button");
        assert!((n.rot + 8.0).abs() < 0.01);
        a.insert(Element::new(0, Kind::Button), None);
        assert!(a.doc.get(a.sel[0]).unwrap().name.starts_with(&format!("{} ", Kind::Button.label())));
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;

    #[test]
    fn open_project_clears_history_and_accepts_a_bom() {
        let mut a = EditorApp::new(None);
        a.doc = model::template(0, 1920.0, 1080.0);
        a.committed = a.doc.clone();
        // one undo step in the history
        a.doc.title = "Changed".into();
        a.undo.push(a.committed.clone());
        a.committed = a.doc.clone();
        assert!(a.can_undo());
        let other = model::template(1, 1920.0, 1080.0);
        let path = std::env::temp_dir().join(format!("lienzo-open-bom-{}.editorgui.json", std::process::id()));
        let mut text = String::from('\u{feff}');
        text.push_str(&serde_json::to_string(&other).unwrap());
        std::fs::write(&path, text).unwrap();
        a.project_path = path.to_string_lossy().to_string();
        a.open_project();
        assert_eq!(a.doc.title, other.title, "{}", a.status);
        assert!(!a.can_undo() && !a.can_redo());
        a.undo();
        assert_eq!(a.doc.title, other.title, "undo after Open must not resurrect the previous document");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn undo_and_redo_do_nothing_in_test_mode() {
        let mut a = EditorApp::new(None);
        a.doc = model::template(0, 1920.0, 1080.0);
        a.committed = a.doc.clone();
        let before = a.doc.clone();
        a.doc.title = "Edited".into();
        a.undo.push(before.clone());
        a.committed = a.doc.clone();
        a.redo.push(before.clone());
        a.set_preview(true);
        assert!(!a.can_undo() && !a.can_redo());
        let shown = a.doc.clone();
        a.undo();
        a.redo();
        assert_eq!(a.doc, shown);
        assert_eq!((a.undo.len(), a.redo.len()), (1, 1));
        a.set_preview(false);
        assert!(a.can_undo() && a.can_redo());
    }

    #[test]
    fn undo_and_redo_keep_the_zoom() {
        let mut a = EditorApp::new(None);
        a.doc = model::template(0, 1920.0, 1080.0);
        a.committed = a.doc.clone();
        a.fit_pending = false;
        a.zoom = 1.7;
        let before = a.doc.clone();
        a.doc.title = "Edited".into();
        a.undo.push(before);
        a.committed = a.doc.clone();
        a.undo();
        assert!(!a.fit_pending, "undo must not re-fit the view");
        a.redo();
        assert!(!a.fit_pending, "redo must not re-fit the view");
        assert_eq!(a.zoom, 1.7);
    }
}

#[cfg(test)]
mod portrait_tests {
    use super::*;

    fn app() -> EditorApp {
        let mut a = EditorApp::new(None);
        a.doc = model::template(0, 1920.0, 1080.0);
        a.committed = a.doc.clone();
        a.folded = a.doc.clone();
        a.settle = 0;
        a.sel.clear();
        a
    }

    fn id(a: &EditorApp, n: &str) -> u64 {
        a.doc.elements.iter().find(|e| e.name == n).unwrap().id
    }

    #[test]
    fn move_in_portrait_creates_only_an_override() {
        let mut a = app();
        let play = id(&a, "Moon");
        let land = a.doc.get(play).unwrap().clone();
        a.set_orientation(Orientation::Portrait);
        a.commit_state(false);
        assert_eq!((a.doc.width, a.doc.height), (1080.0, 1920.0));
        let land_view = a.doc.get(play).unwrap().clone(); // what the portrait view shows before the edit (anchored)
        a.doc.translate_subtree(play, 25.0, 40.0);
        a.commit_state(false);
        let real = a.real_doc().clone();
        let le = real.get(play).unwrap();
        assert_eq!((le.x, le.y, le.w, le.h), (land.x, land.y, land.w, land.h), "landscape values are untouched");
        let ov = real.override_of(play).expect("an override was created");
        assert!((ov.x.unwrap() - (land_view.x + 25.0)).abs() < 0.01 && (ov.y.unwrap() - (land_view.y + 40.0)).abs() < 0.01);
        assert!(ov.w.is_none() && ov.h.is_none() && ov.visible.is_none());
        // only the moved element (and the ones that moved with it) have overrides
        assert!(real.portrait.as_ref().unwrap().overrides.len() < real.elements.len());
        // back to landscape: the old geometry
        a.set_orientation(Orientation::Landscape);
        let e = a.doc.get(play).unwrap();
        assert_eq!((e.x, e.y), (land.x, land.y));
        assert!(a.doc.portrait.is_some());
    }

    #[test]
    fn visibility_and_font_size_are_overrides_and_shared_fields_are_not() {
        let mut a = app();
        let title = id(&a, "Header");
        let (vis, size) = { let e = a.doc.get(title).unwrap(); (e.visible, e.font_size) };
        a.set_orientation(Orientation::Portrait);
        a.commit_state(false);
        {
            let e = a.doc.get_mut(title).unwrap();
            e.visible = false;
            e.font_size = size + 10.0;
            e.text = "Other text".into();
        }
        a.commit_state(false);
        let real = a.real_doc();
        let ov = real.override_of(title).unwrap();
        assert_eq!((ov.visible, ov.font_size), (Some(false), Some(size + 10.0)));
        let le = real.get(title).unwrap();
        assert_eq!((le.visible, le.font_size), (vis, size));
        assert_eq!(le.text, "Other text", "text is shared between both layouts");
    }

    #[test]
    fn reset_to_landscape_clears_and_undo_works_across_views() {
        let mut a = app();
        let play = id(&a, "Moon");
        let x0 = a.doc.get(play).unwrap().x;
        a.set_orientation(Orientation::Portrait);
        a.commit_state(false);
        a.commit_state(false); // the new portrait layout is one step
        let x0 = a.doc.get(play).unwrap().x; // inherited (anchored) portrait position
        a.doc.translate_subtree(play, 100.0, 0.0);
        a.commit_state(false);
        assert!(a.is_overridden(play));
        assert!(a.can_undo());
        a.undo();
        assert!(!a.is_overridden(play), "undo removes the override");
        assert!((a.doc.get(play).unwrap().x - x0).abs() < 0.01);
        a.redo();
        assert!(a.is_overridden(play));
        assert!((a.doc.get(play).unwrap().x - (x0 + 100.0)).abs() < 0.01);
        a.reset_to_landscape(&[play]);
        assert!(!a.is_overridden(play));
        assert!((a.doc.get(play).unwrap().x - x0).abs() < 0.01, "the working copy follows the landscape value again");
        a.undo();
        assert!(a.is_overridden(play), "the reset is undoable");
        // undoing the move itself leaves the portrait view open with no override
        a.undo();
        assert!(!a.is_overridden(play));
        assert_eq!(a.orientation(), Orientation::Portrait);
        // a design without portrait layout (undo target) falls back to the landscape view
        let mut plain = a.real_doc().clone();
        plain.portrait = None;
        a.load_full(plain);
        assert_eq!(a.orientation(), Orientation::Landscape);
    }

    #[test]
    fn editing_back_to_the_landscape_value_removes_the_override() {
        let mut a = app();
        let play = id(&a, "Moon");
        a.set_orientation(Orientation::Portrait);
        a.commit_state(false);
        a.doc.translate_subtree(play, 30.0, 0.0);
        a.commit_state(false);
        assert!(a.is_overridden(play));
        a.doc.translate_subtree(play, -30.0, 0.0);
        a.commit_state(false);
        assert!(!a.is_overridden(play));
    }

    #[test]
    fn portrait_size_new_elements_and_saving() {
        let mut a = app();
        a.set_orientation(Orientation::Portrait);
        a.commit_state(false);
        a.resize_page(1200.0, 2000.0);
        let mut e = Element::new(0, Kind::Button);
        e.w = 300.0;
        e.h = 90.0;
        a.insert(e, Some([600.0, 1900.0]));
        a.commit_state(false);
        let real = a.real_doc();
        let p = real.portrait.as_ref().unwrap();
        assert_eq!((p.width, p.height), (1200.0, 2000.0));
        assert_eq!((real.width, real.height), (1920.0, 1080.0), "landscape page size is untouched");
        let new = real.elements.last().unwrap();
        assert!(new.y + new.h <= 1080.0, "its landscape box stays on the landscape page");
        assert!(real.override_of(new.id).is_some());
        // the saved file is the full design
        let text = serde_json::to_string(a.doc_real()).unwrap();
        let back = Doc::from_json_str(&text).unwrap();
        assert!(back.portrait.is_some() && back.width == 1920.0);
    }
}
