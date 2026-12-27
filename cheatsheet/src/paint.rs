//! Paints the pictures of `tapnotes_core::lookup`.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Painter, Pos2, Rect, Stroke, StrokeKind, TextureHandle, Ui, Vec2, pos2, vec2};
use kurbo::{BezPath, PathEl, Shape as _};
use tapnotes_core::lookup::{Picture, Tone};
use tapnotes_core::view::Shape;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

use crate::look::{self, ACCENT, INK, KEY_TINT, LANDMARK, LANDMARK_TINT, LIGHT, MUTED, TINT};

fn color(tone: Tone) -> Color32 {
    match tone {
        Tone::Ink => INK,
        Tone::Muted => MUTED,
        Tone::Landmark => LANDMARK,
        Tone::Chosen => ACCENT,
        Tone::LandmarkBack => LANDMARK_TINT,
        Tone::ChosenBack => TINT,
    }
}

fn key_color(tone: Tone, black: bool, on: bool) -> Color32 {
    match (on, black, tone) {
        (false, true, _) => INK,
        (false, false, _) => Color32::WHITE,
        (_, _, Tone::Landmark) => LANDMARK_TINT,
        (_, true, _) => KEY_TINT,
        (_, false, _) => TINT,
    }
}

/// egui fills convex shapes only, so clefs, heads and signs are white pictures of their outlines,
/// tinted when painted: one for each outline at each size.
#[derive(Default)]
pub struct Masks(HashMap<(String, u32), (TextureHandle, Rect)>);

impl Masks {
    /// More than all outlines at one size: sizes the window had before are let go.
    const MOST: usize = 40;

    /// `scale` is in pixels for each unit. Also gives where the picture is around the origin, in units.
    fn get(&mut self, ctx: &egui::Context, d: &str, scale: f32) -> (TextureHandle, Rect) {
        let key = (d.to_string(), scale.to_bits());
        if self.0.len() >= Self::MOST && !self.0.contains_key(&key) {
            self.0.clear();
        }
        self.0.entry(key).or_insert_with(|| raster(ctx, d, scale)).clone()
    }
}

fn raster(ctx: &egui::Context, d: &str, scale: f32) -> (TextureHandle, Rect) {
    let outline = BezPath::from_svg(d).expect("core draws valid paths");
    let bounds = outline.bounding_box().scale_from_origin(scale as f64).expand().inflate(1.0, 1.0);
    let mut path = PathBuilder::new();
    let at = |p: kurbo::Point| (p.x as f32, p.y as f32);
    for part in outline.elements() {
        match *part {
            PathEl::MoveTo(p) => path.move_to(at(p).0, at(p).1),
            PathEl::LineTo(p) => path.line_to(at(p).0, at(p).1),
            PathEl::QuadTo(a, p) => path.quad_to(at(a).0, at(a).1, at(p).0, at(p).1),
            PathEl::CurveTo(a, b, p) => path.cubic_to(at(a).0, at(a).1, at(b).0, at(b).1, at(p).0, at(p).1),
            PathEl::ClosePath => path.close(),
        }
    }
    let mut mask = Pixmap::new(bounds.width() as u32, bounds.height() as u32).expect("an outline has a size");
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    let place = Transform::from_scale(scale, scale).post_translate(-bounds.x0 as f32, -bounds.y0 as f32);
    mask.fill_path(&path.finish().expect("an outline has points"), &paint, FillRule::Winding, place, None);
    let image = ColorImage::from_rgba_premultiplied([mask.width() as usize, mask.height() as usize], mask.data());
    let texture = ctx.load_texture("music", image, Default::default());
    let rect = Rect::from_min_size(
        pos2(bounds.x0 as f32, bounds.y0 as f32) / scale,
        vec2(bounds.width() as f32, bounds.height() as f32) / scale,
    );
    (texture, rect)
}

/// The room `picture` takes when it is so wide.
pub fn size(picture: &Picture, width: f32) -> Vec2 {
    vec2(width, width * (picture.height / picture.width) as f32)
}

