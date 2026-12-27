//! How notes are spelled: names, signs and key signatures. A name counts from C = 0.

use crate::lesson::{NAMES_VI, Pitch};

/// A note as `Pitch::diatonic` and its sign.
pub(crate) type Note = (i32, i8);

/// Names in the order a key signature adds its sharps; flats come in the other way round.
const SHARPS: [usize; 7] = [3, 0, 4, 1, 5, 2, 6];

/// Names with the sign the key signature gives them, in the order they are written. `key` counts its
/// sharps, or its flats when negative.
pub(crate) fn key_signs(key: i8) -> impl Iterator<Item = (usize, i8)> {
    let name = move |i: usize| if key > 0 { SHARPS[i] } else { SHARPS[6 - i] };
    (0..key.unsigned_abs() as usize).map(move |i| (name(i), key.signum()))
}

/// What the key signature does to the note of that name.
pub(crate) fn key_alter(key: i8, name: usize) -> i8 {
    key_signs(key).find(|s| s.0 == name).map_or(0, |s| s.1)
}

/// Mi♯, Si♯, Đô♭ and Fa♭ would only confuse here.
pub(crate) fn rare(name: usize, sign: i8) -> bool {
    matches!((name, sign), (2 | 6, 1) | (0 | 3, -1))
}

/// "Mi♭".
pub(crate) fn signed(name: usize, alter: i8) -> String {
    format!("{}{}", NAMES_VI[name], sign(alter))
}

/// "E♭".
pub(crate) fn letter(name: usize, alter: i8) -> String {
    format!("{}{}", ["C", "D", "E", "F", "G", "A", "B"][name], sign(alter))
}

/// Empty for a natural note.
pub(crate) fn sign(alter: i8) -> &'static str {
    match alter {
        1 => "♯",
        -1 => "♭",
        _ => "",
    }
}

pub(crate) fn pitch((d, alter): Note) -> Pitch {
    Pitch::from_diatonic(d, alter)
}

pub(crate) fn note_name((d, alter): Note) -> String {
    signed(d.rem_euclid(7) as usize, alter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_signature_adds_its_signs_in_order() {
        let names = |key| key_signs(key).map(|(name, sign)| signed(name, sign)).collect::<Vec<_>>();
        assert_eq!(names(4), ["Fa♯", "Đô♯", "Sol♯", "Rê♯"]);
        assert_eq!(names(-4), ["Si♭", "Mi♭", "La♭", "Rê♭"]);
        assert_eq!(names(0), [""; 0]);
        assert_eq!((key_alter(2, 0), key_alter(2, 4), key_alter(-2, 2)), (1, 0, -1));
    }
}
