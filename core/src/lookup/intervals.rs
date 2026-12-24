//! `Quãng`: the note an interval above another.

use serde::{Deserialize, Serialize};

use super::{Aid, Choice, Piano, Picture, Tone, names, sign_for, signs, staff_of, text};
use crate::intervals::{INTERVALS, Note};
use crate::keys::{Sound, note_name, pitch};
use crate::notation::{bottom_line, ledger_lines, step_offset};
use crate::view::{STAFF_Y, empty_staff_at, whole_note};

/// The choices of the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Intervals {
    /// Of the lower note, counted from Đô = 0.
    name: usize,
    sign: i8,
    /// In `INTERVALS`.
    interval: usize,
    bass: bool,
}

impl Default for Intervals {
    /// Đô and 3 trưởng.
    fn default() -> Intervals {
        Intervals { name: 0, sign: 0, interval: 4, bass: false }
    }
}

impl Intervals {
    pub const AIDS: &[Aid] = &[
        ("Bước 1: số", "đếm tên nốt, tính cả hai đầu. Đô Rê Mi: quãng 3."),
        ("Bước 2: loại", "đếm nửa cung, tính cả phím đen. Đô lên Mi có 4: 3 trưởng."),
        ("Nửa cung", "2 thứ 1, 2 trưởng 2, 3 thứ 3, 3 trưởng 4, 4 đúng 5, 4 tăng 6, 5 giảm 6, 5 đúng 7, 6 thứ 8, 6 trưởng 9, 7 thứ 10, 7 trưởng 11, 8 đúng 12."),
        ("Trên khuông", "quãng 3, 5, 7: hai nốt cùng trên dòng hoặc cùng trong khe."),
        ("Dấu hoá", "không đổi số. ♯ ở nốt trên hoặc ♭ ở nốt dưới: rộng thêm nửa cung. ♭ ở nốt trên hoặc ♯ ở nốt dưới: hẹp đi nửa cung."),
        ("Không dấu", "các quãng giữa những nốt không có dấu hoá:"),
        ("Quãng 2", "trưởng, trừ Mi–Fa, Si–Đô là thứ."),
        ("Quãng 3", "thứ, trừ Đô–Mi, Fa–La, Sol–Si là trưởng."),
        ("Quãng 4", "đúng, trừ Fa–Si là tăng."),
        ("Quãng 5", "đúng, trừ Si–Fa là giảm."),
        ("Quãng 6", "trưởng, trừ Mi–Đô, La–Fa, Si–Sol là thứ."),
        ("Quãng 7", "thứ, trừ Đô–Si, Fa–Mi là trưởng."),
    ];

    /// The same, or the first choices when one of them is not possible, as in a damaged file.
    pub fn checked(self) -> Intervals {
        let known = self.name < 7 && self.sign.abs() <= 1 && self.interval < INTERVALS.len();
        if known && self.possible() { self } else { Intervals::default() }
    }

    /// The lower note and the one above it, on the staff that is shown.
    fn notes(self) -> [Note; 2] {
        let lowest = bottom_line(staff_of(self.bass)) - 2;
        let low = lowest + (self.name as i32 - lowest).rem_euclid(7);
        let (number, semitones, _) = INTERVALS[self.interval];
        let high = low + number - 1;
        let sign = pitch((low, self.sign)).midi() + semitones - pitch((high, 0)).midi();
        [(low, self.sign), (high, sign as i8)]
    }

    /// Whether the upper note does without a double sign.
    fn possible(self) -> bool {
        self.notes()[1].1.abs() <= 1
    }

    pub fn names(self) -> Vec<Choice> {
        names(self.name)
    }

    pub fn choose_name(&mut self, name: usize) {
        self.name = name;
        self.sign = sign_for(self.sign, |sign| Intervals { sign, ..*self }.possible());
    }

    pub fn signs(self) -> Vec<Choice> {
        signs(self.sign, |sign| Intervals { sign, ..self }.possible())
    }

    pub fn choose_sign(&mut self, i: usize) {
        self.sign = super::SIGNS[i].0;
    }

    pub fn intervals(self) -> Vec<Choice> {
        let choice = |(interval, i): (usize, &(i32, i32, &str))| Choice {
            text: i.2.into(),
            chosen: interval == self.interval,
            offered: Intervals { interval, ..self }.possible(),
        };
        INTERVALS.iter().enumerate().map(choice).collect()
    }

