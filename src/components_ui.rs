//! Inspector block of the registered components (see `components.rs`): one row per property of the selected element's
//! component, and the problems found by `components::validate`.

use crate::components::{self as comp, PropType};
use crate::i18n::t;
use crate::mcprofile::Profile;
use crate::model::{Doc, Element};
use crate::theme::{MUTED, PANEL_DARK};
use eframe::egui::{self, Color32, Margin, RichText};
use serde_json::{json, Value};

/// What the inspector needs to know about the design: the active inventory profile and the Item elements to choose from.
pub struct Ctx {
    pub profile: Option<(&'static Profile, crate::mcprofile::Layout)>,
    pub items: Vec<(u64, String)>,
}

impl Ctx {
    pub fn of(doc: &Doc) -> Ctx {
        let profile = crate::mcprofile::of_doc(doc).map(|p| (p, crate::mcprofile::layout(doc, p)));
        let items = doc.elements.iter().filter(|e| comp::marker(e) == Some("Item")).map(|e| (e.id, e.name.clone())).collect();
        Ctx { profile, items }
    }
}

/// Inspector row of the pieces of the Minecraft palette that have a value (the filled part of a progress bar).
pub fn piece_inspector(ui: &mut egui::Ui, e: &mut Element) {
    let Some(mut pct) = crate::mcpieces::bar_value(e) else { return };
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("Bar value")).size(11.5).color(MUTED()));
        if ui.add(egui::Slider::new(&mut pct, 0..=100).suffix(" %")).changed() {
            crate::mcpieces::set_progress(e, pct);
        }
    });
}

/// The items whose name has all the words of `query` (any case, spaces or underscores), at most `limit`.
pub fn filter_names<'a>(names: &'a [String], query: &str, limit: usize) -> Vec<&'a String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_uppercase().replace(' ', "_")).collect();
    names.iter().filter(|n| words.iter().all(|w| n.contains(w.as_str()))).take(limit).collect()
}

/// Search box and list of the loaded items, each with its picture. Returns the one the person clicked.
pub fn item_picker(ui: &mut egui::Ui, names: &[String], filter: &mut String) -> Option<String> {
    ui.add(egui::TextEdit::singleline(filter).hint_text(t("Search an item…")).desired_width(220.0));
    let mut picked = None;
    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
        for n in filter_names(names, filter, 300) {
            ui.horizontal(|ui| {
                if let Some(tex) = crate::mcicons::texture(ui.ctx(), n) {
                    ui.add(egui::Image::new((tex.id(), egui::Vec2::splat(18.0))));
                }
                if ui.selectable_label(false, n).clicked() {
                    picked = Some(n.clone());
                }
            });
        }
    });
    picked
}

