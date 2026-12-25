//! The Songs for Sight-reading, easy ones first. The melody of each is taken from the source noted
//! beside it, moved to where it needs no signs; the left hand is our own.

use crate::lesson::Lesson;
use crate::text;

fn song(name: &str, beats: u8, tempo: u16, right: &str, left: &str) -> Lesson {
    text::parse(&format!("R: {right}\nL: {left}"), name, beats, tempo).expect("a Song is valid")
}

/// After adding a Song, run `scripts/test-kotlin.ps1 -Only SightScreenTest`: the list on that screen grows with it.
pub fn all() -> Vec<Lesson> {
    vec![
        // "Frère Jacques": the tune is in a French manuscript of about 1780 and was printed in
        // "La Clé du caveau", Paris 1811. https://en.wikipedia.org/wiki/Fr%C3%A8re_Jacques
        song(
            "Kìa con bướm vàng",
            4,
            100,
            "1/C5 2/D5 3/E5 4/C5 | 1/C5 2/D5 3/E5 4/C5 | 1/E5 2/F5 3/G5 | 1/E5 2/F5 3/G5 | \
             1/G5 &/A5 2/G5 &/F5 3/E5 4/C5 | 1/G5 &/A5 2/G5 &/F5 3/E5 4/C5 | 1/C5 2/G4 3/C5 | 1/C5 2/G4 3/C5",
            "1/C3 3/G3 | 1/C3 3/G3 | 1/C3 3/E3 | 1/C3 3/E3 | \
             1/C3 3/G3 | 1/C3 3/G3 | 1/C3 2/G2 3/C3 | 1/C3 2/G2 3/C3",
        ),
        // "Ah! vous dirai-je, maman": anonymous, first printed in 1761.
        // https://en.wikipedia.org/wiki/Ah!_vous_dirai-je,_maman
        song(
            "Twinkle Twinkle Little Star",
            4,
            90,
            "1/C4 2/C4 3/G4 4/G4 | 1/A4 2/A4 3/G4 | 1/F4 2/F4 3/E4 4/E4 | 1/D4 2/D4 3/C4 | \
             1/G4 2/G4 3/F4 4/F4 | 1/E4 2/E4 3/D4 | 1/G4 2/G4 3/F4 4/F4 | 1/E4 2/E4 3/D4 | \
             1/C4 2/C4 3/G4 4/G4 | 1/A4 2/A4 3/G4 | 1/F4 2/F4 3/E4 4/E4 | 1/D4 2/D4 3/C4",
            "1/C3 3/E3 | 1/F3 3/C3 | 1/F3 3/C3 | 1/G2 3/C3 | \
             1/E3 3/D3 | 1/C3 3/G2 | 1/E3 3/D3 | 1/C3 3/G2 | \
             1/C3 3/E3 | 1/F3 3/C3 | 1/F3 3/C3 | 1/G2 3/C3",
        ),
        // "Ode to Joy" of the Ninth Symphony, 1824, by Ludwig van Beethoven, who died in 1827.
        // https://en.wikipedia.org/wiki/Ode_to_Joy
        song(
            "Khúc hoan ca",
            4,
            100,
            "1/E5 2/E5 3/F5 4/G5 | 1/G5 2/F5 3/E5 4/D5 | 1/C5 2/C5 3/D5 4/E5 | 1/E5 2&/D5 3/D5 | \
             1/E5 2/E5 3/F5 4/G5 | 1/G5 2/F5 3/E5 4/D5 | 1/C5 2/C5 3/D5 4/E5 | 1/D5 2&/C5 3/C5 | \
             1/D5 2/D5 3/E5 4/C5 | 1/D5 2/E5 &/F5 3/E5 4/C5 | 1/D5 2/E5 &/F5 3/E5 4/D5 | 1/C5 2/D5 3/G4 4/E5 | \
             1/t 2/E5 3/F5 4/G5 | 1/G5 2/F5 3/E5 4/D5 | 1/C5 2/C5 3/D5 4/E5 | 1/D5 2&/C5 3/C5",
            "1/C3 | 1/G2 | 1/C3 | 1/C3 3/G2 | \
             1/C3 | 1/G2 | 1/C3 | 1/G2 3/C3 | \
             1/G2 3/C3 | 1/G2 3/C3 | 1/G2 3/C3 | 1/A2 3/G2 | \
             1/C3 | 1/G2 | 1/C3 | 1/G2 3/C3",
        ),
        // The refrain of "Jingle Bells", 1857, by James Lord Pierpont, who died in 1893, as it is sung today. Nobody
        // knows who made its tune simpler than the first print; the score says it is in the public domain. Notes are
        // twice as long as there. https://commons.wikimedia.org/wiki/File:Jingle_Bells_refrain_vector.svg
        song(
            "Jingle Bells",
            4,
            120,
            "1/E4 2/E4 3/E4 | 1/E4 2/E4 3/E4 | 1/E4 2/G4 3/C4 4&/D4 | 1/E4 3/r | \
             1/F4 2/F4 3/F4 4&/F4 | 1/F4 2/E4 3/E4 4/E4 &/E4 | 1/E4 2/D4 3/D4 4/E4 | 1/D4 3/G4 | \
             1/E4 2/E4 3/E4 | 1/E4 2/E4 3/E4 | 1/E4 2/G4 3/C4 4&/D4 | 1/E4 3/r | \
             1/F4 2/F4 3/F4 4&/F4 | 1/F4 2/E4 3/E4 4/E4 &/E4 | 1/G4 2/G4 3/F4 4/D4 | 1/C4 4/r",
            "1/C3 | 1/C3 | 1/C3 | 1/C3 | \
             1/F3 | 1/C3 | 1/D3 | 1/G2 | \
             1/C3 | 1/C3 | 1/C3 | 1/C3 | \
             1/F3 | 1/C3 | 1/G2 | 1/C3",
        ),
        // Folk song of the Thái people: named so, without an author, in the schoolbook "Âm nhạc 7", Chân trời sáng
        // tạo. https://www.youtube.com/watch?v=i0W8Cs6iZEQ, and the same tune in
        // https://sheetnhachay.com/inh-la-oi-dan-ca-thai/
        song(
            "Inh lả ơi",
            2,
            100,
            "1/A4 2/E4 &/G4 | 1/A4 2/r | 1/G4 2/E4 | 1/D4 2/r | \
             1/A4 2/E4 | 1/D4 2/E4 | 1/A4 2/A4 &/G4 | 1/E4 2/G4 &/r | \
             1/D4 2/E4 | 1/A4 2/E4 | 1/G4 2/G4 &/E4 | 1/D4 2/r | \
             1/A4 2/E4 &/G4 | 1/A4 2/r | 1/G4 2/E4 | 1/G4 2/r",
            "1/A2 | 1/A2 | 1/C3 | 1/D3 | \
             1/A2 | 1/D3 | 1/A2 | 1/C3 | \
             1/D3 | 1/A2 | 1/C3 | 1/D3 | \
             1/A2 | 1/A2 | 1/C3 | 1/C3",
        ),
        // Folk song of southern Vietnam: named so in https://cdsptw.edu.vn/articledetail.aspx?articleid=100846, which
        // has this tune, and with Trần Kiết Tường as its collector in the schoolbook "Âm nhạc 1", Chân trời sáng tạo,
        // where the last bars go another way. https://www.youtube.com/watch?v=oOVEJN4bdUo
        song(
            "Lý cây xanh",
            2,
            100,
            "1/r 2&/A4 | 1/G4 2/G4 | 1/G4 2/r &/E4 | 1/C5 2/A4 | \
             1/G4 2/r &/G4 | 1/E4 &/G4 2/E4 &/D4 | 1/C4 2/r &/G4 | 1/C5 2/A4 | \
             1/G4 2/r &/A4 | 1/G4 &/E4 2/G4 &/A4 | 1/G4 2/r &/A4 | 1/G4 &/E4 2/G4 &/A4 | \
             1/G4",
            "1/r | 1/C3 | 1/C3 | 1/A2 | \
             1/C3 | 1/G2 | 1/C3 | 1/A2 | \
             1/C3 | 1/C3 | 1/G2 | 1/C3 | \
             1/C3",
        ),
        // "Stille Nacht", 1818, by Franz Xaver Gruber, who died in 1863, as it is sung today.
        // https://en.wikipedia.org/wiki/Silent_Night
        song(
            "Đêm thánh vô cùng",
            6,
            45,
            "1/G4 2&/A4 3/G4 4/E4 | 1/G4 2&/A4 3/G4 4/E4 | 1/D5 3/D5 4/B4 | 1/C5 3/C5 4/G4 | \
             1/A4 3/A4 4/C5 5&/B4 6/A4 | 1/G4 2&/A4 3/G4 4/E4 | 1/A4 3/A4 4/C5 5&/B4 6/A4 | 1/G4 2&/A4 3/G4 4/E4 | \
             1/D5 3/D5 4/F5 5&/D5 6/B4 | 1/C5 4/E5 | 1/C5 2&/G4 3/E4 4/G4 5&/F4 6/D4 | 1/C4 4/t 6/r",
            "1/C3 | 1/C3 | 1/G2 | 1/C3 | \
             1/F3 | 1/C3 | 1/F3 | 1/C3 | \
             1/G2 | 1/C3 | 1/C3 4/G2 | 1/C3",
        ),
        // Folk song of southern Vietnam, collected and written down by Trần Kiết Tường.
        // https://hopamviet.vn/sheet/song/bac-kim-thang/W8IUWUZZ.html
        song(
            "Bắc kim thang",
            2,
            80,
            "1/r 2/E5 &/D5 | 1/C5 a/A4 2/C5 &/D5 a/C5 | 1/A4 2/A4 &/C5 | 1/G4 a/G4 2/G4 &/C5 | \
             1/A4 2/E5 &/E5 | 1/G4 a/A4 2/G4 &/A4 | 1/E5 2/E5 &/E5 | 1/E5 a/E5 2/A4 &/A4 a/C5 | \
             1/D5 2/D5 &/D5 | 1/D5 a/E5 2/E5 &/A4 a/C5 | 1/G4 2/C5 &/G4 | 1/A4 &/A4 a/C5 2/G4 &/E5 | \
             1/C5 &/G4 2/C5 &/r",
            "1/r | 1/C3 | 1/A2 | 1/E3 | \
             1/A2 | 1/G2 | 1/C3 | 1/A2 | \
             1/G2 | 1/A2 | 1/C3 | 1/A2 | \
             1/C3",
        ),
        // Folk song of the Red River delta: named so in lessons on the schoolbook "Âm nhạc 4",
        // https://baigiang.violet.vn/present/am-nhac-4-6539802.html. The tune is from
        // https://truongca.com/nhac/1197-co-la: its first verse, without the grace notes.
        song(
            "Cò lả",
            2,
            60,
            "1/r 2&/C5 | 1/G4 2/G4 &/C5 | 1/G4 &/C5 a/D5 2/C5 | 1/G4 &/C5 2/C5 &/A4 a/G4 | \
             1/A4 2&/A4 a/G4 | 1/F4 2/F4 &/C4 | 1/C4 &/F4 a/G4 2/C5 &/A4 | 1/A4 a/G4 2/A4 e/G4 &/A4 a/C5 | \
             1/F4 2/F4 &/G4 a/C5 | 1/A4 a/G4 2/A4 &/G4 a/C5 | 1/F4 2/G4 &/F4 | 1/F4 &/G4 a/A4 2/G4 &/F4 | \
             1/G4 2/C4 &/F4 a/G4 | 1/A4 2/G4 e/C5 &/A4 a/G4 | 1/F4 2/C4 &/F4 a/G4 | 1/A4 2/G4 e/C5 &/A4 a/G4 | \
             1/F4",
            "1/r | 1/C3 | 1/C3 | 1/C3 | \
             1/F3 | 1/D3 | 1/F3 | 1/A2 | \
             1/F3 | 1/A2 | 1/D3 | 1/F3 | \
             1/C3 | 1/A2 | 1/D3 | 1/C3 | \
             1/F3",
        ),
        // Folk song of northern Vietnam, whose author nobody knows:
        // https://www.sggp.org.vn/du-xuan-voi-dieu-hat-trong-com-post779356.html. The tune is from
        // https://vnguitar.net/threads/trong-com-dan-ca-quan-ho-bac-ninh.1538/, without what is played before and after
        // the singing, and with four even notes for the six quick ones just before the end.
        song(
            "Trống cơm",
            2,
            70,
            "1/r 2&/G4 | 1/G4 &/C5 2/C5 &/D5 a/C5 | 1/G4 a/G4 2/G4 &/C5 | 1/C5 &/C5 a/C5 2/G4 e/F4 &/G4 | \
             1/G4 &/C5 a/C5 2/G4 e/F4 &/G4 | 1/G4 2/r &/C5 | 1/C5 a/D5 2/C5 &/D5 | 1/E5 2/r &/C5 | \
             1/C5 a/D5 2/C5 &/D5 | 1/E5 &/E5 a/E5 2/G4 a/A4 | 1/G4 a/A4 2/G4 e/A4 &/G4 a/A4 | 1/C5 &/C5 a/C5 2/A4 e/G4 &/A4 a/C5 | \
             1/G4 &/A4 2/C5 &/A4 | 1/G4 2/r &/G4 a/G4 | 1/C5 &/C5 a/C5 2/G4 e/A4 &/G4 a/A4 | 1/C5 2/r &/G4 a/G4 | \
             1/C5 &/C5 a/C5 2/G4 e/A4 &/G4 a/A4 | 1/C5 2/r &/C5 | 1/C5 a/D5 2/C5 &/D5 a/C5 | 1/G4 2/G5 a/A5 | \
             1/G5 a/G5 2/G5 &/E5 a/D5 | 1/E5 2/r &/E5 | 1/E5 &/G5 2/G5 &/E5 a/D5 | 1/C5 &/A4 2/C5 &/A4 | \
             1/G4 2/r &/A4 a/G4 | 1/E4 a/G4 2/E4 e/G4 &/E4 a/D4 | 1/C4 2/r &/A4 a/G4 | 1/E4 &/G4 2/E4 e/G4 &/E4 a/D4 | \
             1/C4",
            "1/r | 1/C3 | 1/C3 | 1/C3 | \
             1/C3 | 1/G2 | 1/C3 | 1/C3 | \
             1/G2 | 1/C3 | 1/G2 | 1/A2 | \
             1/F3 | 1/G2 | 1/C3 | 1/C3 | \
             1/C3 | 1/A2 | 1/C3 | 1/G2 | \
             1/E3 | 1/C3 | 1/C3 | 1/F3 | \
             1/G2 | 1/C3 | 1/A2 | 1/C3 2/G2 | \
             1/C3",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{Hand, Pitch, validate};
    use crate::timeline::onsets;
    use crate::{builtins, lesson_page};

    #[test]
    fn songs_are_valid_and_named_apart_from_every_lesson() {
        let songs = all();
        let names: Vec<_> = songs.iter().map(|l| l.name.as_str()).collect();
        let easy = ["Kìa con bướm vàng", "Twinkle Twinkle Little Star", "Khúc hoan ca", "Jingle Bells", "Inh lả ơi"];
        let hard = ["Lý cây xanh", "Đêm thánh vô cùng", "Bắc kim thang", "Cò lả", "Trống cơm"];
        assert_eq!(names, [easy, hard].concat());
        for song in &songs {
            assert_eq!(validate(song), Ok(()), "{}", song.name);
            assert!(builtins::all().iter().all(|l| l.name != song.name));
            assert!(lesson_page::page(song).is_none());
        }
        assert_eq!(builtins::all().len(), 32);
    }

    const REST: i32 = i32::MIN;

    /// (step above C4, ticks) of what the right hand strikes, and of its rests.
    fn melody(name: &str) -> Vec<(i32, u32)> {
        let song = all().into_iter().find(|l| l.name == name).expect("there is no Song of that name");
        let step = |p: Pitch| {
            assert_eq!(p.alter, 0, "{name} has a sign");
            p.diatonic() - 28
        };
        onsets(song.hand(Hand::Right)).into_iter().map(|(_, p, ticks)| (p.map_or(REST, step), ticks)).collect()
    }

    /// Notes as a source prints them, `pitch:ticks` or `r:ticks`, moved up by `steps`.
    fn printed(steps: i32, notes: &str) -> Vec<(i32, u32)> {
        let note = |n: &str| {
            let (pitch, ticks) = n.split_once(':').unwrap();
            let step = "CDEFGAB".find(&pitch[..1]).map_or(REST, |letter| {
                let octave: i32 = pitch[pitch.len() - 1..].parse().unwrap();
                letter as i32 + (octave - 4) * 7 + steps
            });
            (step, ticks.parse().unwrap())
        };
        notes.split_whitespace().filter(|n| *n != "|").map(note).collect()
    }

    /// The tunes as their sources have them, in degrees from the tonic, 0 being the tonic.
    #[test]
    fn the_right_hand_has_the_tune_of_the_source() {
        let tune = |octave: i32, notes: &[(i32, u32)]| notes.iter().map(|(d, t)| (d + octave, *t)).collect::<Vec<_>>();
        let bells = [(0, 12), (1, 12), (2, 12), (0, 12)];
        let sleep = [(2, 12), (3, 12), (4, 24)];
        let ring = [(4, 6), (5, 6), (4, 6), (3, 6), (2, 12), (0, 12)];
        let end = [(0, 12), (-3, 12), (0, 24)];
        let twice = [bells.repeat(2), sleep.repeat(2), ring.repeat(2), end.repeat(2)].concat();
        assert_eq!(melody("Kìa con bướm vàng"), tune(7, &twice));

        let line = |notes: [i32; 7]| notes.iter().enumerate().map(|(i, &d)| (d, if i == 6 { 24 } else { 12 })).collect::<Vec<_>>();
        let (star, wonder, sky) = (line([0, 0, 4, 4, 5, 5, 4]), line([3, 3, 2, 2, 1, 1, 0]), line([4, 4, 3, 3, 2, 2, 1]));
        let whole = [&star, &wonder, &sky, &sky, &star, &wonder].map(|l| l.as_slice()).concat();
        assert_eq!(melody("Twinkle Twinkle Little Star"), tune(0, &whole));

        let start = [2, 2, 3, 4, 4, 3, 2, 1, 0, 0, 1, 2].map(|d| (d, 12));
        let (half, close) = ([(2, 18), (1, 6), (1, 24)], [(1, 18), (0, 6), (0, 24)]);
        let middle = [
            (1, 12), (1, 12), (2, 12), (0, 12), (1, 12), (2, 6), (3, 6), (2, 12), (0, 12),
            (1, 12), (2, 6), (3, 6), (2, 12), (1, 12), (0, 12), (1, 12), (-3, 12),
        ];
        // The last line comes in a beat early and holds its first note over the barline.
        let mut again = start.to_vec();
        again[0].1 = 24;
        let whole = [&start[..], &half, &start, &close, &middle, &again, &close].concat();
        assert_eq!(melody("Khúc hoan ca"), tune(7, &whole));
    }

    #[test]
    fn jingle_bells_has_the_tune_of_the_source() {
        // Printed in G major.
        let source = printed(
            -4,
            "B4:6 B4:6 B4:12 B4:6 B4:6 B4:12 | B4:6 D5:6 G4:9 A4:3 B4:12 r:12 | C5:6 C5:6 C5:9 C5:3 C5:6 B4:6 B4:6 B4:3 B4:3 | B4:6 A4:6 A4:6 B4:6 A4:12 D5:12 | \
             B4:6 B4:6 B4:12 B4:6 B4:6 B4:12 | B4:6 D5:6 G4:9 A4:3 B4:12 r:12 | C5:6 C5:6 C5:9 C5:3 C5:6 B4:6 B4:6 B4:3 B4:3 | D5:6 D5:6 C5:6 A4:6 G4:18 r:6",
        );
        assert_eq!(melody("Jingle Bells"), source.into_iter().map(|(step, ticks)| (step, ticks * 2)).collect::<Vec<_>>());
    }

    #[test]
    fn inh_la_oi_has_the_tune_of_the_source() {
        // As the schoolbook prints it, where every F has a sharp.
        let source = printed(
            -1,
            "B4:12 F#4:6 A4:6 | B4:12 r:12 | A4:12 F#4:12 | E4:12 r:12 | \
             B4:12 F#4:12 | E4:12 F#4:12 | B4:12 B4:6 A4:6 | F#4:12 A4:6 r:6 | \
             E4:12 F#4:12 | B4:12 F#4:12 | A4:12 A4:6 F#4:6 | E4:12 r:12 | \
             B4:12 F#4:6 A4:6 | B4:12 r:12 | A4:12 F#4:12 | A4:12 r:12",
        );
        assert_eq!(melody("Inh lả ơi"), source);
    }

    #[test]
    fn ly_cay_xanh_has_the_tune_of_the_source() {
        // Printed in C major.
        let source = printed(
            0,
            "r:18 A4:6 | G4:12 G4:12 | G4:12 r:6 E4:6 | C5:12 A4:12 | \
             G4:12 r:6 G4:6 | E4:6 G4:6 E4:6 D4:6 | C4:12 r:6 G4:6 | C5:12 A4:12 | \
             G4:12 r:6 A4:6 | G4:6 E4:6 G4:6 A4:6 | G4:12 r:6 A4:6 | G4:6 E4:6 G4:6 A4:6 | \
             G4:24",
        );
        assert_eq!(melody("Lý cây xanh"), source);
    }

    #[test]
    fn dem_thanh_vo_cung_has_the_tune_of_the_source() {
        // Written in C major there.
        let source = printed(
            0,
            "G4:9 A4:3 G4:6 E4:18 | G4:9 A4:3 G4:6 E4:18 | D5:12 D5:6 B4:18 | C5:12 C5:6 G4:18 | \
             A4:12 A4:6 C5:9 B4:3 A4:6 | G4:9 A4:3 G4:6 E4:18 | A4:12 A4:6 C5:9 B4:3 A4:6 | G4:9 A4:3 G4:6 E4:18 | \
             D5:12 D5:6 F5:9 D5:3 B4:6 | C5:18 E5:18 | C5:9 G4:3 E4:6 G4:9 F4:3 D4:6 | C4:30 r:6",
        );
        assert_eq!(melody("Đêm thánh vô cùng"), source);
    }

    #[test]
    fn bac_kim_thang_has_the_tune_of_the_source() {
        // Printed in G major.
        let source = printed(
            3,
            "r:12 B4:6 A4:6 | G4:9 E4:3 G4:6 A4:3 G4:3 | E4:12 E4:6 G4:6 | D4:9 D4:3 D4:6 G4:6 | \
             E4:12 B4:6 B4:6 | D4:9 E4:3 D4:6 E4:6 | B4:12 B4:6 B4:6 | B4:9 B4:3 E4:6 E4:3 G4:3 | \
             A4:12 A4:6 A4:6 | A4:9 B4:3 B4:6 E4:3 G4:3 | D4:12 G4:6 D4:6 | E4:6 E4:3 G4:3 D4:6 B4:6 | \
             G4:6 D4:6 G4:6 r:6",
        );
        assert_eq!(melody("Bắc kim thang"), source);
    }

    #[test]
    fn co_la_has_the_tune_of_the_source() {
        // Its home note is F, but it has no B and so no sign.
        let source = printed(
            0,
            "r:18 C5:6 | G4:12 G4:6 C5:6 | G4:6 C5:3 D5:3 C5:12 | G4:6 C5:6 C5:6 A4:3 G4:3 | \
             A4:18 A4:3 G4:3 | F4:12 F4:6 C4:6 | C4:6 F4:3 G4:3 C5:6 A4:6 | A4:9 G4:3 A4:3 G4:3 A4:3 C5:3 | \
             F4:12 F4:6 G4:3 C5:3 | A4:9 G4:3 A4:6 G4:3 C5:3 | F4:12 G4:6 F4:6 | F4:6 G4:3 A4:3 G4:6 F4:6 | \
             G4:12 C4:6 F4:3 G4:3 | A4:12 G4:3 C5:3 A4:3 G4:3 | F4:12 C4:6 F4:3 G4:3 | A4:12 G4:3 C5:3 A4:3 G4:3 | \
             F4:24",
        );
        assert_eq!(melody("Cò lả"), source);
    }

    #[test]
    fn trong_com_has_the_tune_of_the_source() {
        // From the first word to the last. In the bar before the last the source has E G and then E G E D twice as fast.
        let source = printed(
            0,
            "r:18 G4:6 | G4:6 C5:6 C5:6 D5:3 C5:3 | G4:9 G4:3 G4:6 C5:6 | C5:6 C5:3 C5:3 G4:3 F4:3 G4:6 | \
             G4:6 C5:3 C5:3 G4:3 F4:3 G4:6 | G4:12 r:6 C5:6 | C5:9 D5:3 C5:6 D5:6 | E5:12 r:6 C5:6 | \
             C5:9 D5:3 C5:6 D5:6 | E5:6 E5:3 E5:3 G4:9 A4:3 | G4:9 A4:3 G4:3 A4:3 G4:3 A4:3 | C5:6 C5:3 C5:3 A4:3 G4:3 A4:3 C5:3 | \
             G4:6 A4:6 C5:6 A4:6 | G4:12 r:6 G4:3 G4:3 | C5:6 C5:3 C5:3 G4:3 A4:3 G4:3 A4:3 | C5:12 r:6 G4:3 G4:3 | \
             C5:6 C5:3 C5:3 G4:3 A4:3 G4:3 A4:3 | C5:12 r:6 C5:6 | C5:9 D5:3 C5:6 D5:3 C5:3 | G4:12 G5:9 A5:3 | \
             G5:9 G5:3 G5:6 E5:3 D5:3 | E5:12 r:6 E5:6 | E5:6 G5:6 G5:6 E5:3 D5:3 | C5:6 A4:6 C5:6 A4:6 | \
             G4:12 r:6 A4:3 G4:3 | E4:9 G4:3 E4:3 G4:3 E4:3 D4:3 | C4:12 r:6 A4:3 G4:3 | E4:6 G4:6 E4:3 G4:3 E4:3 D4:3 | \
             C4:24",
        );
        assert_eq!(melody("Trống cơm"), source);
    }

    #[test]
    fn the_left_hand_is_simple() {
        for song in all() {
            // It may wait for the first full bar of the tune.
            let notes: Vec<_> = onsets(song.hand(Hand::Left)).into_iter().skip_while(|n| n.1.is_none()).collect();
            assert!(notes.iter().all(|n| n.1.is_some() && n.2 >= 12), "{}", song.name);
            let long = notes.iter().filter(|n| n.2 >= 24).count();
            assert!(long * 4 >= notes.len() * 3, "{}", song.name);
        }
    }
}