    pub fn choose_interval(&mut self, i: usize) {
        self.interval = i;
    }

    pub fn bass(self) -> bool {
        self.bass
    }

    pub fn choose_staff(&mut self, bass: bool) {
        self.bass = bass;
    }

    /// "Mi♭ lên Sol", "Quãng 3 trưởng" and "4 nửa cung".
    pub fn words(self) -> [String; 3] {
        let [low, high] = self.notes().map(note_name);
        let (_, semitones, name) = INTERVALS[self.interval];
        [format!("{low} lên {high}"), format!("Quãng {name}"), format!("{semitones} nửa cung")]
    }

    /// Both notes with their names, the lower one first.
    pub fn staff(self) -> Picture {
        let hand = staff_of(self.bass);
        let mut out = Picture::new(196.0, 112.0);
        out.add(Tone::Ink, empty_staff_at(hand, out.width, STAFF_Y));
        for (x, note) in [88.0, 152.0].into_iter().zip(self.notes()) {
            let offset = step_offset(hand, note.0);
            let sign = (note.1 != 0).then_some(note.1);
            out.add(Tone::Ink, whole_note(x, offset, &ledger_lines(offset), sign));
            out.add(Tone::Ink, [text(x, 106.0, 13.0, note_name(note))]);
        }
        out
    }

    /// The lower note, then the other.
    pub fn sound(self) -> Sound {
        Sound::pair(self.notes())
    }

    pub fn piano(self) -> Picture {
        let notes = self.notes();
        // 1 đúng is one key.
        let notes = if pitch(notes[0]) == pitch(notes[1]) { &notes[..1] } else { &notes[..] };
        named_piano(notes, |_| Tone::Ink)
    }
}