/// Fills `rect`, which must have the proportions of the picture.
pub fn picture(p: &Painter, masks: &mut Masks, picture: &Picture, rect: Rect) {
    let k = rect.width() / picture.width as f32;
    let at = |x: f64, y: f64| rect.min + vec2(x as f32, y as f32) * k;
    let area = |x: f64, y: f64, w: f64, h: f64| Rect::from_min_size(at(x, y), vec2(w as f32, h as f32) * k);
    // Never thinner than a pixel.
    let thick = |width: f64| (width as f32 * k).max(1.0 / p.pixels_per_point());
    for part in &picture.parts {
        let ink = color(part.tone);
        for shape in &part.shapes {
            match *shape {
                Shape::Fill { ref d, x, y } => {
                    let (texture, around) = masks.get(p.ctx(), d, k * p.pixels_per_point());
                    let origin = at(x, y).to_vec2();
                    let place = Rect::from_min_max(around.min * k + origin, around.max * k + origin);
                    p.image(texture.id(), place, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), ink);
                }
                Shape::Line { x1, y1, x2, y2, width } => {
                    p.line_segment([at(x1, y1), at(x2, y2)], (thick(width), ink));
                }
                Shape::StaffLine { x1, x2, y, width } => {
                    p.line_segment([at(x1, y), at(x2, y)], (thick(width), LIGHT));
                }
                Shape::Rect { x, y, w, h } => {
                    p.rect_filled(area(x, y, w, h), 5.0, ink);
                }
                Shape::Dot { cx, cy, r } | Shape::Mark { cx, cy, r } => {
                    p.circle_filled(at(cx, cy), r as f32 * k, ink);
                }
                Shape::PianoKey { x, y, w, h, black, on, .. } => {
                    let edge = Stroke::new(thick(0.9), INK);
                    p.rect(area(x, y, w, h), 2.0, key_color(part.tone, black, on), edge, StrokeKind::Middle);
                }
                Shape::Text { x, y, size, ref text } => {
                    let size = size as f32 * k;
                    let font = if part.tone == Tone::Muted { look::font(size) } else { look::strong(size) };
                    words(p, at(x, y), text, font, ink);
                }
                // Nothing to see but where the picture is on: a disc, or a ring for an open string.
                Shape::Fret { on: false, .. } => {}
                Shape::Fret { x, y, w, h, at: place, .. } => {
                    let fill = if place.fret > 0 && part.tone == Tone::Chosen { TINT } else { Color32::WHITE };
                    let r = w.min(h) as f32 * 0.46 * k;
                    p.circle(area(x, y, w, h).center(), r, fill, (thick(1.2), ink));
                }
                Shape::Stroke { .. } => unreachable!("the Cheatsheet has no strokes"),
            }
        }
    }
}

/// One line centred on `at`, which is on its baseline.
fn words(p: &Painter, at: Pos2, text: &str, font: egui::FontId, color: Color32) {
    let galley = p.layout_no_wrap(text.to_string(), font, color);
    let Some(row) = galley.rows.first() else { return };
    let baseline = row.pos.y + row.glyphs.first().map_or(0.0, |g| g.pos.y);
    p.galley(at - vec2(galley.size().x / 2.0, baseline), galley, color);
}

pub fn spot_id(name: &str, note: i32) -> egui::Id {
    egui::Id::unique(("spot", name, note))
}

/// The note of `picture` that is pointed at, and the one that is clicked. `say` is what a screen
/// reader says of a note; without it the notes are left to the mouse.
pub fn spots(
    ui: &Ui,
    picture: &Picture,
    rect: Rect,
    name: &str,
    say: Option<&dyn Fn(i32) -> String>,
) -> (Option<i32>, Option<i32>) {
    let k = rect.width() / picture.width as f32;
    let (mut pointed, mut clicked) = (None, None);
    for spot in &picture.spots {
        let min = rect.min + vec2(spot.x as f32, spot.y as f32) * k;
        let area = Rect::from_min_size(min, vec2(spot.w as f32, spot.h as f32) * k);
        let sense = if say.is_some() { egui::Sense::click() } else { egui::Sense::CLICK };
        let response = ui.interact(area, spot_id(name, spot.note), sense);
        if let Some(say) = say {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, say(spot.note)));
        }
        if response.has_focus() {
            ui.painter().rect_stroke(area, 6.0, (2.0, ACCENT), StrokeKind::Inside);
            pointed = pointed.or(Some(spot.note));
        }
        if response.hovered() {
            pointed = Some(spot.note);
        }
        if response.clicked() {
            clicked = Some(spot.note);
        }
    }
    (pointed, clicked)
}
