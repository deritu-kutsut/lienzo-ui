//! Between designs and PSD layers: which picture each element needs when exporting, and the design a PSD becomes.

use crate::model::{Doc, Element, Kind};
use crate::psd::{Item, Layer};
use std::path::Path;

/// A layer to be drawn: the small design that shows only its element, and where the picture goes.
pub struct Task {
    pub doc: Doc,
    pub left: i32,
    pub top: i32,
}

/// A layer tree whose pictures are still to be drawn (index into the tasks).
pub enum Plan {
    Draw { name: String, task: usize, visible: bool },
    Fill { name: String, color: [u8; 4] },
    Group { name: String, visible: bool, items: Vec<Plan> },
}

fn layer_name(e: &Element) -> String {
    if e.name.trim().is_empty() { format!("{:?}", e.kind) } else { e.name.clone() }
}

fn plan_element(doc: &Doc, e: &Element, clip: [f32; 4], depth: usize, tasks: &mut Vec<Task>) -> Option<Plan> {
    let name = layer_name(e);
    let kids: Vec<&Element> = if depth > crate::model::MAX_DEPTH + 2 { Vec::new() } else { doc.elements.iter().filter(|c| c.parent == Some(e.id) && c.id != e.id).collect() };
    let [x0, y0, x1, y1] = e.aabb();
    let spread = e.stroke_w.max(0.0) + if e.shadow.on { e.shadow.offset[0].abs().max(e.shadow.offset[1].abs()) } else { 0.0 } + 2.0;
    let bx = (x0 - spread).max(clip[0]).floor();
    let by = (y0 - spread).max(clip[1]).floor();
    let bw = (x1 + spread).min(clip[2]).ceil() - bx;
    let bh = (y1 + spread).min(clip[3]).ceil() - by;
    let own = if e.kind == Kind::Empty || bw < 1.0 || bh < 1.0 {
        None
    } else {
        let mut one = doc.clone();
        let mut el = e.clone();
        el.parent = None;
        el.visible = true;
        el.mask = false;
        el.layout = Default::default();
        el.x -= bx;
        el.y -= by;
        one.width = bw;
        one.height = bh;
        one.background = [0, 0, 0, 0];
        one.portrait = None;
        one.elements = vec![el];
        tasks.push(Task { doc: one, left: bx as i32, top: by as i32 });
        Some(tasks.len() - 1)
    };
    if kids.is_empty() {
        return own.map(|task| Plan::Draw { name, task, visible: e.visible });
    }
    let inside = if e.mask || e.kind == Kind::ScrollView { [clip[0].max(x0), clip[1].max(y0), clip[2].min(x1), clip[3].min(y1)] } else { clip };
    let mut items = Vec::new();
    if let Some(task) = own {
        items.push(Plan::Draw { name: format!("{} (shape)", name), task, visible: true });
    }
    items.extend(kids.iter().filter_map(|c| plan_element(doc, c, inside, depth + 1, tasks)));
    Some(Plan::Group { name, visible: e.visible, items })
}

/// The layers of a design (bottom to top) and the pictures that must be drawn for them.
pub fn plan(doc: &Doc) -> (Vec<Plan>, Vec<Task>) {
    let mut tasks = Vec::new();
    let mut out = Vec::new();
    if doc.has_background() {
        out.push(Plan::Fill { name: "Background".into(), color: doc.background });
    }
    let page = [0.0, 0.0, doc.width, doc.height];
    out.extend(doc.elements.iter().filter(|e| e.parent.is_none()).filter_map(|e| plan_element(doc, e, page, 0, &mut tasks)));
    (out, tasks)
}

/// The layer tree once every task has its picture (`pictures[i]` = width, height, RGBA of task `i`).
/// The pictures are moved into the layers, not copied.
pub fn layers(plan: &[Plan], tasks: &[Task], pictures: &mut [(u32, u32, Vec<u8>)], page: (u32, u32)) -> Vec<Item> {
    plan.iter()
        .filter_map(|p| match p {
            Plan::Draw { name, task, visible } => {
                let (t, (w, h, rgba)) = (tasks.get(*task)?, pictures.get_mut(*task)?);
                Some(Item::Layer(Layer { name: name.clone(), left: t.left, top: t.top, width: *w, height: *h, rgba: std::mem::take(rgba), visible: *visible, opacity: 255 }))
            }
            Plan::Fill { name, color } => Some(Item::Layer(Layer { name: name.clone(), left: 0, top: 0, width: page.0, height: page.1, rgba: color.repeat((page.0 * page.1) as usize), visible: true, opacity: 255 })),
            Plan::Group { name, visible, items } => Some(Item::Group { name: name.clone(), visible: *visible, opacity: 255, items: layers(items, tasks, pictures, page) }),
        })
        .collect()
}

