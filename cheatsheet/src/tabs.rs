//! What each tab shows. Every one of them gives its memory aids.

use eframe::egui::{self, Align2, Frame, Margin, RichText, Role, Sense, Stroke, Ui, WidgetInfo, vec2};
use tapnotes_core::lecture::Instrument;
use tapnotes_core::lesson::Hand;
use tapnotes_core::lookup::{Aid, Choice, Chords, Found, Guitar, Intervals, KeyCard, Keys, Lang, Notes, Picture, Scales};

use crate::app::{Cheatsheet, Tab};
use crate::look::{ACCENT, BORDER, CANVAS, INK, MUTED, TINT, font, strong};
use crate::{paint, widgets};

fn card() -> Frame {
    Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(Margin::symmetric(7, 6))
}

/// The height of the buttons to choose with.
const HIGH: f32 = 38.0;

/// A row of buttons with `label` over it. Gives what was clicked.
fn row(ui: &mut Ui, label: &str, choices: &[Choice]) -> Option<usize> {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        widgets::small(ui, label);
        widgets::choices(ui, choices, ui.available_width(), HIGH, 15.0)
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
            let name = widgets::choices(ui, names, width * 0.7, HIGH, 15.0);
            (name, widgets::choices(ui, signs, width * 0.3, HIGH, 16.0))
        })
        .inner
    })
    .inner
}

/// `Khoá Sol` or `Khoá Fa`. Gives the staff that was asked for.
fn staff_choice(ui: &mut Ui, hand: Hand, lang: Lang) -> Option<Hand> {
    let choice = |text: &str, chosen| Choice { text: text.into(), chosen, offered: true };
    let [treble, low] = lang.pick(["Khoá Sol", "Khoá Fa"], ["Treble clef", "Bass clef"]);
    widgets::choices(ui, &[choice(treble, hand == Hand::Right), choice(low, hand == Hand::Left)], 190.0, 34.0, 13.0)
        .map(|i| [Hand::Right, Hand::Left][i])
}

fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(strong(20.0)).color(INK));
}

/// One of the two keys, `width` wide. Gives which of its chords was clicked.
fn key_card(ui: &mut Ui, key: &KeyCard, width: f32) -> Option<usize> {
    let mut clicked = None;
    card().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(width - 16.0);
            ui.spacing_mut().item_spacing.y = 5.0;
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            ui.painter().text(rect.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, &key.name, strong(17.0), INK);
            ui.painter().text(rect.right_center() - vec2(5.0, 0.0), Align2::RIGHT_CENTER, &key.symbol, font(14.0), MUTED);
            for (i, chord) in key.chords.iter().enumerate() {
                if widgets::entry(ui, chord.degree, &chord.name, &chord.symbol).clicked() {
                    clicked = Some(i);
                }
            }
            ui.horizontal(|ui| {
                ui.add_space(1.0);
                widgets::small(ui, &key.fact);
            });
        });
    });
    clicked
}

/// The name of a note, how to count to it and where it is.
fn found(ui: &mut Ui, found: Option<Found>, lang: Lang) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 12.0, if found.is_some() { TINT } else { CANVAS });
    let at = |x: f32, y: f32| rect.left_center() + vec2(x, y);
    let none = lang.pick("Chưa chọn nốt nào.", "No note chosen yet.");
    let said = found.as_ref().map_or(none.into(), |f| format!("{}, {}: {}. {}", f.name, f.symbol, f.distance, f.place));
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &said));
    let Some(found) = found else {
        p.text(at(16.0, 0.0), Align2::LEFT_CENTER, none, font(14.0), MUTED);
        return;
    };
    let name = p.text(at(16.0, -1.0), Align2::LEFT_CENTER, found.name, strong(22.0), ACCENT);
    let symbol = p.text(at(name.right() - rect.left() + 8.0, 1.0), Align2::LEFT_CENTER, found.symbol, font(16.0), ACCENT);
    let x = symbol.right() - rect.left() + 16.0;
    p.text(at(x, -9.0), Align2::LEFT_CENTER, found.distance, strong(14.0), INK);
    p.text(at(x, 10.0), Align2::LEFT_CENTER, found.place, font(12.0), MUTED);
}

