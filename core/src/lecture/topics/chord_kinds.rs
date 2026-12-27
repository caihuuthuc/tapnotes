//! The Lectures on every interval and on the chords beyond major and minor.

use super::super::Lecture;
use super::{Shown, CHORDS, heard_chords, keyboards, left, pairs, progression, right, section, spelled, spread, stacked, two_hands};
use crate::theory::Note;

/// Two notes spelled as `C4 F4`.
fn pair(notes: &str) -> [Note; 2] {
    let notes: Vec<Note> = spelled(notes).iter().map(|p| (p.diatonic(), p.alter)).collect();
    notes.try_into().expect("two notes")
}

fn shown(list: &[(&str, &str)]) -> Shown {
    pairs(&list.iter().map(|&(notes, label)| (pair(notes), label)).collect::<Vec<_>>())
}

pub fn qualities() -> Lecture {
    Lecture {
        id: "interval-qualities",
        part: CHORDS,
        title: "Đủ các quãng và đảo quãng",
        about: "Đúng, trưởng, thứ, tăng, giảm",
        summary: [
            "Quãng trưởng rộng hơn quãng thứ cùng số một nửa cung.",
            "Quãng 4 tăng và 5 giảm đều rộng sáu nửa cung.",
            "Hai quãng đơn đảo nhau có tổng số bằng 9.",
        ],
        sections: vec![
            section(
                "Bốn quãng đúng",
                "Quãng 1, 4, 5 và 8 nghe trong và vững, gọi là quãng đúng. \
                 Quãng 1 đúng là hai nốt cùng một phím. \
                 Quãng 4 đúng có 5 nửa cung, quãng 5 đúng có 7, quãng 8 đúng có 12.",
                shown(&[("C4 C4", "1 đúng"), ("C4 F4", "4 đúng"), ("C4 G4", "5 đúng"), ("C4 C5", "8 đúng")]),
            ),
            section(
                "Quãng 2 và quãng 3",
                "Quãng 2, 3, 6 và 7 có hai cỡ, trưởng và thứ, cỡ thứ hẹp hơn nửa cung. \
                 Quãng 2 thứ có 1 nửa cung, 2 trưởng có 2. \
                 Quãng 3 thứ có 3 nửa cung, 3 trưởng có 4.",
                shown(&[("E4 F4", "2 thứ"), ("C4 D4", "2 trưởng"), ("D4 F4", "3 thứ"), ("C4 E4", "3 trưởng")]),
            ),
            section(
                "Quãng 6 và quãng 7",
                "Quãng 6 thứ có 8 nửa cung, 6 trưởng có 9. \
                 Quãng 7 thứ có 10 nửa cung, 7 trưởng có 11. \
                 Từ nốt chủ của gam trưởng đi lên, quãng nào cũng là đúng hoặc trưởng.",
                shown(&[("E4 C5", "6 thứ"), ("C4 A4", "6 trưởng"), ("D4 C5", "7 thứ"), ("C4 B4", "7 trưởng")]),
            ),
            section(
                "Quãng tăng và quãng giảm",
                "Quãng đúng hoặc trưởng rộng thêm nửa cung là quãng tăng. \
                 Quãng đúng hoặc thứ hẹp đi nửa cung là quãng giảm. \
                 Hay gặp nhất là 4 tăng, Fa–Si, và 5 giảm, Si–Fa. \
                 Cả hai đều có 6 nửa cung, vừa đúng nửa quãng 8, nghe rất căng.",
                shown(&[("F4 B4", "4 tăng"), ("B4 F5", "5 giảm")]),
            ),
            section(
                "Đảo quãng",
                "Đưa nốt thấp lên một quãng 8 là đảo quãng. Số của quãng cũ và quãng mới cộng lại luôn bằng 9: \
                 3 thành 6, 4 thành 5, 2 thành 7. \
                 Trưởng đổi thành thứ, tăng đổi thành giảm và ngược lại, còn đúng vẫn là đúng. \
                 Nhờ vậy khỏi phải đếm quãng rộng: Mi–Đô là đảo của Đô–Mi, 3 trưởng, nên nó là 6 thứ.",
                shown(&[("C4 E4", "3 trưởng"), ("E4 C5", "6 thứ"), ("C4 F4", "4 đúng"), ("F4 C5", "5 đúng")]),
            ),
            section(
                "Thuận và nghịch",
                "Quãng đúng, quãng 3 và quãng 6 nghe êm, gọi là quãng thuận. \
                 Quãng 2, quãng 7, 4 tăng và 5 giảm nghe chỏi, gọi là quãng nghịch. \
                 Nghịch không có nghĩa là sai: nó tạo độ căng để chỗ thuận theo sau nghe dễ chịu. \
                 Ở đây 4 tăng Fa–Si mở ra thành 6 thứ Mi–Đô.",
                {
                    let pairs = [("F4+B4", "Quãng nghịch"), ("E4+C5", "Quãng thuận")];
                    let mut drawings = keyboards(&pairs);
                    drawings.insert(0, stacked(0, &[("F4+B4", "nghịch"), ("E4+C5", "thuận")]));
                    (drawings, heard_chords(pairs.map(|p| p.0)))
                },
            ),
        ],
        guide: vec![
            right(
                "Quãng 4 đúng và 5 đúng từ Đô: ngón 1 ở yên, ngón 4 đánh Fa, ngón 5 đánh Sol. \
                 Nghe hai nốt vang cùng lúc.",
                "C4=1 F4=4 C4+F4=14/2 C4=1 G4=5 C4+G4=15/2",
            ),
            right(
                "Quãng 6 rồi quãng 7: ngón 5 với thêm một phím, từ La sang Si. Quãng 6 êm, quãng 7 chỏi.",
                "C4+A4=15/2 C4+B4=15/2",
            ),
            right(
                "Quãng 4 tăng về chỗ nghỉ: Fa lùi xuống Mi, Si bước lên Đô, hai ngón mở ra hai phía.",
                "F4+B4=24/2 E4+C5=15/2",
            ),
            left(
                "Đảo quãng bằng tay trái: trước hết là Đô–Mi, quãng 3 trưởng, bằng ngón 5 và 3.",
                "C3=5 E3=3 C3+E3=53/2",
            ),
            left(
                "Dời tay lên: ngón 5 đánh Mi, ngón 1 đánh Đô giữa. \
                 Đô đã nhảy lên một quãng 8, nên quãng 3 trưởng thành quãng 6 thứ.",
                "E3=5 C4=1 E3+C4=51/2",
            ),
        ],
    }
}

