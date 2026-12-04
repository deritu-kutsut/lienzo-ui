//! Export the design as a picture (PNG, JPEG, WebP, BMP) or as a PDF page.
//!
//! The editor draws with egui, so the picture is made by the same painter the canvas uses: a full-screen overlay paints
//! the page at the requested scale, one window-sized tile at a time, takes a screenshot of each tile and stitches them.
//! A transparent PNG/WebP is rendered twice (on white and on black) and the alpha is recovered from the difference.

use eframe::egui::{self, Color32, Id, LayerId, Order, Pos2, Rect, Vec2};
use image::{ImageFormat, RgbaImage};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::model::Doc;
use crate::render::{self, View};

/// Largest picture the export makes, in pixels (width × height); keeps memory below ~270 MB.
pub const MAX_PIXELS: u64 = 32_000_000;
pub const MAX_SIDE: u32 = 16_384;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fmt {
    Png,
    Jpeg,
    WebP,
    Bmp,
    Pdf,
    /// Layered: one layer per element, groups as in the hierarchy.
    Psd,
}

impl Fmt {
    pub const ALL: [Fmt; 6] = [Fmt::Png, Fmt::Jpeg, Fmt::WebP, Fmt::Bmp, Fmt::Pdf, Fmt::Psd];
    pub fn label(self) -> &'static str {
        match self {
            Fmt::Png => "PNG",
            Fmt::Jpeg => "JPEG",
            Fmt::WebP => "WebP",
            Fmt::Bmp => "BMP",
            Fmt::Pdf => "PDF",
            Fmt::Psd => "PSD",
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Fmt::Png => "png",
            Fmt::Jpeg => "jpg",
            Fmt::WebP => "webp",
            Fmt::Bmp => "bmp",
            Fmt::Pdf => "pdf",
            Fmt::Psd => "psd",
        }
    }
    /// Whether the format can store transparency.
    pub fn alpha(self) -> bool {
        matches!(self, Fmt::Png | Fmt::WebP)
    }
}

/// Output size in pixels for a page of `w` × `h` at `scale`, or None when it is empty or too large.
pub fn output_size(w: f32, h: f32, scale: f32) -> Option<(u32, u32)> {
    if !(w.is_finite() && h.is_finite() && scale.is_finite()) || w < 1.0 || h < 1.0 || scale <= 0.0 {
        return None;
    }
    let (pw, ph) = ((w * scale).round() as u64, (h * scale).round() as u64);
    if pw == 0 || ph == 0 || pw > MAX_SIDE as u64 || ph > MAX_SIDE as u64 || pw * ph > MAX_PIXELS {
        return None;
    }
    Some((pw as u32, ph as u32))
}

type Slot = Arc<Mutex<Option<Arc<egui::ColorImage>>>>;

/// An export in progress. `Doc` is a snapshot, so editing is not possible meanwhile anyway (the overlay covers the window).
pub struct Job {
    doc: Doc,
    fmt: Fmt,
    quality: u8,
    scale: f32,
    transparent: bool,
    path: PathBuf,
    w: u32,
    h: u32,
    step: Option<(u32, u32)>,
    tile: u32,
    /// 0 = on white, 1 = on black (transparent export only).
    pass: u8,
    frames: u32,
    requested: bool,
    slot: Slot,
    white: Vec<u8>,
    black: Vec<u8>,
    /// a layered export in progress (`Fmt::Psd`)
    layered: Option<Box<Layered>>,
    /// keep the picture in `result` instead of writing a file
    capture: bool,
    result: Option<(u32, u32, Vec<u8>)>,
}

/// The pictures of a PSD, drawn one after another: the flattened page first, then each layer.
struct Layered {
    plan: Vec<crate::psd_design::Plan>,
    tasks: Vec<crate::psd_design::Task>,
    done: Vec<(u32, u32, Vec<u8>)>,
    composite: Option<Vec<u8>>,
    current: Box<Job>,
}

pub enum Outcome {
    Running,
    Done(PathBuf),
    Failed(String),
}