/// The keys of `notes`, from low to high, with their names underneath in the tone of each.
pub(super) fn named_piano(notes: &[Note], tone: impl Fn(Note) -> Tone) -> Picture {
    const SIZE: f64 = 13.0;
    let piano = Piano::from(notes[0]);
    let midi = |note| pitch(note).midi();
    let mut out = piano.draw(&notes.iter().map(|&n| (midi(n), Tone::Chosen, true)).collect::<Vec<_>>());
    let half = |note: Note| note_name(note).chars().count() as f64 * SIZE * 0.28;
    let mut end = 0.0;
    for (i, &note) in notes.iter().enumerate() {
        // Names of neighbours make room for each other.
        let push = |other: Option<&Note>| {
            other.map_or(0.0, |&o| {
                let apart = (piano.middle(midi(o)) - piano.middle(midi(note))).abs();
                ((half(note) + half(o) + 3.0 - apart) / 2.0).max(0.0)
            })
        };
        let x = piano.middle(midi(note)) + push(i.checked_sub(1).map(|i| &notes[i])) - push(notes.get(i + 1));
        let x = x.max(end + half(note)).min(out.width - half(note));
        end = x + half(note);
        out.add(tone(note), [text(x, piano.height + 14.0, SIZE, note_name(note))]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, choose, marked_keys, words};
    use super::*;

    /// Every state that can be reached.
    fn all() -> Vec<Intervals> {
        let mut out = Vec::new();
        for (name, sign, interval, bass) in
            (0..7).flat_map(|n| [-1, 0, 1].into_iter().flat_map(move |s| (0..14).flat_map(move |i| [false, true].map(|b| (n, s, i, b)))))
        {
            let x = Intervals { name, sign, interval, bass };
            if x.possible() {
                out.push(x);
            }
        }
        out
    }

    fn look_up(name: &str, sign: &str, interval: &str) -> Intervals {
        let mut x = Intervals::default();
        x.choose_name(choose(&x.names(), name));
        x.choose_sign(choose(&x.signs(), sign));
        x.choose_interval(choose(&x.intervals(), interval));
        x
    }

    #[test]
    fn known_intervals() {
        for (name, sign, interval, title, semitones) in [
            ("Mi", "♭", "3 trưởng", "Mi♭ lên Sol", 4),
            ("Đô", "♮", "8 đúng", "Đô lên Đô", 12),
            ("Đô", "♮", "1 đúng", "Đô lên Đô", 0),
            ("Fa", "♮", "4 tăng", "Fa lên Si", 6),
            ("Si", "♮", "5 giảm", "Si lên Fa", 6),
            ("Si", "♮", "5 đúng", "Si lên Fa♯", 7),
            ("La", "♭", "3 thứ", "La♭ lên Đô♭", 3),
            ("Sol", "♯", "7 thứ", "Sol♯ lên Fa♯", 10),
            ("Si", "♮", "3 trưởng", "Si lên Rê♯", 4),
        ] {
            let x = look_up(name, sign, interval);
            assert_eq!(x.words(), [title.into(), format!("Quãng {interval}"), format!("{semitones} nửa cung")]);
        }
    }

    #[test]
    fn what_needs_a_double_sign_is_faded() {
        let faded = |choices: Vec<Choice>| -> Vec<String> { choices.into_iter().filter(|c| !c.offered).map(|c| c.text).collect() };
        // Si kép giáng.
        assert_eq!(faded(look_up("Mi", "♭", "3 trưởng").intervals()), ["5 giảm"]);
        assert_eq!(faded(look_up("Mi", "♮", "5 giảm").signs()), ["♭"]);
        assert_eq!(faded(Intervals::default().intervals()), [""; 0]);
        // Every one of the others was worked out without a double sign, and names are never faded.
        for x in all() {
            assert!(x.notes().iter().all(|n| n.1.abs() <= 1));
            for name in 0..7 {
                let mut y = x;
                y.choose_name(name);
                assert!(y.possible() && y.name == name, "{x:?} {name}");
            }
        }
        assert_eq!(all().iter().filter(|x| !x.bass).count(), all().len() / 2);
    }

    #[test]
    fn staff_and_piano_show_the_same_notes() {
        for x in all() {
            let [low, high] = x.notes();
            let (_, semitones, _) = INTERVALS[x.interval];
            let keys = marked_keys(&x.piano(), low);
            let told: Vec<_> = if semitones == 0 { vec![0] } else { vec![0, semitones] };
            assert_eq!(keys, told, "{x:?}");
            let names = [note_name(low), note_name(high)];
            assert_eq!(words(&x.staff()).iter().map(|w| w.0).collect::<Vec<_>>(), names);
            assert_eq!(words(&x.piano()).len(), told.len());
            let heard: Vec<_> = x.sound().notes.iter().map(|&(at, p)| (at, p.midi() - pitch(low).midi())).collect();
            assert_eq!(heard, [(0, 0), (1, semitones)]);
            check(&x.staff(), &format!("{x:?}"));
            check(&x.piano(), &format!("{x:?}"));
        }
    }

    #[test]
    fn a_damaged_choice_becomes_the_first_one() {
        for x in [(7, 0, 4), (0, 2, 4), (0, 0, 14), (2, -1, 7)] {
            let x = Intervals { name: x.0, sign: x.1, interval: x.2, bass: true };
            assert_eq!(x.checked(), Intervals::default());
        }
        let x = look_up("Mi", "♭", "3 trưởng");
        assert_eq!(x.checked(), x);
    }

    #[test]
    fn the_memory_aids_are_true() {
        let aid = |about: &str| Intervals::AIDS.iter().find(|a| a.0 == about).unwrap().1;
        let counted: Vec<_> = INTERVALS[1..].iter().map(|i| format!("{} {}", i.2, i.1)).collect();
        assert_eq!(aid("Nửa cung"), format!("{}.", counted.join(", ")));
        for number in 2..=7 {
            let text = aid(&format!("Quãng {number}")).trim_end_matches('.');
            let (rule, rest) = text.split_once(", trừ ").unwrap();
            let (pairs, other) = rest.split_once(" là ").unwrap();
            let pairs: Vec<_> = pairs.split(", ").collect();
            let mut met = 0;
            for name in 0..7 {
                let quality = |x: &Intervals| x.notes()[1].1 == 0 && INTERVALS[x.interval].0 == number;
                let x = (0..14).map(|interval| Intervals { name, interval, ..Default::default() }).find(quality).unwrap();
                let [low, high] = x.notes().map(note_name);
                let except = pairs.contains(&format!("{low}–{high}").as_str());
                met += except as usize;
                assert_eq!(INTERVALS[x.interval].2, format!("{number} {}", if except { other } else { rule }), "{low} {high}");
            }
            assert_eq!(met, pairs.len());
        }
    }
}
