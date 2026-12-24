//! The Songs for Sight-reading, easy ones first. The melody of each is taken from the source noted
//! beside it, moved to C major; the left hand is our own.

use crate::lesson::Lesson;
use crate::text;

fn song(name: &str, tempo: u16, right: &str, left: &str) -> Lesson {
    text::parse(&format!("R: {right}\nL: {left}"), name, 4, tempo).expect("a Song is valid")
}

pub fn all() -> Vec<Lesson> {
    vec![
        // "Frère Jacques": the tune is in a French manuscript of about 1780 and was printed in
        // "La Clé du caveau", Paris 1811. https://en.wikipedia.org/wiki/Fr%C3%A8re_Jacques
        song(
            "Kìa con bướm vàng",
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
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{Hand, validate};
    use crate::timeline::onsets;
    use crate::{builtins, lesson_page};

    #[test]
    fn songs_are_valid_and_named_apart_from_every_lesson() {
        let songs = all();
        let names: Vec<_> = songs.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["Kìa con bướm vàng", "Twinkle Twinkle Little Star", "Khúc hoan ca"]);
        for song in &songs {
            assert_eq!(validate(song), Ok(()), "{}", song.name);
            assert!(builtins::all().iter().all(|l| l.name != song.name));
            assert!(lesson_page::page(song).is_none());
        }
        assert_eq!(builtins::all().len(), 32);
    }

    /// (step above C4, ticks) of what the right hand strikes.
    fn melody(name: &str) -> Vec<(i32, u32)> {
        let song = all().into_iter().find(|l| l.name == name).unwrap();
        onsets(song.hand(Hand::Right)).into_iter().map(|(_, p, ticks)| (p.unwrap().diatonic() - 28, ticks)).collect()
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
    fn the_left_hand_is_simple() {
        for song in all() {
            let notes = onsets(song.hand(Hand::Left));
            assert!(notes.iter().all(|n| n.1.is_some() && n.2 >= 12), "{}", song.name);
            let long = notes.iter().filter(|n| n.2 >= 24).count();
            assert!(long * 4 >= notes.len() * 3, "{}", song.name);
        }
    }
}