impl Job {
    pub fn new(doc: &Doc, fmt: Fmt, scale: f32, quality: u8, transparent: bool, path: PathBuf) -> Result<Job, String> {
        let (w, h) = output_size(doc.width, doc.height, scale).ok_or_else(|| "The picture would be too large. Lower the scale.".to_string())?;
        let n = (w as usize) * (h as usize) * 4;
        let transparent = transparent && fmt.alpha();
        Ok(Job {
            doc: doc.clone(),
            fmt,
            quality: quality.clamp(1, 100),
            scale,
            transparent,
            path,
            w,
            h,
            step: None,
            tile: 0,
            pass: 0,
            frames: 0,
            requested: false,
            slot: Arc::new(Mutex::new(None)),
            white: vec![255; n],
            black: if transparent { vec![0; n] } else { Vec::new() },
            layered: None,
            capture: false,
            result: None,
        })
    }

    /// A job that draws `doc` with transparency and keeps the pixels.
    fn capture(doc: &Doc, scale: f32) -> Result<Job, String> {
        let mut job = Job::new(doc, Fmt::Png, scale, 90, true, PathBuf::new())?;
        job.capture = true;
        Ok(job)
    }

    fn layered_step(&mut self, ctx: &egui::Context) -> Option<Outcome> {
        if self.fmt != Fmt::Psd || self.capture {
            return None;
        }
        if self.layered.is_none() {
            let (plan, tasks) = crate::psd_design::plan(&self.doc);
            // every layer is held until the file is written
            let pixels: f64 = tasks.iter().map(|t| (t.doc.width * self.scale) as f64 * (t.doc.height * self.scale) as f64).sum();
            if pixels > 80_000_000.0 {
                return Some(Outcome::Failed("The layers are too large for a PSD. Lower the scale or split the design.".into()));
            }
            let current = match Job::capture(&self.doc, self.scale) {
                Ok(j) => Box::new(j),
                Err(e) => return Some(Outcome::Failed(e)),
            };
            self.layered = Some(Box::new(Layered { plan, tasks, done: Vec::new(), composite: None, current }));
        }
        let state = self.layered.as_mut()?;
        match state.current.step(ctx) {
            Outcome::Running => return Some(Outcome::Running),
            Outcome::Failed(e) => return Some(Outcome::Failed(e)),
            Outcome::Done(_) => {}
        }
        let Some(picture) = state.current.result.take() else { return Some(Outcome::Failed("Could not build the picture".into())) };
        if state.composite.is_none() {
            state.composite = Some(picture.2);
        } else {
            state.done.push(picture);
        }
        if let Some(task) = state.tasks.get(state.done.len()) {
            return Some(match Job::capture(&task.doc, self.scale) {
                Ok(j) => {
                    state.current = Box::new(j);
                    Outcome::Running
                }
                Err(e) => Outcome::Failed(e),
            });
        }
        // places follow the scale of the pictures
        for t in &mut state.tasks {
            t.left = (t.left as f32 * self.scale).round() as i32;
            t.top = (t.top as f32 * self.scale).round() as i32;
        }
        let items = crate::psd_design::layers(&state.plan, &state.tasks, &mut state.done, (self.w, self.h));
        let written = crate::psd::write(self.w, self.h, &items, state.composite.as_deref().unwrap_or_default()).and_then(|bytes| std::fs::write(&self.path, bytes).map_err(|e| format!("Could not save: {}", e)));
        Some(match written {
            Ok(()) => Outcome::Done(self.path.clone()),
            Err(e) => Outcome::Failed(e),
        })
    }

    fn grid(&self) -> (u32, u32) {
        let (sw, sh) = self.step.unwrap_or((self.w, self.h));
        (self.w.div_ceil(sw.max(1)), self.h.div_ceil(sh.max(1)))
    }

    /// Paints the current tile over the whole window and, once it is on screen, takes the screenshot and advances.
    pub fn step(&mut self, ctx: &egui::Context) -> Outcome {
        if let Some(outcome) = self.layered_step(ctx) {
            return outcome;
        }
        let screen = ctx.content_rect();
        let ppp = ctx.pixels_per_point();
        let (tw, th) = ((screen.width() * ppp).floor() as u32, (screen.height() * ppp).floor() as u32);
        if tw < 64 || th < 64 {
            return Outcome::Failed("The window is too small to export. Enlarge it and try again.".into());
        }
        let (sw, sh) = *self.step.get_or_insert((tw, th));
        let (gx, _) = self.grid();
        let (tx, ty) = (self.tile % gx, self.tile / gx);
        let (ox, oy) = (tx * sw, ty * sh);

        // ---- paint
        let painter = ctx.layer_painter(LayerId::new(Order::Debug, Id::new("lienzo_image_export")));
        let base = if self.pass == 0 { Color32::WHITE } else { Color32::BLACK };
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(screen.right().max(tw as f32 / ppp), screen.bottom().max(th as f32 / ppp)));
        painter.rect_filled(full, 0.0, base);
        let zoom = self.scale / ppp;
        let origin = Pos2::new(-(ox as f32) / ppp, -(oy as f32) / ppp);
        let page = Rect::from_min_size(origin, Vec2::new(self.doc.width, self.doc.height) * zoom);
        let vis = page.intersect(full);
        painter.rect_filled(vis, 0.0, render::col(self.doc.background, 1.0));
        let view = View { origin, zoom };
        crate::canvas::paint_doc(&painter, &self.doc, &view, vis, None);
        ctx.request_repaint();

