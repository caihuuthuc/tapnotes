//! What each tab shows. Every one of them gives its memory aids.

use eframe::egui::{self, Align2, Frame, Margin, RichText, Role, Sense, Stroke, Ui, WidgetInfo, vec2};
use tapnotes_core::lesson::Hand;
use tapnotes_core::lookup::{Aid, Choice, Found, Intervals, Notes, Picture, Scales};

use crate::app::Cheatsheet;
use crate::look::{ACCENT, BORDER, CANVAS, INK, MUTED, TINT, font, strong};
use crate::{paint, widgets};

fn card() -> Frame {
    Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(Margin::symmetric(7, 6))
}

/// A row of buttons with `label` over it. Gives what was clicked.
fn row(ui: &mut Ui, label: &str, choices: &[Choice]) -> Option<usize> {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        widgets::small(ui, label);
        widgets::choices(ui, choices, ui.available_width(), 30.0, 14.0)
    })
    .inner
}

/// The seven names and the signs beside them, with `label` over them. Gives what was clicked.
fn names(ui: &mut Ui, label: &str, names: &[Choice], signs: &[Choice]) -> (Option<usize>, Option<usize>) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        widgets::small(ui, label);
        ui.horizontal_top(|ui| {
            const GAP: f32 = 14.0;
            ui.spacing_mut().item_spacing.x = GAP;
            // Each of the ten buttons as wide as the others.
            let width = ui.available_width() - GAP;
            let name = widgets::choices(ui, names, width * 0.7, 30.0, 14.0);
            (name, widgets::choices(ui, signs, width * 0.3, 30.0, 15.0))
        })
        .inner
    })
    .inner
}

/// `Khoá Sol` or `Khoá Fa`. Gives whether the bass staff was asked for.
fn staff_choice(ui: &mut Ui, bass: bool) -> Option<bool> {
    let choice = |text: &str, chosen| Choice { text: text.into(), chosen, offered: true };
    widgets::choices(ui, &[choice("Khoá Sol", !bass), choice("Khoá Fa", bass)], 150.0, 26.0, 12.0).map(|i| i == 1)
}

fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(strong(20.0)).color(INK));
}

/// The name of a note, how to count to it and where it is.
fn found(ui: &mut Ui, found: Option<Found>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 12.0, if found.is_some() { TINT } else { CANVAS });
    let at = |x: f32, y: f32| rect.left_center() + vec2(x, y);
    const NONE: &str = "Chưa chọn nốt nào.";
    let said = found.as_ref().map_or(NONE.into(), |f| format!("{}: {}. {}", f.name, f.distance, f.place));
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &said));
    let Some(found) = found else {
        p.text(at(16.0, 0.0), Align2::LEFT_CENTER, NONE, font(14.0), MUTED);
        return;
    };
    let name = p.text(at(16.0, -1.0), Align2::LEFT_CENTER, found.name, strong(22.0), ACCENT);
    let x = name.right() - rect.left() + 16.0;
    p.text(at(x, -9.0), Align2::LEFT_CENTER, found.distance, strong(14.0), INK);
    p.text(at(x, 10.0), Align2::LEFT_CENTER, found.place, font(12.0), MUTED);
}

impl Cheatsheet {
    /// As wide as there is room.
    fn picture(&mut self, ui: &mut Ui, picture: &Picture) -> egui::Rect {
        let size = paint::size(picture, ui.available_width());
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        paint::picture(ui.painter(), &mut self.masks, picture, rect);
        rect
    }

    pub fn notes(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let chosen = self.settings.notes;
        // What the mouse was on when the last frame ended.
        let shown = Notes { note: self.pointed.or(chosen.note), ..chosen };

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::switch(ui, "Hiện hết tên", &mut self.settings.notes.names);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| widgets::small(ui, Notes::HINT));
            });
        });
        let say = |note| {
            let found = Notes { note: Some(note), names: false }.found().expect("a note that is shown");
            format!("{}: {}. {}", found.name, found.distance, found.place)
        };
        let mut touched = Vec::new();
        for (hand, name) in [(Hand::Right, "treble"), (Hand::Left, "bass")] {
            let picture = shown.staff(hand);
            let rect = card().show(ui, |ui| self.picture(ui, &picture)).inner;
            touched.push(paint::spots(ui, &picture, rect, name, Some(&say)));
        }

        found(ui, shown.found());

        let piano = shown.piano();
        let rect = self.picture(ui, &piano);
        touched.push(paint::spots(ui, &piano, rect, "piano", None));

        if let Some(note) = touched.iter().find_map(|t| t.1) {
            self.settings.notes.note = Some(note);
        }
        let pointed = touched.iter().find_map(|t| t.0);
        if pointed != self.pointed {
            self.pointed = pointed;
            ui.ctx().request_repaint();
        }
        widgets::small(ui, Notes::SIGNS);
        Notes::AIDS
    }

    pub fn intervals(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let now = self.settings.intervals;
        let mut next = now;
        let (name, sign) = names(ui, "Nốt dưới", &now.names(), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            widgets::small(ui, "Quãng");
            let all = now.intervals();
            for (first, half) in [0, 7].into_iter().zip(all.chunks(7)) {
                let clicked = widgets::choices(ui, half, ui.available_width(), 30.0, 12.0);
                clicked.into_iter().for_each(|i| next.choose_interval(first + i));
            }
        });

        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let half = (ui.available_width() - 16.0) / 2.0;
                ui.vertical(|ui| {
                    ui.set_width(half);
                    ui.add_space(4.0);
                    staff_choice(ui, now.bass()).into_iter().for_each(|bass| next.choose_staff(bass));
                    self.picture(ui, &now.staff());
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.add_space(38.0);
                    let [notes, interval, semitones] = now.words();
                    title(ui, &notes);
                    ui.label(RichText::new(interval).font(font(14.0)).color(INK));
                    ui.label(RichText::new(semitones).font(font(14.0)).color(MUTED));
                });
            });
        });
        self.picture(ui, &now.piano());
        self.settings.intervals = next;
        Intervals::AIDS
    }

    pub fn scales(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let now = self.settings.scales;
        let mut next = now;
        let (name, sign) = names(ui, "Nốt chủ", &now.names(), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        row(ui, "Loại gam", &now.kinds()).into_iter().for_each(|i| next.choose_kind(i));

        ui.add_space(2.0);
        title(ui, &now.title());
        card().show(ui, |ui| {
            ui.add_space(4.0);
            staff_choice(ui, now.bass()).into_iter().for_each(|bass| next.choose_staff(bass));
            self.picture(ui, &now.staff());
        });
        self.picture(ui, &now.piano());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            widgets::small(ui, Scales::STEPS);
            now.raised().into_iter().for_each(|raised| widgets::small(ui, raised));
        });
        self.settings.scales = next;
        Scales::AIDS
    }
}
