//! Music outlines in tenths of a staff space. The origin is the pitch or stem tip.
use eframe::egui::{Color32, ColorImage, Id, Painter, Pos2, Rect, TextureHandle, pos2, vec2};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

use super::G;

#[derive(Clone, Copy, Debug, Hash)]
pub(super) enum Glyph {
    Treble,
    Bass,
    Whole,
    Half,
    Black,
    Flag,
    DoubleFlag,
}

impl Glyph {
    fn outline(self) -> tiny_skia::Path {
        let mut b = PathBuilder::new();
        match self {
            Self::Treble => {
                // Spiral around G, crossing the ascending loop at the middle line.
                b.move_to(-3.0, 5.0);
                b.cubic_to(-13.0, -1.0, -4.0, -14.0, 6.0, -8.0);
                b.cubic_to(17.0, -1.0, 10.0, 12.0, -1.0, 11.0);
                b.cubic_to(-12.0, 10.0, -18.0, -2.0, -10.0, -14.0);
                b.cubic_to(-5.0, -22.0, 11.0, -32.0, 6.0, -44.0);
                b.cubic_to(-1.0, -39.0, -2.0, -30.0, 0.0, -20.0);
                b.line_to(7.0, 15.0);
                b.cubic_to(10.0, 31.0, -10.0, 28.0, -8.0, 18.0);
                b.cubic_to(-7.0, 12.0, 1.0, 14.0, 0.0, 19.0);
                b.cubic_to(-0.5, 22.0, -3.0, 23.0, -5.0, 22.0);
                b.cubic_to(-1.0, 27.0, 7.5, 25.0, 5.5, 15.0);
                b.line_to(-1.5, -20.0);
                b.cubic_to(-4.0, -32.0, -5.0, -44.0, 5.0, -51.0);
                b.cubic_to(16.0, -37.0, 6.0, -23.0, -3.0, -15.0);
                b.cubic_to(-17.0, -3.0, -10.0, 9.0, -1.0, 9.5);
                b.cubic_to(10.0, 10.0, 12.0, -4.0, 2.0, -4.5);
                b.cubic_to(-3.0, -5.0, -7.0, 0.0, -2.5, 4.2);
                b.close();
            }
            Self::Bass => {
                b.move_to(-12.0, 23.0);
                b.cubic_to(6.0, 14.0, 6.0, -9.0, -3.0, -9.0);
                b.cubic_to(-7.0, -9.0, -10.0, -6.0, -10.5, -3.0);
                b.cubic_to(-5.0, -7.0, 0.0, 1.0, -6.0, 4.0);
                b.cubic_to(-15.0, 7.0, -15.0, -10.5, -3.0, -10.5);
                b.cubic_to(14.0, -10.5, 13.0, 14.0, -11.5, 24.0);
                b.close();
                for y in [-5.0, 5.0] {
                    b.push_circle(13.0, y, 1.9);
                }
            }
            Self::Whole => {
                b.push_oval(tiny_skia::Rect::from_xywh(-8.5, -5.2, 17.0, 10.4).unwrap());
                b.move_to(-4.0, -1.0);
                b.cubic_to(-5.0, -6.2, 3.0, -4.1, 4.0, 1.0);
                b.cubic_to(5.0, 6.2, -3.0, 4.1, -4.0, -1.0);
                b.close();
            }
            Self::Half | Self::Black => {
                b.move_to(-6.3, 1.8);
                b.cubic_to(-6.3, -4.5, 6.3, -8.5, 6.3, -1.8);
                b.cubic_to(6.3, 4.5, -6.3, 8.5, -6.3, 1.8);
                b.close();
                if matches!(self, Self::Half) {
                    b.move_to(-5.0, 3.1);
                    b.cubic_to(-3.7, 5.6, 6.3, -0.6, 5.0, -3.1);
                    b.cubic_to(3.7, -5.6, -6.3, 0.6, -5.0, 3.1);
                    b.close();
                }
            }
            Self::DoubleFlag => {
                b.move_to(-0.7, 0.0);
                b.line_to(0.7, 0.0);
                b.cubic_to(1.5, 6.0, 12.0, 7.0, 9.0, 17.0);
                b.cubic_to(11.0, 21.0, 9.0, 25.0, 7.0, 28.0);
                b.line_to(6.0, 27.6);
                b.cubic_to(11.0, 18.0, 3.5, 17.0, -0.7, 14.0);
                b.line_to(-0.7, 8.0);
                b.cubic_to(1.0, 11.0, 5.0, 12.0, 8.0, 15.5);
                b.cubic_to(8.0, 10.0, 3.0, 9.0, -0.7, 6.0);
                b.close();
            }
            Self::Flag => {
                b.move_to(-0.7, 0.0);
                b.line_to(0.7, 0.0);
                b.cubic_to(1.5, 8.0, 14.0, 10.0, 7.0, 23.0);
                b.line_to(6.0, 22.6);
                b.cubic_to(10.0, 12.0, 3.5, 11.0, -0.7, 7.0);
                b.close();
            }
        }
        b.finish().unwrap()
    }

    pub(super) fn draw(self, p: &Painter, anchor: Pos2, color: Color32, flip: bool) {
        // Cache one high-resolution white mask per symbol, tinted at paint time.
        let id = Id::unique(("music", self));
        let ctx = p.ctx();
        let texture = ctx
            .data(|data| data.get_temp::<TextureHandle>(id))
            .unwrap_or_else(|| {
                let (w, h) = match self {
                    Self::Treble => (32, 106),
                    Self::Bass => (34, 52),
                    Self::Flag | Self::DoubleFlag => (24, 60),
                    _ => (20, 14),
                };
                let mut mask = Pixmap::new(w * 4, h * 4).unwrap();
                let mut paint = Paint::default();
                paint.set_color_rgba8(255, 255, 255, 255);
                let transform =
                    Transform::from_scale(4.0, 4.0).post_translate(2.0 * w as f32, 2.0 * h as f32);
                let rule = if matches!(self, Self::Whole | Self::Half) {
                    FillRule::EvenOdd
                } else {
                    FillRule::Winding
                };
                mask.fill_path(&self.outline(), &paint, rule, transform, None);
                let image = ColorImage::from_rgba_premultiplied(
                    [mask.width() as usize, mask.height() as usize],
                    mask.data(),
                );
                let texture = ctx.load_texture(format!("{self:?}"), image, Default::default());
                ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
                texture
            });
        let rect = Rect::from_center_size(anchor, texture.resolution_vec2() * (G / 40.0));
        let uv = if flip {
            Rect {
                min: pos2(0.0, 1.0),
                max: pos2(1.0, 0.0),
            }
        } else {
            Rect::from_min_size(Pos2::ZERO, vec2(1.0, 1.0))
        };
        p.image(texture.id(), rect, uv, color);
    }
}