/// Draws the block when `e` has a registered component. Edits go into `e.targets` like any other inspector field.
pub fn inspector(ui: &mut egui::Ui, e: &mut Element, ctx: &Ctx) {
    let Some(def) = comp::of(e) else { return };
    ui.add_space(4.0);
    egui::Frame::new().fill(PANEL_DARK()).corner_radius(6.0).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::CollapsingHeader::new(RichText::new(t(def.label)).strong().size(12.5)).id_salt("component_block").default_open(true).show(ui, |ui| {
            ui.label(RichText::new(t(def.help)).small().color(MUTED()));
            egui::Grid::new("component_props").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                for pd in def.props {
                    ui.label(RichText::new(t(pd.label)).size(11.5).color(MUTED())).on_hover_text(t(pd.help));
                    let current = comp::value_or_default(e, pd);
                    let is_slot = def.id == "InventorySlot";
                    let new: Option<Value> = match pd.ty {
                        // the Item of a slot is chosen from the Item elements of the design
                        PropType::Int { .. } if is_slot && pd.key == "item" => {
                            let cur = current.as_u64().unwrap_or(0);
                            let name = ctx.items.iter().find(|(id, _)| *id == cur).map(|(_, n)| n.clone());
                            let mut sel = cur;
                            egui::ComboBox::from_id_salt("component_item").selected_text(name.unwrap_or_else(|| if cur == 0 { t("None") } else { format!("#{cur}") })).show_ui(ui, |ui| {
                                ui.selectable_value(&mut sel, 0, t("None"));
                                for (id, n) in &ctx.items {
                                    ui.selectable_value(&mut sel, *id, n);
                                }
                            });
                            (sel != cur).then(|| json!(sel))
                        }
                        PropType::Text { max } if def.id == "Item" && pd.key == "material" => {
                            let mut s = current.as_str().unwrap_or("").to_string();
                            let changed = ui
                                .horizontal(|ui| {
                                    // the picture of the item, when the person loaded the textures of their game
                                    if let Some(tex) = crate::mcicons::texture(ui.ctx(), &s) {
                                        ui.add(egui::Image::new((tex.id(), egui::Vec2::splat(24.0))));
                                    }
                                    let mut changed = ui.add(egui::TextEdit::singleline(&mut s).char_limit(max).desired_width((ui.available_width() - 30.0).max(40.0))).on_hover_text(t(pd.help)).changed();
                                    if let Some(version) = crate::mcicons::active() {
                                        // the popup has a text box: a click inside it must not close it (only a click outside, or a pick)
                                        let config = egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
                                        egui::containers::menu::MenuButton::new("▾").config(config).ui(ui, |ui| {
                                            let key = egui::Id::new(("mc_item_names", version));
                                            let names: std::sync::Arc<Vec<String>> = ui.data_mut(|d| d.get_temp(key)).unwrap_or_else(|| std::sync::Arc::new(crate::mcicons::names()));
                                            ui.data_mut(|d| d.insert_temp(key, names.clone()));
                                            let fkey = egui::Id::new("mc_item_filter");
                                            let mut filter: String = ui.data_mut(|d| d.get_temp(fkey)).unwrap_or_default();
                                            let picked = item_picker(ui, &names, &mut filter);
                                            ui.data_mut(|d| d.insert_temp(fkey, filter));
                                            if let Some(n) = picked {
                                                s = n;
                                                changed = true;
                                                ui.close();
                                            }
                                        });
                                    }
                                    changed
                                })
                                .inner;
                            changed.then(|| json!(s))
                        }
                        PropType::Text { max } => {
                            let mut s = current.as_str().unwrap_or("").to_string();
                            let r = ui.add(egui::TextEdit::singleline(&mut s).char_limit(max).desired_width(ui.available_width()));
                            r.on_hover_text(t(pd.help)).changed().then(|| json!(s))
                        }
                        PropType::Int { min, max } => {
                            let mut n = current.as_i64().unwrap_or(min).clamp(min, max);
                            ui.add(egui::DragValue::new(&mut n).range(min..=max)).changed().then(|| json!(n))
                        }
                        PropType::Bool => {
                            let mut b = current.as_bool().unwrap_or(false);
                            ui.checkbox(&mut b, "").changed().then(|| json!(b))
                        }
                        PropType::Choice(list) => {
                            let mut sel = current.as_str().unwrap_or(list[0]).to_string();
                            let before = sel.clone();
                            egui::ComboBox::from_id_salt(("component_choice", pd.key)).selected_text(&sel).show_ui(ui, |ui| {
                                for c in list {
                                    ui.selectable_value(&mut sel, c.to_string(), *c);
                                }
                            });
                            (sel != before).then(|| json!(sel))
                        }
                        PropType::Lines { max_lines, max_len } => {
                            let lines: Vec<&str> = current.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
                            let mut text = lines.join("\n");
                            let r = ui.add(egui::TextEdit::multiline(&mut text).desired_rows(3).desired_width(ui.available_width()));
                            r.changed().then(|| {
                                let v: Vec<String> = text.lines().take(max_lines).map(|l| l.chars().take(max_len).collect()).collect();
                                json!(v)
                            })
                        }
                    };
                    if let Some(v) = new {
                        comp::set(e, pd.key, v);
                        // with the inventory profile a slot index moves the element to that cell
                        if let (true, "slot", Some((_, l)), Some(n)) = (is_slot, pd.key, ctx.profile.as_ref(), comp::get(e, "slot").and_then(|v| v.as_i64())) {
                            if n < l.slot_count() {
                                crate::mcprofile::place_in_slot(e, l, n);
                            }
                        }
                    }
                    ui.end_row();
                }
            });
            if let (true, Some((_, l))) = (def.id == "InventorySlot", ctx.profile.as_ref()) {
                if ui.button(t("Snap to slot cell")).on_hover_text(t("Moves and resizes the element onto the cell of its slot index; if it is over another cell, that cell's index is taken")).clicked() {
                    let n = crate::mcprofile::slot_under(e, l).or_else(|| comp::get(e, "slot").and_then(|v| v.as_i64()).filter(|n| *n < l.slot_count())).unwrap_or(0);
                    comp::set(e, "slot", json!(n));
                    crate::mcprofile::place_in_slot(e, l, n);
                }
            }
            for issue in comp::validate(e) {
                let color = if issue.error { Color32::from_rgb(235, 80, 90) } else { Color32::from_rgb(230, 170, 60) };
                ui.label(RichText::new(issue.message()).small().color(color));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::filter_names;

    #[test]
    fn the_search_matches_every_word_in_any_case() {
        let names: Vec<String> = ["DIAMOND_SWORD", "DIAMOND_PICKAXE", "GOLDEN_SWORD", "STONE"].iter().map(|s| s.to_string()).collect();
        let found = |q: &str| filter_names(&names, q, 10).into_iter().cloned().collect::<Vec<_>>();
        assert_eq!(found("sword"), vec!["DIAMOND_SWORD", "GOLDEN_SWORD"]);
        assert_eq!(found("diamond sword"), vec!["DIAMOND_SWORD"]);
        assert_eq!(found("  "), names, "an empty search lists everything");
        assert!(found("zzz").is_empty());
        assert_eq!(filter_names(&names, "", 2).len(), 2, "the list is limited");
    }
}
