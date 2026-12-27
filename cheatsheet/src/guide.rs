//! `Trợ giúp` and `Giới thiệu`, which take the place of a tab until they are closed.

use eframe::egui::{RichText, Ui};
use tapnotes_core::lookup::{Aid, Lang};

use crate::look::{INK, MUTED, font, strong};
use crate::widgets;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guide {
    Help,
    About,
}

/// What a part of the help is about, and its lines.
type Part = (&'static str, &'static [Aid]);

const HELP: [Part; 3] = [
    (
        "Phím tắt",
        &[
            ("Ctrl+Alt+N", "hiện hoặc ẩn bảng tra, bấm được từ mọi chương trình."),
            ("1 đến 6", "mở từng tab, từ trái sang phải."),
            ("Esc", "đóng trang này, hoặc ẩn bảng tra."),
        ],
    ),
    (
        "Cửa sổ",
        &[
            ("Dời", "kéo chỗ trống bất kỳ."),
            ("Đổi cỡ", "kéo mép hoặc góc cửa sổ."),
            ("Ghim", "bật thì bảng tra luôn nằm trên cửa sổ khác."),
            ("Dấu ✕", "chỉ ẩn đi. Muốn tắt hẳn: bấm chuột phải vào biểu tượng ở khay hệ thống, chọn Thoát."),
        ],
    ),
    (
        "Tra cứu",
        &[
            ("Nốt", "rê chuột lên nốt để xem nhanh, bấm để giữ lại."),
            ("C4", "chữ là tên nốt, số là quãng tám. C4 là Đô giữa."),
            ("Nút mờ", "không ghép được với các lựa chọn khác, vì sẽ cần dấu hoá kép, quá bốn dấu ở hoá biểu, hoặc không có trên cần đàn."),
            ("Giọng", "bấm một hợp âm để mở nó ở tab Hợp âm."),
            ("Nghe", "phát những nốt đang hiện. Chọn thứ khác thì tiếng dừng."),
        ],
    ),
];

const HELP_EN: [Part; 3] = [
    (
        "Shortcuts",
        &[
            ("Ctrl+Alt+N", "shows or hides the Cheatsheet, from any program."),
            ("1 to 6", "open the tabs, from left to right."),
            ("Esc", "closes this page, or hides the Cheatsheet."),
        ],
    ),
    (
        "Window",
        &[
            ("Move", "drag any empty place."),
            ("Resize", "drag an edge or a corner."),
            ("Pin", "when on, the Cheatsheet stays above other windows."),
            ("The ✕", "only hides it. To quit, right-click the icon in the system tray and choose Quit."),
        ],
    ),
    (
        "Looking things up",
        &[
            ("Notes", "point at a note for a quick look, click to keep it."),
            ("C4", "the letter is the note, the number its octave. C4 is middle C."),
            ("Faded buttons", "do not go with the other choices: they would need a double sharp or flat or more than four signs in the key, or are not on the neck."),
            ("Keys", "click a chord to open it in Chords."),
            ("Listen", "plays the notes that are shown. Another choice stops the sound."),
        ],
    ),
];

fn heading(ui: &mut Ui, text: &str, size: f32) {
    ui.label(RichText::new(text).font(strong(size)).color(INK));
}

impl Guide {
    pub fn name(self, lang: Lang) -> &'static str {
        match self {
            Guide::Help => lang.pick("Trợ giúp", "Help"),
            Guide::About => lang.pick("Giới thiệu", "About"),
        }
    }

    /// Gives whether it was closed.
    pub fn show(self, ui: &mut Ui, lang: Lang) -> bool {
        heading(ui, self.name(lang), 20.0);
        match self {
            Guide::Help => {
                for (about, lines) in lang.pick(HELP, HELP_EN) {
                    ui.add_space(4.0);
                    heading(ui, about, 14.0);
                    widgets::table(ui, about, lines);
                }
            }
            Guide::About => {
                heading(ui, crate::app::title(lang), 14.0);
                let version = env!("CARGO_PKG_VERSION");
                ui.label(RichText::new(format!("{} {version}", lang.pick("Phiên bản", "Version"))).font(font(14.0)).color(MUTED));
                let what = lang.pick(
                    "Bảng tra nhạc lý nằm trên các cửa sổ khác: nốt, quãng, gam, giọng và hợp âm. Là một phần của TapNotes, bộ bài tập đọc nhạc và gõ nhịp.",
                    "A music theory cheatsheet above your other windows: notes, intervals, scales, keys and chords. Part of TapNotes, exercises for reading music and tapping rhythms.",
                );
                ui.label(RichText::new(what).font(font(14.0)).color(INK));
            }
        }
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_width(120.0);
            widgets::plain(ui, lang.pick("Đóng", "Close")).clicked()
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_help_says_the_same_in_both_languages() {
        for ((vi, lines), (en, lines_en)) in HELP.into_iter().zip(HELP_EN) {
            assert_eq!(lines.len(), lines_en.len(), "{vi}");
            for text in lines_en.iter().flat_map(|l| [l.0, l.1]).chain([en]) {
                assert!(text.chars().all(|c| c.is_ascii() || c == '✕'), "{text}");
            }
        }
    }
}
