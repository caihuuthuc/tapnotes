//! The buttons of the window.

use eframe::egui::{
    self, Align2, Color32, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Widget, WidgetInfo, pos2, vec2,
};
use tapnotes_core::lookup::{Aid, Choice, Lang};

use crate::look::{ACCENT, BORDER, CANVAS, FADED, INK, LIGHT, MUTED, TINT, font, strong};

/// A ring around what has the keyboard.
fn focus_ring(ui: &Ui, response: &Response, corner: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect.expand(1.0), corner + 1.0, (2.0, ACCENT), StrokeKind::Outside);
    }
}

pub fn tab(ui: &mut Ui, name: &str, open: bool) -> Response {
    let (font, ink) = if open { (strong(14.0), INK) } else { (font(14.0), MUTED) };
    let text = ui.painter().layout_no_wrap(name.to_string(), font, ink);
    let (rect, response) = ui.allocate_exact_size(vec2(text.size().x + 20.0, 44.0), Sense::click());
    let ink = if response.hovered() { INK } else { ink };
    ui.painter().galley_with_override_text_color(rect.center() - text.size() / 2.0, text, ink);
    if open {
        let line = egui::Rect::from_min_max(pos2(rect.left() + 4.0, rect.bottom() - 2.0), rect.max - vec2(4.0, 0.0));
        ui.painter().rect_filled(line, 0.0, INK);
    }
    focus_ring(ui, &response, 4.0);
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, open, name));
    response
}

/// The button that keeps the window above the others.
pub fn pin(ui: &mut Ui, on: bool, lang: Lang) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(36.0, 38.0), Sense::click());
    let (fill, edge, ink) = match (on, response.hovered()) {
        (true, false) => (TINT, TINT, ACCENT),
        (true, true) => (TINT, ACCENT, ACCENT),
        (false, false) => (Color32::WHITE, BORDER, MUTED),
        (false, true) => (Color32::WHITE, ACCENT, MUTED),
    };
    ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    // A head, a waist with its brim, and a needle.
    let shape = |points: &[(f32, f32)]| {
        let points = points.iter().map(|&(x, y)| rect.center() + vec2(x, y)).collect();
        Shape::convex_polygon(points, ink, Stroke::NONE)
    };
    ui.painter().extend([
        shape(&[(-4.0, -8.0), (4.0, -8.0), (4.0, -6.5), (2.8, -5.5), (-2.8, -5.5), (-4.0, -6.5)]),
        shape(&[(-2.8, -5.6), (2.8, -5.6), (2.8, -1.0), (-2.8, -1.0)]),
        shape(&[(-2.8, -1.1), (2.8, -1.1), (5.5, 2.0), (5.5, 3.5), (-5.5, 3.5), (-5.5, 2.0)]),
        shape(&[(-0.7, 3.4), (0.7, 3.4), (0.7, 9.0), (-0.7, 9.0)]),
    ]);
    focus_ring(ui, &response, 8.0);
    let name = lang.pick("Luôn nằm trên cùng", "Always on top");
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, name));
    response.on_hover_text(name)
}

/// The button that hides the window.
pub fn close(ui: &mut Ui, lang: Lang) -> Response {
    let lines = [-5.0, 5.0].map(|y| [vec2(-5.0, y), vec2(5.0, -y)]);
    icon(ui, lang.pick("Ẩn", "Hide"), &lines)
}

/// The button of the menu.
pub fn menu(ui: &mut Ui) -> Response {
    icon(ui, "Menu", &[-5.0, 0.0, 5.0].map(|y| [vec2(-6.5, y), vec2(6.5, y)]))
}

/// A button without a fill, drawn with `lines` around its middle.
fn icon(ui: &mut Ui, name: &str, lines: &[[egui::Vec2; 2]]) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 38.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 8.0, CANVAS);
    }
    for line in lines {
        ui.painter().line_segment(line.map(|v| rect.center() + v), (1.4, MUTED));
    }
    focus_ring(ui, &response, 8.0);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_text(name)
}

/// A line of the menu.
pub fn item(ui: &mut Ui, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let ink = if response.hovered() { ACCENT } else { INK };
    if response.hovered() {
        ui.painter().rect_filled(rect, 8.0, TINT);
    }
    ui.painter().text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, name, font(14.0), ink);
    focus_ring(ui, &response, 8.0);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, name));
    response
}

/// A switch with its name on the left.
pub fn switch(ui: &mut Ui, name: &str, on: &mut bool) -> Response {
    let text = ui.painter().layout_no_wrap(name.to_string(), font(12.0), INK);
    let (rect, mut response) = ui.allocate_exact_size(vec2(text.size().x + 46.0, 32.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let track = egui::Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(40.0, 22.0));
    let (fill, edge, knob) = if *on { (ACCENT, ACCENT, Color32::WHITE) } else { (Color32::WHITE, LIGHT, LIGHT) };
    ui.painter().galley(pos2(rect.left(), rect.center().y - text.size().y / 2.0), text, INK);
    ui.painter().rect(track, 11.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    let x = if *on { track.right() - 11.0 } else { track.left() + 11.0 };
    ui.painter().circle_filled(pos2(x, track.center().y), 7.5, knob);
    focus_ring(ui, &response, 9.0);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, name));
    response
}

