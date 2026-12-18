//! The editor window: lesson list on the left, the open lesson on the right.

use applog::applog;
use eframe::egui;
use tapnotes_core::builtins;
use tapnotes_core::file::unique_name;
use tapnotes_core::lesson::Lesson;
use tapnotes_core::store::{LessonId, Store};

use crate::{draw, staff};

/// Font family that holds the music symbols (Segoe UI Symbol).
pub const MUSIC_FONT: &str = "music";

/// Which lesson to show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Builtin(usize),
    Saved(LessonId),
    New,
}

pub struct OpenLesson {
    pub source: Source,
    pub lesson: Lesson,
    pub dirty: bool,
}

impl OpenLesson {
    pub fn read_only(&self) -> bool {
        matches!(self.source, Source::Builtin(_))
    }

    pub fn id(&self) -> Option<LessonId> {
        match self.source {
            Source::Saved(id) => Some(id),
            _ => None,
        }
    }
}

/// An action that waits for the user to answer a question.
enum Pending {
    Switch(Source),
    Delete(LessonId, String),
}

pub struct TapNotesApp {
    store: Result<Store, String>,
    builtins: Vec<Lesson>,
    saved: Vec<(LessonId, String)>,
    open: OpenLesson,
    pending: Option<Pending>,
    /// Last error shown in the red strip.
    error: Option<String>,
}

fn empty_lesson(name: String) -> Lesson {
    Lesson { name, beats: 4, bars: 4, tempo: 80, left: vec![], right: vec![] }
}

impl TapNotesApp {
    pub fn new(store: Result<Store, String>) -> Self {
        let builtins = builtins::all();
        let open = OpenLesson { source: Source::Builtin(0), lesson: builtins[0].clone(), dirty: false };
        let mut app = TapNotesApp { store, builtins, saved: vec![], open, pending: None, error: None };
        app.refresh();
        app
    }