pub fn more_triads() -> Lecture {
    Lecture {
        id: "more-triads",
        part: CHORDS,
        title: "Hợp âm giảm, tăng, sus và thể đảo",
        about: "Những hợp âm ba nốt còn lại",
        summary: [
            "Hai quãng 3 thứ tạo hợp âm ba giảm, hai quãng 3 trưởng tạo hợp âm ba tăng.",
            "Sus2 và sus4 thay nốt 3 bằng nốt 2 hoặc 4.",
            "Nốt trầm nhất quyết định thể đảo.",
        ],
        sections: vec![
            section(
                "Giảm và tăng",
                "Chồng hai quãng 3 thứ, 3 + 3 nửa cung, là hợp âm giảm: Si, Rê, Fa, viết B°. \
                 Chồng hai quãng 3 trưởng, 4 + 4 nửa cung, là hợp âm tăng: Đô, Mi, Sol♯, viết C+. \
                 Cả hai không có quãng 5 đúng nên nghe chông chênh, thường chỉ lướt qua để đến hợp âm khác.",
                spread(&[("B3+D4+F4", "B°"), ("C4+E4+G#4", "C+")]),
            ),
            section(
                "Hợp âm sus",
                "Thay nốt giữa của hợp âm bằng nốt bên cạnh thì được hợp âm sus, viết tắt của suspended, nghĩa là treo. \
                 Số 4 và 2 là quãng tính từ nốt gốc: Csus4 có Fa thay cho Mi, Csus2 có Rê thay cho Mi. \
                 Không có quãng 3 nên nó không trưởng cũng không thứ, nghe lơ lửng. \
                 Nó thường trở về hợp âm trưởng ngay sau đó.",
                progression(0, &[("C4+F4+G4", "Csus4"), ("C4+E4+G4", "C"), ("C4+D4+G4", "Csus2"), ("C4+E4+G4", "C")]),
            ),
            section(
                "Thể đảo",
                "Lấy hợp âm Đô trưởng: Đô, Mi, Sol. Nốt gốc ở dưới cùng là thể gốc. \
                 Đưa nốt gốc lên trên là đảo 1, nốt thấp nhất giờ là Mi. \
                 Đưa thêm Mi lên trên là đảo 2, nốt thấp nhất là Sol. \
                 Vẫn là hợp âm ấy, chỉ khác màu sắc và chỗ đặt tay.",
                spread(&[("C4+E4+G4", "thể gốc"), ("E4+G4+C5", "đảo 1"), ("G4+C5+E5", "đảo 2")]),
            ),
            section(
                "Ký hiệu có gạch chéo",
                "Chữ sau gạch chéo là nốt trầm nhất: C/E là Đô trưởng với Mi ở dưới cùng, C/G là với Sol. \
                 Khi đệm, tay phải đánh hợp âm C, tay trái đánh nốt sau gạch chéo. \
                 Ở đây khuông trên là tay phải, khuông dưới là tay trái.",
                two_hands(&[("E3+C4+E4+G4", "C/E"), ("G3+C4+E4+G4", "C/G")]),
            ),
        ],
        guide: vec![
            right(
                "Hợp âm Si giảm bằng ngón 1, 3, 5, toàn phím trắng: hai quãng 3 đều hẹp như nhau.",
                "B3=1 D4=3 F4=5 B3+D4+F4=135",
            ),
            right(
                "Từ Đô trưởng sang Đô tăng: chỉ ngón 5 lên phím đen Sol♯.",
                "C4+E4+G4=135/2 C4+E4+G#4=135/2",
            ),
            right(
                "Csus4 trở về C: ngón 4 ở Fa nhấc lên, ngón 3 hạ xuống Mi, hai ngón ngoài giữ yên.",
                "C4+F4+G4=145/2 C4+E4+G4=135/2",
            ),
            right(
                "Đô trưởng đảo 1: ngón 1, 2, 5. Khoảng rộng nằm ở trên, giữa Sol và Đô.",
                "E4=1 G4=2 C5=5 E4+G4+C5=125",
            ),
            right(
                "Đô trưởng đảo 2: ngón 1, 3, 5. Khoảng rộng nằm ở dưới, giữa Sol và Đô.",
                "G4=1 C5=3 E5=5 G4+C5+E5=135",
            ),
            left(
                "Tay trái đảo 1: ngón 5, 3, 1. Ngón cái rơi đúng vào Đô giữa.",
                "E3=5 G3=3 C4=1 E3+G3+C4=531",
            ),
        ],
    }
}