impl Cheatsheet {
    /// The keys of a tab under those of a whole piano, which show where they are. Gives the place of the first.
    fn piano(&mut self, ui: &mut Ui, whole: &Picture, keys: &Picture) -> egui::Rect {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            self.picture(ui, whole);
            self.picture(ui, keys)
        })
        .inner
    }

    /// As wide as there is room.
    fn picture(&mut self, ui: &mut Ui, picture: &Picture) -> egui::Rect {
        let size = paint::size(picture, ui.available_width());
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        paint::picture(ui.painter(), &mut self.masks, picture, rect);
        rect
    }

    /// A card with the choice of staff and `staff` under it, and `words` on the right. Gives the
    /// staff that was asked for.
    fn beside(&mut self, ui: &mut Ui, hand: Hand, staff: &Picture, words: impl FnOnce(&mut Ui)) -> Option<Hand> {
        card()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let half = (ui.available_width() - 16.0) / 2.0;
                    let clicked = ui.vertical(|ui| {
                        ui.set_width(half);
                        ui.add_space(4.0);
                        let clicked = staff_choice(ui, hand, self.settings.lang);
                        self.picture(ui, staff);
                        clicked
                    });
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add_space(12.0);
                        words(ui);
                    });
                    clicked.inner
                })
                .inner
            })
            .inner
    }

    pub fn notes(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, chosen) = (self.settings.lang, self.settings.notes);
        // What the mouse was on when the last frame ended.
        let shown = Notes { note: self.pointed.or(chosen.note), ..chosen };

        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::switch(ui, lang.pick("Hiện hết tên", "All names"), &mut self.settings.notes.names);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| widgets::small(ui, Notes::hint(lang)));
            });
        });
        let say = |note| {
            let found = Notes { note: Some(note), names: false }.found(lang).expect("a note that is shown");
            format!("{}, {}: {}. {}", found.name, found.symbol, found.distance, found.place)
        };
        let mut touched = Vec::new();
        for (hand, name) in [(Hand::Right, "treble"), (Hand::Left, "bass")] {
            let picture = shown.staff(hand, lang);
            let rect = card().show(ui, |ui| self.picture(ui, &picture)).inner;
            touched.push(paint::spots(ui, &picture, rect, name, Some(&say)));
        }

        found(ui, shown.found(lang), lang);

        let piano = shown.piano(lang);
        let rect = self.piano(ui, &shown.whole_piano(), &piano);
        touched.push(paint::spots(ui, &piano, rect, "piano", None));

        if let Some(note) = touched.iter().find_map(|t| t.1) {
            self.settings.notes.note = Some(note);
        }
        let pointed = touched.iter().find_map(|t| t.0);
        if pointed != self.pointed {
            self.pointed = pointed;
            ui.ctx().request_repaint();
        }
        widgets::small(ui, Notes::about_signs(lang));
        lang.pick(Notes::AIDS, Notes::AIDS_EN)
    }

    pub fn intervals(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, now) = (self.settings.lang, self.settings.intervals);
        let mut next = now;
        let (name, sign) = names(ui, lang.pick("Nốt dưới", "Lower note"), &now.names(lang), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            widgets::small(ui, lang.pick("Quãng", "Interval"));
            let all = now.intervals(lang);
            for (first, half) in [0, 7].into_iter().zip(all.chunks(7)) {
                let clicked = widgets::choices(ui, half, ui.available_width(), HIGH, 13.0);
                clicked.into_iter().for_each(|i| next.choose_interval(first + i));
            }
        });

        let [notes, interval, semitones] = now.words(lang);
        let mut listen = false;
        self.beside(ui, now.hand(), &now.staff(lang), |ui| {
            title(ui, &notes);
            ui.label(RichText::new(interval).font(font(14.0)).color(INK));
            ui.label(RichText::new(semitones).font(font(14.0)).color(MUTED));
            ui.add_space(4.0);
            listen = widgets::listen(ui, lang).clicked();
        })
        .into_iter()
        .for_each(|hand| next.choose_staff(hand));
        self.piano(ui, &now.whole_piano(), &now.piano(lang));
        if listen {
            self.player.start(Instrument::Piano, now.sound());
        }
        self.settings.intervals = next;
        lang.pick(Intervals::AIDS, Intervals::AIDS_EN)
    }

    pub fn scales(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, now) = (self.settings.lang, self.settings.scales);
        let mut next = now;
        let (name, sign) = names(ui, lang.pick("Nốt chủ", "Tonic"), &now.names(lang), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        row(ui, lang.pick("Loại gam", "Kind of scale"), &now.kinds(lang)).into_iter().for_each(|i| next.choose_kind(i));

        ui.horizontal(|ui| {
            title(ui, &now.title(lang));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::listen(ui, lang).clicked() {
                    self.player.start(Instrument::Piano, now.sound());
                }
            });
        });
        card().show(ui, |ui| {
            ui.add_space(4.0);
            staff_choice(ui, now.hand(), lang).into_iter().for_each(|hand| next.choose_staff(hand));
            self.picture(ui, &now.staff(lang));
        });
        self.piano(ui, &now.whole_piano(), &now.piano());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            widgets::small(ui, Scales::about_steps(lang));
            now.raised(lang).into_iter().for_each(|raised| widgets::small(ui, raised));
        });
        self.settings.scales = next;
        lang.pick(Scales::AIDS, Scales::AIDS_EN)
    }

    pub fn keys_of(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, now) = (self.settings.lang, self.settings.keys);
        let mut next = now;
        row(ui, lang.pick("Hoá biểu", "Key signature"), &now.signatures()).into_iter().for_each(|i| next.choose_signature(i));
        let [count, signs] = now.words(lang);
        self.beside(ui, now.hand(), &now.staff(), |ui| {
            ui.add_space(26.0);
            ui.label(RichText::new(count).font(strong(16.0)).color(INK));
            ui.label(RichText::new(signs).font(font(14.0)).color(MUTED));
        })
        .into_iter()
        .for_each(|hand| next.choose_staff(hand));

        let opened = ui.horizontal_top(|ui| {
            const GAP: f32 = 8.0;
            ui.spacing_mut().item_spacing.x = GAP;
            let width = (ui.available_width() - GAP) / 2.0;
            now.cards(lang).map(|key| key_card(ui, &key, width))
        });
        widgets::small(ui, Keys::hint(lang));
        for (minor, clicked) in [false, true].into_iter().zip(opened.inner) {
            if let Some(i) = clicked {
                self.settings.chords = now.open(minor, i);
                self.settings.tab = Tab::Chords;
            }
        }
        self.settings.keys = next;
        lang.pick(Keys::AIDS, Keys::AIDS_EN)
    }

    pub fn chords(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, now) = (self.settings.lang, self.settings.chords);
        let mut next = now;
        let (name, sign) = names(ui, lang.pick("Nốt gốc", "Root"), &now.names(lang), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        row(ui, lang.pick("Loại hợp âm", "Kind of chord"), &now.kinds(lang)).into_iter().for_each(|i| next.choose_kind(i));
        row(ui, lang.pick("Thể", "Inversion"), &now.inversions(lang)).into_iter().for_each(|i| next.choose_inversion(i));
        let [name, lowest, semitones] = now.words(lang);
        let mut listen = false;
        self.beside(ui, now.hand(), &now.staff(lang), |ui| {
            title(ui, &name);
            ui.label(RichText::new(lowest).font(font(14.0)).color(INK));
            ui.label(RichText::new(semitones).font(font(14.0)).color(MUTED));
            ui.add_space(4.0);
            listen = widgets::listen(ui, lang).clicked();
        })
        .into_iter()
        .for_each(|hand| next.choose_staff(hand));
        self.piano(ui, &now.whole_piano(), &now.piano(lang));
        widgets::small(ui, Chords::about_root(lang));
        if listen {
            self.player.start(Instrument::Piano, now.sound());
        }
        self.settings.chords = next;
        lang.pick(Chords::AIDS, Chords::AIDS_EN)
    }

    pub fn guitar(&mut self, ui: &mut Ui) -> &'static [Aid] {
        let (lang, now) = (self.settings.lang, self.settings.guitar);
        let mut next = now;
        let (name, sign) = names(ui, lang.pick("Nốt, hoặc nốt gốc", "Note, or root"), &now.names(lang), &now.signs());
        name.into_iter().for_each(|i| next.choose_name(i));
        sign.into_iter().for_each(|i| next.choose_sign(i));
        row(ui, lang.pick("Tra gì", "What to look up"), &now.kinds(lang)).into_iter().for_each(|i| next.choose_kind(i));
        let octaves = now.octaves();
        if !octaves.is_empty() {
            row(ui, lang.pick("Quãng tám", "Octave"), &octaves).into_iter().for_each(|i| next.choose_octave(i));
        }

        ui.horizontal(|ui| {
            title(ui, &now.title(lang));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::listen(ui, lang).clicked() {
                    self.player.start(Instrument::Guitar, now.sound());
                }
            });
        });
        let words = |ui: &mut Ui| {
            for line in now.words(lang) {
                ui.label(RichText::new(line).font(font(14.0)).color(INK));
            }
        };
        match now.staff() {
            Some(staff) => {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let half = (ui.available_width() - 16.0) / 2.0;
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            self.picture(ui, &staff);
                        });
                        ui.add_space(12.0);
                        ui.vertical(words);
                    });
                });
            }
            None => words(ui),
        }
        self.picture(ui, &now.neck(lang));
        widgets::small(ui, now.about(lang));
        self.settings.guitar = next;
        lang.pick(Guitar::AIDS, Guitar::AIDS_EN)
    }
}