    /// Reloads the list of saved lessons.
    fn refresh(&mut self) {
        let Ok(store) = &self.store else { return };
        match store.list() {
            Ok(list) => self.saved = list,
            Err(e) => {
                applog!(error, DB, 2, "cannot list lessons", P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    /// Every name in use, built-in and saved, so a new name collides with neither.
    fn taken_names(&self) -> Vec<String> {
        self.builtins.iter().map(|l| l.name.clone()).chain(self.saved.iter().map(|(_, n)| n.clone())).collect()
    }

    /// Opens `source`, asking first when the open lesson has unsaved changes.
    fn request_open(&mut self, source: Source) {
        if self.open.dirty {
            self.pending = Some(Pending::Switch(source));
        } else {
            self.open_now(source);
        }
    }

    fn open_now(&mut self, source: Source) {
        let lesson = match source {
            Source::Builtin(i) => self.builtins[i].clone(),
            Source::New => empty_lesson(unique_name("Bài mới", &self.taken_names())),
            Source::Saved(id) => {
                let Ok(store) = &self.store else { return };
                match store.load(id) {
                    Ok(l) => l,
                    Err(e) => {
                        applog!(error, DB, 3, "cannot load lesson", P2("id", id.0), P2("error", e.to_string()));
                        self.error = Some(e.to_string());
                        return;
                    }
                }
            }
        };
        self.open = OpenLesson { source, lesson, dirty: source == Source::New };
    }

    /// Saves a copy of the open lesson under a free name and opens it.
    fn copy_open(&mut self) {
        let mut copy = self.open.lesson.clone();
        copy.name = unique_name(&copy.name, &self.taken_names());
        let Ok(store) = &self.store else { return };
        match store.save(None, &copy) {
            Ok(id) => {
                applog!(info, DB, 4, "lesson copied", P2("name", &copy.name), P2("id", id.0));
                self.refresh();
                self.open = OpenLesson { source: Source::Saved(id), lesson: copy, dirty: false };
            }
            Err(e) => {
                applog!(error, DB, 5, "cannot copy lesson", P2("name", &copy.name), P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    fn delete_now(&mut self, id: LessonId) {
        let Ok(store) = &self.store else { return };
        match store.delete(id) {
            Ok(()) => {
                applog!(info, DB, 6, "lesson deleted", P2("id", id.0));
                self.refresh();
                self.open_now(Source::Builtin(0));
            }
            Err(e) => {
                applog!(error, DB, 7, "cannot delete lesson", P2("id", id.0), P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    fn lesson_list(&mut self, ui: &mut egui::Ui) {
        let mut clicked = None;
        egui::ScrollArea::vertical().auto_shrink(false).max_height(ui.available_height() - 70.0).show(ui, |ui| {
            ui.strong("Bài có sẵn");
            for (i, l) in self.builtins.iter().enumerate() {
                let s = Source::Builtin(i);
                if ui.selectable_label(self.open.source == s, format!("{}. {}", i + 1, l.name)).clicked() {
                    clicked = Some(s);
                }
            }
            ui.add_space(8.0);
            ui.strong("Bài của tôi");
            if self.open.source == Source::New {
                let _ = ui.selectable_label(true, format!("{} (chưa lưu)", self.open.lesson.name));
            }
            for (id, name) in &self.saved {
                let s = Source::Saved(*id);
                if ui.selectable_label(self.open.source == s, name).clicked() {
                    clicked = Some(s);
                }
            }
        });
        if let Some(s) = clicked.filter(|s| *s != self.open.source) {
            self.request_open(s);
        }

        ui.separator();
        let has_store = self.store.is_ok();
        if ui.add_enabled(has_store, egui::Button::new("+ Bài mới")).clicked() {
            self.request_open(Source::New);
        }
        ui.horizontal(|ui| {
            let copy_label = if self.open.read_only() { "Sao chép để sửa" } else { "Sao chép" };
            if ui.add_enabled(has_store && !self.open.dirty, egui::Button::new(copy_label)).clicked() {
                self.copy_open();
            }
            if let Some(id) = self.open.id()
                && ui.button("Xóa").clicked()
            {
                self.pending = Some(Pending::Delete(id, self.open.lesson.name.clone()));
            }
        });
    }

    fn staff(&mut self, ui: &mut egui::Ui) {
        let lesson = &self.open.lesson;
        let width = ui.available_width();
        let probe = draw::layout_for(egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, 0.0)), lesson.bars);
        let height = draw::rows(&probe, lesson.bars) as f32 * staff::SYSTEM_HEIGHT + 20.0;
        let (rect, _response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click_and_drag());
        let lay = draw::layout_for(rect, lesson.bars);
        draw::draw(ui.painter(), lesson, &lay, &draw::Marks::default());
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending else { return };
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| match pending {
            Pending::Switch(_) => {
                ui.label("Bài đang mở có thay đổi chưa lưu.");
                ui.horizontal(|ui| {
                    if ui.button("Bỏ thay đổi").clicked() {
                        answer = Some(true);
                    }
                    if ui.button("Hủy").clicked() {
                        answer = Some(false);
                    }
                });
            }
            Pending::Delete(_, name) => {
                ui.label(format!("Xóa bài «{name}»? Không thể hoàn tác."));
                ui.horizontal(|ui| {
                    if ui.button("Xóa").clicked() {
                        answer = Some(true);
                    }
                    if ui.button("Hủy").clicked() {
                        answer = Some(false);
                    }
                });
            }
        });
        let Some(yes) = answer else { return };
        match self.pending.take() {
            Some(Pending::Switch(s)) if yes => self.open_now(s),
            Some(Pending::Delete(id, _)) if yes => self.delete_now(id),
            _ => {}
        }
    }
}

impl eframe::App for TapNotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Err(e) = &self.store {
            let msg = format!("Không mở được dữ liệu: {e}. Vẫn xem được bài có sẵn.");
            egui::Panel::top("db-error").show(ui, |ui| ui.colored_label(egui::Color32::RED, msg));
        }
        if let Some(e) = self.error.clone() {
            egui::Panel::top("error").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::RED, e);
                    if ui.small_button("✕").clicked() {
                        self.error = None;
                    }
                });
            });
        }
        egui::Panel::left("lessons").default_size(260.0).show(ui, |ui| self.lesson_list(ui));
        egui::CentralPanel::default_margins().show(ui, |ui| {
            ui.heading(&self.open.lesson.name);
            if self.open.read_only() {
                ui.label("Bài có sẵn: chỉ xem. Bấm «Sao chép để sửa» để soạn.");
            }
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.staff(ui));
        });
        self.dialogs(&ctx);
    }
}