pub fn sevenths() -> Lecture {
    Lecture {
        id: "sevenths",
        part: CHORDS,
        title: "Hợp âm bảy",
        about: "Bốn nốt, đầy và căng hơn",
        summary: [
            "Thêm quãng 7 tính từ gốc vào hợp âm ba để có hợp âm bảy.",
            "Cmaj7 có Si, C7 có Si giáng.",
            "Khi G7 về C, nghe Si lên Đô và Fa xuống Mi.",
        ],
        sections: vec![
            section(
                "Chồng thêm một quãng 3",
                "Lấy hợp âm ba rồi chồng thêm một quãng 3 nữa là có bốn nốt: nốt gốc, 3, 5 và 7. \
                 Từ Sol: Sol, Si, Rê, Fa, gọi là Sol bảy, viết G7. \
                 Tên gọi đến từ quãng 7 giữa nốt gốc và nốt trên cùng.",
                spread(&[("G4+B4+D5+F5", "G7")]),
            ),
            section(
                "Ba loại hay gặp",
                "Cmaj7 là hợp âm trưởng với quãng 7 trưởng, nghe êm và mơ màng; maj viết tắt của major, là trưởng. \
                 C7 là hợp âm trưởng với quãng 7 thứ, nghe căng, gọi là bảy át. \
                 Cm7 là hợp âm thứ với quãng 7 thứ, nghe mềm và tối.",
                spread(&[("C4+E4+G4+B4", "Cmaj7"), ("C4+E4+G4+Bb4", "C7"), ("C4+Eb4+G4+Bb4", "Cm7")]),
            ),
            section(
                "Hai loại căng nhất",
                "Thêm vào hợp âm giảm một nốt cách nốt gốc quãng 7 thứ, Si–La, thì được Bm7♭5, còn gọi là nửa giảm. \
                 Ký hiệu ♭5 nghĩa là nốt 5 hạ nửa cung. \
                 Nốt thêm cách nốt gốc quãng 7 giảm, Si–La♭, thì được B°7, bốn nốt cách đều nhau 3 nửa cung. \
                 Cả hai rất muốn đi tiếp sang hợp âm khác.",
                spread(&[("B3+D4+F4+A4", "Bm7♭5"), ("B3+D4+F4+Ab4", "B°7")]),
            ),
            section(
                "Bảy át kéo về chủ",
                "Trong G7 có quãng 5 giảm Si–Fa. Si muốn lên Đô, Fa muốn xuống Mi. \
                 Hai nốt ấy đi xong, cộng với Sol giữ yên, là đủ hợp âm Đô trưởng. \
                 Đó là lý do G7 rồi C nghe như một câu đã nói hết.",
                progression(0, &[("B3+D4+F4+G4", "G7/B"), ("C4+E4+G4", "C")]),
            ),
            section(
                "Đảo và bỏ bớt nốt",
                "Bốn nốt thì có ba thể đảo, nốt trầm nhất lần lượt là Si, Rê và Fa. \
                 Khi tay không với đủ, bỏ nốt 5 là Rê: Sol, Si, Fa vẫn nghe ra G7. \
                 Đừng bỏ nốt 3 và nốt 7, vì hai nốt đó cho biết loại hợp âm.",
                progression(
                    0,
                    &[
                        ("G4+B4+D5+F5", "G7"),
                        ("B3+D4+F4+G4", "G7/B"),
                        ("D4+F4+G4+B4", "G7/D"),
                        ("F4+G4+B4+D5", "G7/F"),
                        ("G4+B4+F5", "bỏ Rê"),
                    ],
                ),
            ),
        ],
        guide: vec![
            right(
                "Cmaj7 bằng ngón 1, 2, 3, 5. Đánh từng nốt trước, rồi thả cả bốn ngón xuống.",
                "C4=1 E4=2 G4=3 B4=5 C4+E4+G4+B4=1235",
            ),
            right(
                "Cmaj7, C7 rồi Cm7: mỗi lần chỉ một ngón lùi nửa cung. \
                 Đầu tiên ngón 5 từ Si sang Si♭, sau đó ngón 2 từ Mi sang Mi♭.",
                "C4+E4+G4+B4=1235/2 C4+E4+G4+Bb4=1235/2 C4+Eb4+G4+Bb4=1235/4",
            ),
            right(
                "G7 rồi về C, G7 bỏ nốt Rê cho gọn tay. Si lên Đô, Fa xuống Mi, còn Sol giữ yên ở ngón 5.",
                "B3+F4+G4=145/2 C4+E4+G4=135/2",
            ),
            left(
                "Tay trái đánh C7 bằng ngón 5, 3, 2, 1. Ngón cái nằm trên phím đen Si♭.",
                "C3=5 E3=3 G3=2 Bb3=1 C3+E3+G3+Bb3=5321/4",
            ),
        ],
    }
}