        self.frames += 1;
        if self.frames == 3 && !self.requested {
            self.requested = true;
            *self.slot.lock().unwrap() = None;
            let slot = self.slot.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
            });
        }
        let shot = self.slot.lock().unwrap().take();
        let Some(img) = shot else { return Outcome::Running };

        // ---- copy the tile into its buffer
        let [iw, ih] = img.size;
        let (cw, ch) = ((sw as usize).min(self.w as usize - ox as usize).min(iw), (sh as usize).min(self.h as usize - oy as usize).min(ih));
        let dst = if self.pass == 0 { &mut self.white } else { &mut self.black };
        for y in 0..ch {
            let drow = ((oy as usize + y) * self.w as usize + ox as usize) * 4;
            let srow = y * iw;
            for x in 0..cw {
                let [r, g, b, _] = img.pixels[srow + x].to_srgba_unmultiplied();
                let d = drow + x * 4;
                dst[d] = r;
                dst[d + 1] = g;
                dst[d + 2] = b;
                dst[d + 3] = 255;
            }
        }
        self.frames = 0;
        self.requested = false;
        if self.transparent && self.pass == 0 {
            self.pass = 1;
            return Outcome::Running;
        }
        self.pass = 0;
        self.tile += 1;
        let (gx, gy) = self.grid();
        if self.tile < gx * gy {
            return Outcome::Running;
        }
        match self.finish() {
            Ok(()) => Outcome::Done(self.path.clone()),
            Err(e) => Outcome::Failed(e),
        }
    }

    fn finish(&mut self) -> Result<(), String> {
        let rgba = if self.transparent { matte(&self.white, &self.black) } else { std::mem::take(&mut self.white) };
        if self.capture {
            self.result = Some((self.w, self.h, rgba));
            return Ok(());
        }
        let img = RgbaImage::from_raw(self.w, self.h, rgba).ok_or("Could not build the picture")?;
        save(&img, self.fmt, self.quality, &self.path, self.doc.width, self.doc.height)
    }
}

/// Recovers colour and alpha from the same picture drawn on white and on black.
fn matte(white: &[u8], black: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; white.len()];
    for ((o, w), b) in out.chunks_exact_mut(4).zip(white.chunks_exact(4)).zip(black.chunks_exact(4)) {
        let diff = (0..3).map(|i| w[i] as f32 - b[i] as f32).sum::<f32>() / 3.0;
        let a = (1.0 - diff / 255.0).clamp(0.0, 1.0);
        if a <= 0.002 {
            continue;
        }
        for i in 0..3 {
            o[i] = (b[i] as f32 / a).round().clamp(0.0, 255.0) as u8;
        }
        o[3] = (a * 255.0).round() as u8;
    }
    out
}

fn rgb_of(img: &RgbaImage) -> image::RgbImage {
    image::DynamicImage::ImageRgba8(img.clone()).to_rgb8()
}

/// Writes the picture in the chosen format. `page_w`/`page_h` set the size of a PDF page (1 px = 1 pt).
pub fn save(img: &RgbaImage, fmt: Fmt, quality: u8, path: &std::path::Path, page_w: f32, page_h: f32) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("Could not save: {}", e);
    match fmt {
        Fmt::Psd => Err("a PSD is exported with its layers, not from a flat picture".into()),
        Fmt::Png => img.save_with_format(path, ImageFormat::Png).map_err(|e| err(&e)),
        Fmt::WebP => img.save_with_format(path, ImageFormat::WebP).map_err(|e| err(&e)),
        Fmt::Bmp => rgb_of(img).save_with_format(path, ImageFormat::Bmp).map_err(|e| err(&e)),
        Fmt::Jpeg => std::fs::write(path, jpeg_bytes(img, quality)?).map_err(|e| err(&e)),
        Fmt::Pdf => std::fs::write(path, pdf_bytes(&jpeg_bytes(img, quality.max(90))?, img.width(), img.height(), page_w, page_h)).map_err(|e| err(&e)),
    }
}