/// Buttons of the same width beside each other, `width` wide together, one of them chosen. Gives the
/// one that was clicked; what is not offered is faded and cannot be.
pub fn choices(ui: &mut Ui, choices: &[Choice], width: f32, height: f32, size: f32) -> Option<usize> {
    const GAP: f32 = 6.0;
    let each = (width - GAP * (choices.len() - 1) as f32) / choices.len() as f32;
    let wide = |c: &Choice| ui.painter().layout_no_wrap(c.text.clone(), strong(size), INK).size().x > each - 12.0;
    let size = if choices.iter().any(wide) { size - 2.0 } else { size };
    let mut clicked = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for (i, choice) in choices.iter().enumerate() {
            let sense = if choice.offered { Sense::click() } else { Sense::hover() };
            let (rect, response) = ui.allocate_exact_size(vec2(each, height), sense);
            let (fill, edge, ink) = match choice {
                Choice { offered: false, .. } => (Color32::WHITE, BORDER, FADED),
                Choice { chosen: true, .. } => (TINT, ACCENT, ACCENT),
                _ if response.hovered() => (CANVAS, LIGHT, INK),
                _ => (CANVAS, CANVAS, INK),
            };
            let font = if choice.chosen { strong(size) } else { font(size) };
            ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &choice.text, font, ink);
            focus_ring(ui, &response, 8.0);
            response.widget_info(|| WidgetInfo::selected(Role::RadioButton, choice.offered, choice.chosen, &choice.text));
            if response.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// A row that opens something: its place, its name and its symbol.
pub fn entry(ui: &mut Ui, place: &str, name: &str, symbol: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let edge = if response.hovered() { ACCENT } else { CANVAS };
    let p = ui.painter();
    p.rect(rect, 8.0, CANVAS, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(rect.left_center() + vec2(9.0, 0.0), Align2::LEFT_CENTER, place, font(12.0), MUTED);
    p.text(rect.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, name, font(14.0), INK);
    p.text(rect.right_center() - vec2(9.0, 0.0), Align2::RIGHT_CENTER, symbol, strong(14.0), ACCENT);
    focus_ring(ui, &response, 8.0);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{place}: {name} ({symbol})")));
    response
}

/// A button for something of little weight.
pub fn plain(ui: &mut Ui, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let edge = if response.hovered() { LIGHT } else { CANVAS };
    ui.painter().rect(rect, 8.0, CANVAS, Stroke::new(1.0, edge), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, name, font(14.0), INK);
    focus_ring(ui, &response, 8.0);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response
}

/// The only filled button of a tab.
pub fn listen(ui: &mut Ui, lang: Lang) -> Response {
    let name = lang.pick("Nghe", "Listen");
    let (rect, response) = ui.allocate_exact_size(vec2(120.0, 40.0), Sense::click());
    let fill = if response.is_pointer_button_down_on() {
        ACCENT.gamma_multiply(0.75)
    } else if response.hovered() {
        ACCENT.gamma_multiply(0.88)
    } else {
        ACCENT
    };
    let p = ui.painter();
    p.rect_filled(rect, 8.0, fill);
    let at = |x: f32, y: f32| rect.center() + vec2(x - 19.0, y);
    p.add(Shape::convex_polygon(vec![at(-4.0, -6.0), at(6.0, 0.0), at(-4.0, 6.0)], Color32::WHITE, Stroke::NONE));
    p.text(at(12.0, 0.0), Align2::LEFT_CENTER, name, strong(14.0), Color32::WHITE);
    focus_ring(ui, &response, 8.0);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response
}

/// Lesser words.
pub fn small(ui: &mut Ui, text: impl Into<String>) {
    egui::Label::new(egui::RichText::new(text).font(font(12.0)).color(MUTED)).ui(ui);
}

/// `Mẹo nhớ`, under a line from edge to edge, folded until it is clicked.
pub fn aids(ui: &mut Ui, open: &mut bool, lines: &[Aid], lang: Lang) {
    let name = lang.pick("Mẹo nhớ", "Memory aids");
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    if response.clicked() {
        *open = !*open;
        // They are below the edge of the window otherwise.
        if *open {
            ui.scroll_to_rect(rect, Some(egui::Align::TOP));
        }
    }
    let p = ui.painter();
    p.hline(rect.x_range().expand(16.0), rect.top(), (1.0, BORDER));
    let at = |x: f32, y: f32| pos2(rect.left() + 6.0 + x, rect.center().y + 2.0 + y);
    let arrow = if *open { [at(-4.0, -2.5), at(0.0, 2.5), at(4.0, -2.5)] } else { [at(-2.5, -4.0), at(2.5, 0.0), at(-2.5, 4.0)] };
    p.line(arrow.to_vec(), Stroke::new(1.6, MUTED));
    p.text(at(12.0, 0.0), Align2::LEFT_CENTER, name, strong(14.0), INK);
    focus_ring(ui, &response, 4.0);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, *open, name));
    if *open {
        table(ui, "aids", lines);
    }
}

/// What each line is about, and beside it what it says.
pub fn table(ui: &mut Ui, id: &str, lines: &[Aid]) {
    const GAP: f32 = 12.0;
    let width = |about: &str| ui.painter().layout_no_wrap(about.into(), strong(12.5), INK).size().x.ceil();
    let first = lines.iter().map(|l| width(l.0)).fold(88.0, f32::max);
    let second = ui.available_width() - first - GAP;
    egui::Grid::new(id).num_columns(2).spacing(vec2(GAP, 6.0)).show(ui, |ui| {
        for (about, text) in lines {
            let words = |text: &str, font| egui::Label::new(egui::RichText::new(text).font(font).color(INK));
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(first);
                words(about, strong(12.5)).ui(ui);
            });
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(second);
                words(text, font(12.5)).wrap().ui(ui);
            });
            ui.end_row();
        }
    });
}
