//! Editing tools familiar from image editors (Photopea, PhotoCraft...): copy and paste a layer style, a history panel,
//! picture adjustments and an eyedropper.

use std::sync::{Arc, Mutex};

use eframe::egui::{self, Key, Modifiers};
use image::RgbaImage;

use crate::app::EditorApp;
use crate::model::{Doc, Element, Kind, Rgba, Shadow};

// =====================================================================================================================
// Layer styles
// =====================================================================================================================

/// How an element looks, without where it is or what it says.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    fill: Rgba,
    fill2: Rgba,
    stroke: Rgba,
    stroke_w: f32,
    radius: f32,
    opacity: f32,
    shadow: Shadow,
    text_color: Rgba,
    font: String,
    font_size: f32,
    bold: bool,
    italic: bool,
    underline: bool,
    align: u8,
    valign: u8,
}

impl Style {
    pub fn of(e: &Element) -> Style {
        Style {
            fill: e.fill,
            fill2: e.fill2,
            stroke: e.stroke,
            stroke_w: e.stroke_w,
            radius: e.radius,
            opacity: e.opacity,
            shadow: e.shadow.clone(),
            text_color: e.text_color,
            font: e.font.clone(),
            font_size: e.font_size,
            bold: e.bold,
            italic: e.italic,
            underline: e.underline,
            align: e.align,
            valign: e.valign,
        }
    }

    pub fn apply(&self, e: &mut Element) {
        e.fill = self.fill;
        e.fill2 = self.fill2;
        e.stroke = self.stroke;
        e.stroke_w = self.stroke_w;
        e.radius = self.radius;
        e.opacity = self.opacity;
        e.shadow = self.shadow.clone();
        e.text_color = self.text_color;
        e.font = self.font.clone();
        e.font_size = self.font_size;
        e.bold = self.bold;
        e.italic = self.italic;
        e.underline = self.underline;
        e.align = self.align;
        e.valign = self.valign;
    }
}

// =====================================================================================================================
// Picture adjustments
// =====================================================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Adjust {
    /// -100..100
    pub brightness: f32,
    /// -100..100
    pub contrast: f32,
    /// -100..100
    pub saturation: f32,
    /// degrees, -180..180
    pub hue: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    /// quarter turns clockwise, 0..3
    pub turns: u8,
    /// cut away the transparent border
    pub trim: bool,
}