fn jpeg_bytes(img: &RgbaImage, quality: u8) -> Result<Vec<u8>, String> {
    let rgb = rgb_of(img);
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100))
        .encode_image(&rgb)
        .map_err(|e| format!("Could not save: {}", e))?;
    Ok(out)
}

/// A one-page PDF whose page is the picture (embedded JPEG), `page_w` × `page_h` points.
pub fn pdf_bytes(jpeg: &[u8], px_w: u32, px_h: u32, page_w: f32, page_h: f32) -> Vec<u8> {
    let (pw, ph) = (page_w.max(1.0), page_h.max(1.0));
    let content = format!("q {pw:.3} 0 0 {ph:.3} 0 0 cm /Im0 Do Q");
    let mut out: Vec<u8> = Vec::with_capacity(jpeg.len() + 1024);
    let mut offsets = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut obj = |out: &mut Vec<u8>, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    obj(&mut out, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    obj(&mut out, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.3} {ph:.3}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>").as_bytes());
    let mut img_obj = format!("<< /Type /XObject /Subtype /Image /Width {px_w} /Height {px_h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", jpeg.len()).into_bytes();
    img_obj.extend_from_slice(jpeg);
    img_obj.extend_from_slice(b"\nendstream");
    obj(&mut out, &img_obj);
    obj(&mut out, format!("<< /Length {} >>\nstream\n{}\nendstream", content.len(), content).as_bytes());
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for o in &offsets {
        out.extend_from_slice(format!("{:010} 00000 n \n", o).as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n", offsets.len() + 1, xref).as_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limits() {
        assert_eq!(output_size(1920.0, 1080.0, 2.0), Some((3840, 2160)));
        assert_eq!(output_size(1920.0, 1080.0, 0.5), Some((960, 540)));
        assert_eq!(output_size(1920.0, 1080.0, 10.0), None);
        assert_eq!(output_size(0.0, 100.0, 1.0), None);
        assert_eq!(output_size(f32::NAN, 100.0, 1.0), None);
    }

    #[test]
    fn matte_recovers_alpha() {
        // opaque red, half-transparent white, fully transparent
        let white = [255, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255];
        let black = [255, 0, 0, 255, 128, 128, 128, 255, 0, 0, 0, 255];
        let o = matte(&white, &black);
        assert_eq!(&o[0..4], &[255, 0, 0, 255]);
        assert!((o[7] as i32 - 128).abs() <= 1 && o[4] >= 254);
        assert_eq!(&o[8..12], &[0, 0, 0, 0]);
    }

    #[test]
    fn pdf_is_well_formed() {
        let img = RgbaImage::from_pixel(8, 6, image::Rgba([10, 200, 30, 255]));
        let jpg = jpeg_bytes(&img, 90).unwrap();
        let pdf = pdf_bytes(&jpg, 8, 6, 8.0, 6.0);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        let tail = String::from_utf8_lossy(&pdf[pdf.len() - 40..]).to_string();
        let at: usize = tail.rsplit("startxref
").next().unwrap().lines().next().unwrap().parse().unwrap();
        assert!(pdf[at..].starts_with(b"xref"));
        assert!(pdf.windows(4).any(|w| w == b"\xFF\xD8\xFF\xE0" || w == b"\xFF\xD8\xFF\xDB"));
    }

    #[test]
    fn formats_write_files() {
        let img = RgbaImage::from_pixel(16, 16, image::Rgba([1, 2, 3, 255]));
        let dir = std::env::temp_dir().join("lienzo_img_export_test");
        std::fs::create_dir_all(&dir).unwrap();
        for f in Fmt::ALL.into_iter().filter(|f| *f != Fmt::Psd) {
            let p = dir.join(format!("t.{}", f.ext()));
            save(&img, f, 90, &p, 16.0, 16.0).unwrap();
            assert!(std::fs::metadata(&p).unwrap().len() > 50, "{:?}", f);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