fn add_items(doc: &mut Doc, items: &[Item], parent: Option<u64>, depth: usize, save: &mut dyn FnMut(&str, &Layer) -> Result<String, String>, warnings: &mut Vec<String>) {
    for item in items {
        match item {
            Item::Layer(l) => {
                if l.rgba.chunks_exact(4).all(|p| p[3] == 0) {
                    continue;
                }
                match save(&l.name, l) {
                    Ok(file) => {
                        let mut e = Element::new(0, Kind::Image);
                        e.name = l.name.clone();
                        e.image = file;
                        (e.x, e.y, e.w, e.h) = (l.left as f32, l.top as f32, l.width as f32, l.height as f32);
                        e.fill = [255, 255, 255, 255];
                        e.fill2 = [255, 255, 255, 255];
                        e.radius = 0.0;
                        e.stroke_w = 0.0;
                        e.text = String::new();
                        e.opacity = l.opacity as f32 / 255.0;
                        e.visible = l.visible;
                        e.parent = parent;
                        doc.add(e);
                    }
                    Err(err) => warnings.push(format!("{}: {}", l.name, err)),
                }
            }
            Item::Group { name, visible, opacity, items } => {
                if depth >= crate::model::MAX_DEPTH {
                    add_items(doc, items, parent, depth, save, warnings);
                    continue;
                }
                let mut e = Element::new(0, Kind::Empty);
                e.name = name.clone();
                e.parent = parent;
                e.visible = *visible;
                e.opacity = *opacity as f32 / 255.0;
                e.text = String::new();
                let id = doc.add(e);
                add_items(doc, items, Some(id), depth + 1, save, warnings);
                // the group's box holds what is inside it
                let boxes: Vec<[f32; 4]> = doc.elements.iter().filter(|c| c.parent == Some(id)).map(|c| c.aabb()).collect();
                let all = boxes.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
                if let Some(g) = doc.elements.iter_mut().find(|c| c.id == id) {
                    if boxes.is_empty() {
                        (g.x, g.y, g.w, g.h) = (0.0, 0.0, 1.0, 1.0);
                    } else {
                        (g.x, g.y, g.w, g.h) = (all[0], all[1], all[2] - all[0], all[3] - all[1]);
                    }
                }
            }
        }
    }
}

/// A new design from a PSD file. Every layer's picture is saved with `save`, which returns its library file name.
pub fn import_with(path: &Path, mut save: impl FnMut(&str, &Layer) -> Result<String, String>) -> Result<(Doc, Vec<String>), String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > 200 * 1024 * 1024 {
        return Err("the PSD file is too large".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let (w, h, items) = crate::psd::read(&bytes)?;
    let mut doc = Doc::empty(w as f32, h as f32);
    doc.title = path.file_stem().map(|s| s.to_string_lossy().chars().take(80).collect()).unwrap_or_else(|| "PSD".into());
    doc.background = [0, 0, 0, 0];
    let mut warnings = Vec::new();
    add_items(&mut doc, &items, None, 0, &mut save, &mut warnings);
    if doc.elements.is_empty() {
        return Err("the PSD has no visible layers to import".into());
    }
    Ok((doc, warnings))
}

/// [`import_with`] saving the pictures into the image library.
pub fn import(path: &Path) -> Result<(Doc, Vec<String>), String> {
    let mut library = crate::library::Library::default();
    import_with(path, |name, l| library.add_picture(name, l.width, l.height, &l.rgba))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::template;

    #[test]
    fn every_template_has_a_layer_plan_inside_the_page() {
        for i in 0..crate::model::TEMPLATES.len() {
            let d = template(i, 1920.0, 1080.0);
            let (_, tasks) = plan(&d);
            for t in tasks {
                assert!(t.left >= 0 && t.top >= 0 && t.left as f32 + t.doc.width <= 1921.0 && t.top as f32 + t.doc.height <= 1081.0, "template {}", i);
            }
        }
    }

    #[test]
    fn an_exported_plan_comes_back_as_elements() {
        let d = template(3, 640.0, 360.0);
        let (p, tasks) = plan(&d);
        let mut pictures: Vec<(u32, u32, Vec<u8>)> = tasks.iter().map(|t| (t.doc.width as u32, t.doc.height as u32, vec![200; (t.doc.width as usize) * (t.doc.height as usize) * 4])).collect();
        let items = layers(&p, &tasks, &mut pictures, (640, 360));
        let file = std::env::temp_dir().join(format!("lienzo_psd_{}.psd", std::process::id()));
        std::fs::write(&file, crate::psd::write(640, 360, &items, &vec![255; 640 * 360 * 4]).unwrap()).unwrap();
        let mut n = 0;
        let (back, warnings) = import_with(&file, |_, _| {
            n += 1;
            Ok(format!("{}.png", n))
        })
        .unwrap();
        assert!(warnings.is_empty());
        assert!(back.elements.len() >= tasks.len());
        assert_eq!((back.width, back.height), (640.0, 360.0));
        let _ = std::fs::remove_file(file);
    }
}