/// The picture with the adjustments applied.
pub fn adjusted(src: &RgbaImage, a: &Adjust) -> RgbaImage {
    let mut img = src.clone();
    let bright = a.brightness.clamp(-100.0, 100.0) * 2.55;
    let c = a.contrast.clamp(-100.0, 100.0) * 2.55;
    let contrast = (259.0 * (c + 255.0)) / (255.0 * (259.0 - c));
    let sat = 1.0 + a.saturation.clamp(-100.0, 100.0) / 100.0;
    // hue turn around the grey axis
    let (s, co) = a.hue.clamp(-180.0, 180.0).to_radians().sin_cos();
    let k = (1.0 - co) / 3.0;
    let q = s * (1.0f32 / 3.0).sqrt();
    let m = [[co + k, k - q, k + q], [k + q, co + k, k - q], [k - q, k + q, co + k]];
    if a.brightness != 0.0 || a.contrast != 0.0 || a.saturation != 0.0 || a.hue != 0.0 {
        for p in img.pixels_mut() {
            let mut v = [p.0[0] as f32, p.0[1] as f32, p.0[2] as f32];
            if a.hue != 0.0 {
                v = [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2]);
            }
            if a.saturation != 0.0 {
                let grey = 0.299 * v[0] + 0.587 * v[1] + 0.114 * v[2];
                v = v.map(|x| grey + (x - grey) * sat);
            }
            if a.contrast != 0.0 {
                v = v.map(|x| (x - 128.0) * contrast + 128.0);
            }
            for i in 0..3 {
                p.0[i] = (v[i] + bright).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    if a.flip_x {
        img = image::imageops::flip_horizontal(&img);
    }
    if a.flip_y {
        img = image::imageops::flip_vertical(&img);
    }
    match a.turns % 4 {
        1 => img = image::imageops::rotate90(&img),
        2 => img = image::imageops::rotate180(&img),
        3 => img = image::imageops::rotate270(&img),
        _ => {}
    }
    if a.trim {
        if let Some([x, y, w, h]) = content_box(&img) {
            img = image::imageops::crop_imm(&img, x, y, w, h).to_image();
        }
    }
    img
}

/// The box that holds every pixel that is not fully transparent.
pub fn content_box(img: &RgbaImage) -> Option<[u32; 4]> {
    let mut b: Option<[u32; 4]> = None;
    for (x, y, p) in img.enumerate_pixels() {
        if p.0[3] > 0 {
            let c = b.get_or_insert([x, y, x, y]);
            *c = [c[0].min(x), c[1].min(y), c[2].max(x), c[3].max(y)];
        }
    }
    b.map(|c| [c[0], c[1], c[2] - c[0] + 1, c[3] - c[1] + 1])
}

pub struct AdjustWindow {
    element: u64,
    image: String,
    source: Arc<RgbaImage>,
    /// small copy for the live preview
    small: RgbaImage,
    pub values: Adjust,
    preview: Option<(Adjust, egui::TextureHandle)>,
}

// =====================================================================================================================
// History
// =====================================================================================================================

/// What changed from one step to the next, in a few words.
pub fn describe(from: &Doc, to: &Doc) -> (&'static str, String) {
    let added: Vec<&Element> = to.elements.iter().filter(|e| from.get(e.id).is_none()).collect();
    let removed: Vec<&Element> = from.elements.iter().filter(|e| to.get(e.id).is_none()).collect();
    let name = |v: &[&Element]| match v {
        [one] => one.name.clone(),
        _ => format!("× {}", v.len()),
    };
    if !added.is_empty() {
        return ("Added", name(&added));
    }
    if !removed.is_empty() {
        return ("Removed", name(&removed));
    }
    let changed: Vec<&Element> = to.elements.iter().filter(|e| from.get(e.id).is_some_and(|o| o != *e)).collect();
    if changed.is_empty() {
        return ("Changed the canvas", String::new());
    }
    ("Changed", name(&changed))
}

// =====================================================================================================================
// State and windows
// =====================================================================================================================

type Shot = Arc<Mutex<Option<Arc<egui::ColorImage>>>>;

#[derive(Default)]
pub struct Tools {
    pub style: Option<Style>,
    pub history_open: bool,
    pub adjust: Option<AdjustWindow>,
    /// the eyedropper waits for a click
    pub dropper: bool,
    opened: bool,
    picked: Option<(egui::Pos2, bool, Shot)>,
}

impl EditorApp {
    pub fn copy_style(&mut self) {
        if let Some(e) = self.sel.first().and_then(|id| self.doc.get(*id)) {
            self.tools.style = Some(Style::of(e));
            // with text on the system clipboard, Ctrl+Alt+V arrives as a paste
            self.pending_copy = Some("Lienzo UI style".into());
            self.status = crate::i18n::t("Style copied");
        }
    }

    pub fn paste_style(&mut self) {
        let Some(style) = self.tools.style.clone() else { return };
        let ids = self.sel.clone();
        let mut n = 0;
        for id in ids {
            if let Some(e) = self.doc.get_mut(id).filter(|e| !e.locked) {
                style.apply(e);
                n += 1;
            }
        }
        self.status = crate::i18n::tf("Style pasted on {} elements", &[&n.to_string()]);
    }

    /// Opens the adjustments window for the picture of the selected element.
    pub fn open_adjust(&mut self) {
        let Some(e) = self.sel.first().and_then(|id| self.doc.get(*id)).filter(|e| !e.image.is_empty()) else {
            self.status = crate::i18n::t("Select an element with a picture first");
            return;
        };
        let (id, image) = (e.id, e.image.clone());
        let path = crate::library::resolve_image(&image);
        // the size is read first: a huge picture is not even decoded
        if image::image_dimensions(&path).is_ok_and(|(w, h)| w as u64 * h as u64 > 16_000_000) {
            self.status = crate::i18n::t("That picture is too large to adjust");
            return;
        }
        match image::open(&path) {
            Ok(img) if img.width() as u64 * img.height() as u64 <= 16_000_000 => {
                let source = img.to_rgba8();
                let small = img.thumbnail(360, 260).to_rgba8();
                self.tools.adjust = Some(AdjustWindow { element: id, image, source: Arc::new(source), small, values: Adjust::default(), preview: None });
            }
            Ok(_) => self.status = crate::i18n::t("That picture is too large to adjust"),
            Err(err) => self.status = crate::i18n::tf("Could not use the image: {}", &[&err.to_string()]),
        }
    }

    fn apply_adjust(&mut self, w: &AdjustWindow) {
        let out = adjusted(&w.source, &w.values);
        let stem = std::path::Path::new(&w.image).file_stem().and_then(|s| s.to_str()).unwrap_or("image").to_string();
        match self.library.add_picture(&format!("{} adjusted", stem), out.width(), out.height(), out.as_raw()) {
            Ok(file) => {
                if let Some(e) = self.doc.get_mut(w.element) {
                    e.image = file;
                    e.slice = None;
                    // the box keeps its scale when the picture changes shape
                    if w.values.trim || w.values.turns % 2 == 1 {
                        let (ow, oh) = if w.values.turns % 2 == 1 { (w.source.height(), w.source.width()) } else { (w.source.width(), w.source.height()) };
                        let (sx, sy) = if w.values.turns % 2 == 1 { (e.h / ow.max(1) as f32, e.w / oh.max(1) as f32) } else { (e.w / ow.max(1) as f32, e.h / oh.max(1) as f32) };
                        let (cx, cy) = (e.x + e.w / 2.0, e.y + e.h / 2.0);
                        e.w = (out.width() as f32 * sx).max(1.0);
                        e.h = (out.height() as f32 * sy).max(1.0);
                        e.x = cx - e.w / 2.0;
                        e.y = cy - e.h / 2.0;
                    }
                }
                self.status = crate::i18n::t("Picture adjusted (the original stays in your library)");
            }
            Err(err) => self.status = crate::i18n::tf("Could not use the image: {}", &[&err]),
        }
    }

    fn adjust_window(&mut self, ctx: &egui::Context) {
        let Some(mut w) = self.tools.adjust.take() else { return };
        if self.doc.get(w.element).is_none_or(|e| e.image != w.image) {
            return;
        }
        let t = crate::i18n::t;
        let mut open = true;
        let mut done = false;
        egui::Window::new(t("Adjust picture")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            if w.preview.as_ref().is_none_or(|(v, _)| *v != w.values) {
                let p = adjusted(&w.small, &w.values);
                let color = egui::ColorImage::from_rgba_unmultiplied([p.width() as usize, p.height() as usize], p.as_raw());
                w.preview = Some((w.values, ui.ctx().load_texture("lienzo_adjust", color, Default::default())));
            }
            if let Some((_, tex)) = &w.preview {
                ui.vertical_centered(|ui| ui.image((tex.id(), tex.size_vec2())));
            }
            egui::Grid::new("adjust_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                for (label, value, limit) in [("Brightness", &mut w.values.brightness, 100.0), ("Contrast", &mut w.values.contrast, 100.0), ("Saturation", &mut w.values.saturation, 100.0), ("Hue", &mut w.values.hue, 180.0)] {
                    ui.label(t(label));
                    ui.add(egui::Slider::new(value, -limit..=limit).fixed_decimals(0));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                ui.toggle_value(&mut w.values.flip_x, t("Flip horizontally"));
                ui.toggle_value(&mut w.values.flip_y, t("Flip vertically"));
                if ui.button(t("Rotate 90°")).clicked() {
                    w.values.turns = (w.values.turns + 1) % 4;
                }
            });
            ui.checkbox(&mut w.values.trim, t("Trim transparent edges"));
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(w.values != Adjust::default(), egui::Button::new(t("Apply"))).clicked() {
                    done = true;
                }
                if ui.button(t("Reset")).clicked() {
                    w.values = Adjust::default();
                }
            });
        });
        if done {
            self.apply_adjust(&w);
        } else if open {
            self.tools.adjust = Some(w);
        }
    }

    fn history_window(&mut self, ctx: &egui::Context) {
        if !self.tools.history_open {
            return;
        }
        let t = crate::i18n::t;
        // the steps, oldest first: the stored ones, the current design, and what can be redone
        let mut past: Vec<&Doc> = self.undo.iter().collect();
        past.push(self.doc_real());
        let mut future: Vec<&Doc> = self.redo.iter().collect();
        future.reverse();
        let now = past.len() - 1;
        past.extend(future);
        let rows: Vec<String> = (0..past.len())
            .map(|i| {
                if i == 0 {
                    return t("Start");
                }
                let (what, name) = describe(past[i - 1], past[i]);
                format!("{} {}", t(what), name)
            })
            .collect();
        let mut open = true;
        let mut go: Option<usize> = None;
        egui::Window::new(t("History")).open(&mut open).default_width(260.0).default_pos([320.0, 120.0]).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(360.0).stick_to_bottom(true).show(ui, |ui| {
                for (i, label) in rows.iter().enumerate() {
                    let text = egui::RichText::new(label);
                    let text = if i > now { text.weak() } else { text };
                    if ui.selectable_label(i == now, text).clicked() && i != now {
                        go = Some(i);
                    }
                }
            });
        });
        self.tools.history_open = open;
        if let Some(target) = go {
            for _ in target..now {
                self.undo();
            }
            for _ in now..target {
                self.redo();
            }
        }
    }

    fn eyedropper(&mut self, ctx: &egui::Context) {
        if let Some((at, border, slot)) = self.tools.picked.take() {
            let shot = slot.lock().ok().and_then(|mut s| s.take());
            match shot {
                None => {
                    ctx.request_repaint();
                    self.tools.picked = Some((at, border, slot));
                }
                Some(img) => {
                    let ppp = ctx.pixels_per_point();
                    let x = ((at.x * ppp) as usize).min(img.size[0].saturating_sub(1));
                    let y = ((at.y * ppp) as usize).min(img.size[1].saturating_sub(1));
                    if let Some(c) = img.pixels.get(y * img.size[0] + x) {
                        let [r, g, b, _] = c.to_srgba_unmultiplied();
                        self.take_color([r, g, b, 255], border);
                    }
                }
            }
            return;
        }
        if !self.tools.dropper {
            return;
        }
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.tools.dropper = false;
            return;
        }
        // an overlay takes the click, so that it does not also select or press something
        let area = ctx.content_rect();
        let mut clicked = None;
        egui::Area::new(egui::Id::new("lienzo_eyedropper")).order(egui::Order::Foreground).fixed_pos(area.min).show(ctx, |ui| {
            let r = ui.allocate_response(area.size(), egui::Sense::click());
            if r.clicked() {
                clicked = r.interact_pointer_pos();
            }
        });
        if let Some(at) = clicked {
            let border = ctx.input(|i| i.modifiers.shift);
            let slot: Shot = Arc::new(Mutex::new(None));
            let store = slot.clone();
            ctx.request_screenshot(move |img| {
                if let Ok(mut s) = store.lock() {
                    *s = Some(img);
                }
            });
            self.tools.picked = Some((at, border, slot));
            self.tools.dropper = false;
            ctx.request_repaint();
        }
    }

    /// Gives the picked colour to the selection: the border with Shift, the text colour of texts, else the fill.
    fn take_color(&mut self, c: Rgba, border: bool) {
        let hex = format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
        let ids = self.sel.clone();
        for id in &ids {
            if let Some(e) = self.doc.get_mut(*id).filter(|e| !e.locked) {
                if border {
                    e.stroke = c;
                    e.stroke_w = e.stroke_w.max(2.0);
                } else if e.kind == Kind::Text {
                    e.text_color = c;
                } else {
                    e.fill = c;
                }
            }
        }
        self.pending_copy = Some(hex.clone());
        self.status = crate::i18n::tf("Color {} picked", &[&hex]);
    }

    pub fn tools_tick(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        if !typing && !self.preview {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::I)) {
                self.tools.dropper = !self.tools.dropper;
                if self.tools.dropper {
                    self.status = crate::i18n::t("Eyedropper: click a colour (Shift: for the border, Esc: cancel)");
                }
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::H)) {
                self.tools.history_open = !self.tools.history_open;
            }
        }
        // --open-history / --open-adjust: windows opened for automatic screenshots
        if self.screenshot.is_some() && !self.tools.opened && self.frame_no >= 30 {
            self.tools.opened = true;
            let args: Vec<String> = std::env::args().collect();
            if args.iter().any(|a| a == "--open-history") {
                self.tools.history_open = true;
                if let Some(id) = self.doc.elements.first().map(|e| e.id) {
                    self.sel = vec![id];
                    self.duplicate_selection(30.0);
                    self.commit_state(false);
                }
            }
            if args.iter().any(|a| a == "--open-adjust") {
                if let Some(id) = self.doc.elements.iter().find(|e| !e.image.is_empty()).map(|e| e.id) {
                    self.sel = vec![id];
                    self.open_adjust();
                }
            }
        }
        self.eyedropper(ctx);
        self.history_window(ctx);
        self.adjust_window(ctx);
        if let Some(hex) = self.pending_copy.take() {
            ctx.copy_text(hex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_moves_between_elements_without_their_place_or_text() {
        let mut a = Element::new(1, Kind::Panel);
        (a.fill, a.radius, a.font_size) = ([1, 2, 3, 255], 12.0, 40.0);
        let mut b = Element::new(2, Kind::Button);
        (b.x, b.text) = (50.0, "Go".into());
        Style::of(&a).apply(&mut b);
        assert_eq!((b.fill, b.radius, b.font_size, b.x, b.text.as_str()), ([1, 2, 3, 255], 12.0, 40.0, 50.0, "Go"));
    }

    #[test]
    fn adjustments_change_pixels_and_shape() {
        let mut img = RgbaImage::new(4, 2);
        img.put_pixel(1, 0, image::Rgba([200, 40, 40, 255]));
        img.put_pixel(2, 0, image::Rgba([40, 40, 200, 255]));
        assert_eq!(adjusted(&img, &Adjust::default()), img);
        let trimmed = adjusted(&img, &Adjust { trim: true, ..Default::default() });
        assert_eq!(trimmed.dimensions(), (2, 1));
        assert_eq!(adjusted(&img, &Adjust { turns: 1, ..Default::default() }).dimensions(), (2, 4));
        let grey = adjusted(&img, &Adjust { saturation: -100.0, ..Default::default() });
        let p = grey.get_pixel(1, 0).0;
        assert!(p[0] == p[1] && p[1] == p[2]);
        assert_eq!(adjusted(&img, &Adjust { brightness: 100.0, ..Default::default() }).get_pixel(1, 0).0, [255, 255, 255, 255]);
        assert_eq!(adjusted(&img, &Adjust { flip_x: true, ..Default::default() }).get_pixel(2, 0).0, [200, 40, 40, 255]);
    }

    #[test]
    fn history_steps_are_described() {
        let a = Doc::empty(10.0, 10.0);
        let mut b = a.clone();
        let mut e = Element::new(0, Kind::Panel);
        e.name = "Box".into();
        let id = b.add(e);
        assert_eq!(describe(&a, &b), ("Added", "Box".to_string()));
        let mut c = b.clone();
        c.get_mut(id).unwrap().x = 5.0;
        assert_eq!(describe(&b, &c), ("Changed", "Box".to_string()));
        assert_eq!(describe(&c, &a), ("Removed", "Box".to_string()));
    }
}
