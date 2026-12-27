//! The Lectures on scales and keys that follow the one on C major.

use std::f64::consts::PI;

use super::super::{Lecture, Passage, PianoPassage, Sound};
use super::{Shown, SCALES, compared, heard, left, lesson, music, piano, right, section, spelled, then, written};
use crate::keys::Key;
use crate::lesson::Hand;
use crate::view::{Drawing, Shape, Under, row};

const C_MAJOR: &str = "C4 D4 E4 F4 G4 A4 B4 C5";
const G_MAJOR: &str = "G4 A4 B4 C5 D5 E5 F#5 G5";
const F_MAJOR: &str = "F4 G4 A4 Bb4 C5 D5 E5 F5";

/// Music in 4/4 for the right hand, with its signs and naturals, and its fingers in order.
fn signed(text: &'static str, score: &str, fingers: &[u8]) -> Passage {
    PianoPassage::of_rhythm(text, Hand::Right, lesson(4, score), fingers).into()
}

/// Two black keys, each with the two names it has.
fn both_names() -> Drawing {
    let mut keys = piano(&spelled("C#4 F#4"), Under::Names);
    for s in &mut keys.shapes {
        if let Shape::Text { size, text, .. } = s {
            let other = match text.as_str() {
                "Đô♯" => "Rê♭",
                "Fa♯" => "Sol♭",
                _ => continue,
            };
            *size = 8.5;
            *text = format!("{text}/{other}");
        }
    }
    keys
}

/// The notes of a scale on the staff, and on the piano with the steps between them.
fn scale(notes: &str, names: &[&str]) -> Shown {
    (vec![written(0, notes, names), piano(&spelled(notes), Under::Steps)], heard(notes))
}

pub fn accidentals() -> Lecture {
    Lecture {
        id: "accidentals",
        part: SCALES,
        title: "Dấu hoá, dấu bình và nốt trùng âm",
        about: "Một dấu thăng có hiệu lực đến đâu",
        summary: [
            "Dấu hoá bất thường tác động trên cùng dòng hoặc khe đến hết ô, trừ khi có dấu khác thay thế.",
            "Dấu bình đưa nốt về cao độ tự nhiên.",
            "Fa thăng và Sol giáng cùng một phím trên đàn piano.",
        ],
        sections: vec![
            section(
                "Dấu hoá giữ đến hết ô nhịp",
                "Dấu thăng, dấu giáng và dấu bình gọi chung là dấu hoá. \
                 Một dấu đứng trước nốt thì giữ cho mọi nốt sau nó trên cùng dòng hoặc khe ấy, đến hết ô nhịp. \
                 Ở đây nốt thứ ba vẫn là Fa♯ dù không ghi lại dấu. \
                 Qua vạch nhịp thì dấu hết hiệu lực: nốt đầu ô sau là Fa thường.",
                music("1/F#4 2/G4 3/F#4 4/A4 | 1/F4"),
            ),
            section(
                "Dấu bình",
                "Dấu bình ♮ xoá dấu thăng hoặc dấu giáng đang có, đưa nốt về phím trắng của nó. \
                 Ở đây nốt thứ hai là Fa♯, nốt thứ ba nhờ dấu bình mà trở lại Fa.",
                music("1/F4 2/F#4 3/F4 4/E4 | 1/G4"),
            ),
            section(
                "Nốt trùng âm",
                "Hai nốt khác tên mà cùng một phím đàn là hai nốt trùng âm: Đô♯ và Rê♭, Fa♯ và Sol♭. \
                 Viết tên nào là tuỳ gam, để mỗi tên nốt trong gam chỉ dùng một lần, như bạn sẽ thấy ở bài giảng sau. \
                 Phím trắng cũng có tên thứ hai: Mi♯ là phím Fa, Đô♭ là phím Si. \
                 Đôi khi có dấu thăng kép, hình chữ x, nâng một cung, và dấu giáng kép ♭♭, hạ một cung.",
                (
                    vec![
                        written(0, "C#4 Db4 F#4 Gb4", &["Đô♯", "Rê♭", "Fa♯", "Sol♭"]),
                        both_names(),
                    ],
                    heard("C#4 Db4 F#4 Gb4"),
                ),
            ),
        ],
        guide: vec![
            right(
                "Đi qua mọi phím, từng nửa cung một: đó là gam nửa cung. \
                 Ngón 3 đánh phím đen, ngón 1 đánh phím trắng. \
                 Khi hai phím trắng liền nhau, Mi rồi Fa, thì dùng ngón 1 rồi ngón 2.",
                "C4=1 C#4=3 D4=1 D#4=3 E4=1 F4=2 F#4=3 G4=1",
            ),
            signed(
                "Nốt thứ ba không ghi dấu nhưng vẫn là phím đen Fa♯, vì còn trong cùng ô nhịp. \
                 Sang ô sau mới là phím trắng Fa.",
                "1/F#4 2/G4 3/F#4 4/A4 | 1/F4",
                &[2, 3, 2, 4, 1],
            ),
            signed(
                "Dấu giáng rồi dấu bình: Si, Si♭, La, rồi nốt có dấu bình là phím trắng Si.",
                "1/B4 2/Bb4 3/A4 4/B4 | 1/C5",
                &[4, 3, 2, 4, 5],
            ),
            left(
                "Hai cách viết, một phím đàn: Fa♯ rồi Sol♭, sau đó Đô♯ rồi Rê♭. Ngón tay ở yên, chỉ tên nốt đổi.",
                "F#3=2 Gb3=2 C#3=4 Db3=4",
            ),
        ],
    }
}

pub fn major_keys() -> Lecture {
    Lecture {
        id: "major-keys",
        part: SCALES,
        title: "Các gam trưởng và hoá biểu",
        about: "Từ nốt nào cũng dựng được gam trưởng",
        summary: [
            "Gam trưởng đi theo các bước 1, 1, ½, 1, 1, 1, ½ cung.",
            "Hoá biểu áp dụng cho các nốt cùng tên ở mọi quãng tám.",
            "Sol trưởng có Fa thăng, Fa trưởng có Si giáng.",
        ],
        sections: vec![
            section(
                "Gam Sol trưởng",
                "Giữ các bước 1, 1, ½, 1, 1, 1, ½ cung nhưng bắt đầu từ Sol. \
                 Đến cuối gam, từ Mi phải lên một cung, nên nốt thứ bảy là Fa♯ chứ không phải Fa. \
                 Gam Sol trưởng vì vậy có một dấu thăng.",
                scale(G_MAJOR, &["Sol", "La", "Si", "Đô", "Rê", "Mi", "Fa♯", "Sol"]),
            ),
            section(
                "Gam Fa trưởng",
                "Bắt đầu từ Fa thì sau La chỉ được lên nửa cung, nên nốt thứ tư là Si♭. \
                 Gọi là Si♭ chứ không gọi La♯, để gam có đủ bảy tên nốt, mỗi tên một lần.",
                scale(F_MAJOR, &["Fa", "Sol", "La", "Si♭", "Đô", "Rê", "Mi", "Fa"]),
            ),
            section(
                "Hoá biểu",
                "Bài dùng các nốt của gam Sol trưởng và lấy Sol làm nốt chủ gọi là bài ở giọng Sol trưởng. \
                 Trong bài ấy hầu như nốt Fa nào cũng thăng. \
                 Để khỏi ghi đi ghi lại, dấu thăng được đặt một lần ngay sau khoá, gọi là hoá biểu. \
                 Dấu ở hoá biểu có hiệu lực cho cả bài, với mọi nốt cùng tên dù cao hay thấp. \
                 Đây lại là gam Sol trưởng, nốt thứ bảy vẫn là Fa♯.",
                (
                    vec![written(1, G_MAJOR, &["Sol", "La", "Si", "Đô", "Rê", "Mi", "Fa♯", "Sol"])],
                    heard(G_MAJOR),
                ),
            ),
            section(
                "Thứ tự của các dấu",
                "Các dấu luôn xuất hiện theo một thứ tự. \
                 Dấu thăng: Fa, Đô, Sol, Rê, La, Mi, Si. \
                 Dấu giáng thì đọc ngược lại: Si, Mi, La, Rê, Sol, Đô, Fa. \
                 Hoá biểu có ba dấu thăng thì chắc chắn là Fa♯, Đô♯ và Sol♯.",
                {
                    // The flats an octave below where they are written: no key is in both rows.
                    let (sharps, flats) = ("F#5 C#5 G#5 D#5 A#4 E#5 B#4", "Bb3 Eb4 Ab3 Db4 Gb3 Cb4 Fb3");
                    let signs = |signature, notes| {
                        let sound = Sound::melody(&spelled(notes));
                        (vec![row(Hand::Right, signature, &[], &[]), piano(&sound.pitches(), Under::Names)], Some(sound))
                    };
                    then(signs(7, sharps), signs(-7, flats))
                },
            ),
            section(
                "Nhìn hoá biểu biết giọng trưởng",
                "Với dấu thăng, lấy dấu cuối cùng rồi lên nửa cung: ba dấu thăng, dấu cuối là Sol♯, vậy là La trưởng. \
                 Với dấu giáng, dấu đứng ngay trước dấu cuối chính là nốt chủ: ba dấu giáng là Mi♭ trưởng. \
                 Còn hai trường hợp cần nhớ: không có dấu nào là Đô trưởng, một dấu giáng là Fa trưởng.",
                (
                    vec![
                        written(3, "A4", &["La trưởng"]),
                        piano(&spelled("G#4 A4"), Under::Names),
                        written(-3, "Eb4", &["Mi♭ trưởng"]),
                        piano(&spelled("Eb4"), Under::Names),
                    ],
                    heard("G#4 A4 Eb4"),
                ),
            ),
        ],
        guide: vec![
            right(
                "Gam Sol trưởng xếp ngón y như Đô trưởng: 1, 2, 3 rồi luồn ngón cái. \
                 Ngón 4 rơi vào phím đen Fa♯. \
                 Ở phần tập, dấu hoá ghi ngay trước nốt cho dễ thấy, bản nhạc thật ghi ở hoá biểu.",
                "G4=1 A4=2 B4=3 C5=1 D5=2 E5=3 F#5=4 G5=5",
            ),
            right(
                "Gam Fa trưởng khác một chút: dùng cả ngón 4 ở phím đen Si♭ rồi mới luồn ngón cái sang Đô, \
                 và kết bằng ngón 4.",
                "F4=1 G4=2 A4=3 Bb4=4 C5=1 D5=2 E5=3 F5=4",
            ),
            left(
                "Tay trái: gam Rê trưởng có hai dấu thăng, Fa♯ và Đô♯. \
                 Đến La là ngón 1 thì vắt ngón 3 qua sang Si.",
                "D3=5 E3=4 F#3=3 G3=2 A3=1 B3=3 C#4=2 D4=1",
            ),
        ],
    }
}

pub fn minor_scales() -> Lecture {
    const NATURAL: &str = "A4 B4 C5 D5 E5 F5 G5 A5";
    const NATURAL_DOWN: &str = "A5 G5 F5 E5 D5 C5 B4 A4";
    const HARMONIC: &str = "A4 B4 C5 D5 E5 F5 G#5 A5";
    const MELODIC: &str = "A4 B4 C5 D5 E5 F#5 G#5 A5";
    const C_MINOR: &str = "C4 D4 Eb4 F4 G4 Ab4 Bb4 C5";
    Lecture {
        id: "minor-scales",
        part: SCALES,
        title: "Ba gam thứ và giọng song song",
        about: "Gam nghe tối hơn, và ba dạng của nó",
        summary: [
            "Gam thứ hoà thanh nâng bậc VII của gam thứ tự nhiên.",
            "Gam thứ giai điệu cổ điển nâng VI và VII khi đi lên, thường trở về dạng tự nhiên khi đi xuống.",
            "Giọng song song chung hoá biểu, giọng cùng tên chung âm chủ.",
        ],
        sections: vec![
            section(
                "Gam thứ tự nhiên",
                "Đi từ La đến La trên các phím trắng là gam La thứ tự nhiên. \
                 Các bước là 1, ½, 1, 1, ½, 1, 1 cung. \
                 Nốt thứ ba chỉ cách nốt chủ một cung rưỡi thay vì hai cung, nên gam nghe tối và buồn hơn gam trưởng.",
                scale(NATURAL, &["La", "Si", "Đô", "Rê", "Mi", "Fa", "Sol", "La"]),
            ),
            section(
                "Gam thứ hoà thanh",
                "Nâng nốt thứ bảy lên nửa cung, Sol thành Sol♯, để nó kéo mạnh về La hơn. \
                 Giữa Fa và Sol♯ giờ rộng một cung rưỡi, nghe hơi lạ tai. \
                 Dạng này hay gặp nhất trong hợp âm, sẽ học ở Phần 3 và Phần 4.",
                scale(HARMONIC, &["La", "Si", "Đô", "Rê", "Mi", "Fa", "Sol♯", "La"]),
            ),
            section(
                "Gam thứ giai điệu",
                "Để giai điệu đi êm hơn, khi đi lên người ta nâng cả nốt thứ sáu và thứ bảy: Fa♯ và Sol♯. \
                 Khi đi xuống thì trả lại như gam thứ tự nhiên: Sol và Fa.",
                compared([
                    (MELODIC, written(0, MELODIC, &["La", "Si", "Đô", "Rê", "Mi", "Fa♯", "Sol♯", "La"]), "Đi lên"),
                    (NATURAL_DOWN, written(0, NATURAL_DOWN, &["La", "Sol", "Fa", "Mi", "Rê", "Đô", "Si", "La"]), "Đi xuống"),
                ]),
            ),
            section(
                "Giọng song song",
                "Đô trưởng và La thứ dùng chung bảy nốt, nên chung một hoá biểu. Hai giọng như vậy gọi là song song. \
                 Từ nốt chủ của giọng trưởng xuống một cung rưỡi là nốt chủ của giọng thứ song song. \
                 Sol trưởng song song với Mi thứ, cả hai có một dấu thăng. \
                 Nốt cuối và bè trầm chỉ gợi ý, nên hãy nghe cả câu để tìm nốt tạo cảm giác trở về.",
                compared([
                    ("G4", written(1, "G4", &["Sol trưởng"]), "Sol trưởng"),
                    ("E4", written(1, "E4", &["Mi thứ"]), "Mi thứ"),
                ]),
            ),
            section(
                "Giọng cùng tên",
                "Đô trưởng và Đô thứ có cùng nốt chủ nhưng khác hoá biểu, gọi là hai giọng cùng tên. \
                 So với Đô trưởng, Đô thứ tự nhiên hạ ba nốt Mi, La, Si thành Mi♭, La♭, Si♭. \
                 Nghe liền hai gam để thấy màu sắc đổi thế nào.",
                compared([
                    (C_MAJOR, written(0, C_MAJOR, &["Đô", "Rê", "Mi", "Fa", "Sol", "La", "Si", "Đô"]), "Đô trưởng"),
                    (C_MINOR, written(-3, C_MINOR, &["Đô", "Rê", "Mi♭", "Fa", "Sol", "La♭", "Si♭", "Đô"]), "Đô thứ"),
                ]),
            ),
        ],
        guide: vec![
            right(
                "La thứ tự nhiên, bắt đầu từ La dưới Đô giữa. Xếp ngón như Đô trưởng: 1, 2, 3 rồi luồn ngón cái sang Rê.",
                "A3=1 B3=2 C4=3 D4=1 E4=2 F4=3 G4=4 A4=5",
            ),
            right(
                "La thứ hoà thanh: chỉ đổi một phím, ngón 4 vươn lên phím đen Sol♯.",
                "A3=1 B3=2 C4=3 D4=1 E4=2 F4=3 G#4=4 A4=5",
            ),
            right(
                "La thứ giai điệu đi lên: ngón 3 và ngón 4 cùng lên phím đen, Fa♯ và Sol♯.",
                "A3=1 B3=2 C4=3 D4=1 E4=2 F#4=3 G#4=4 A4=5",
            ),
            right(
                "Rồi đi xuống bằng phím trắng: đến Rê là ngón 1 thì vắt ngón 3 qua sang Đô.",
                "A4=5 G4=4 F4=3 E4=2 D4=1 C4=3 B3=2 A3=1",
            ),
            left(
                "Tay trái: Đô thứ tự nhiên có ba phím đen, xếp ngón như Đô trưởng.",
                "C3=5 D3=4 Eb3=3 F3=2 G3=1 Ab3=3 Bb3=2 C4=1",
            ),
        ],
    }
}

/// The twelve major keys clockwise, the relative minor of each inside, and how many signs they have outside.
fn circle() -> Drawing {
    const MIDDLE: f64 = 130.0;
    let mut shapes: Vec<Shape> = [44.0, 78.0, 108.0]
        .map(|r| {
            let d = format!("M{},0A{r},{r} 0 1,1 {r},0A{r},{r} 0 1,1 {},0Z", -r, -r);
            Shape::Stroke { d, x: MIDDLE, y: MIDDLE, width: 0.8 }
        })
        .into();
    for hour in 0..12_i8 {
        let angle = hour as f64 * PI / 6.0;
        let mut word = |radius: f64, size: f64, down: f64, text: String| {
            let (x, y) = (MIDDLE + radius * angle.sin(), MIDDLE - radius * angle.cos() + size * 0.35 + down);
            shapes.push(Shape::Text { x, y, size, text });
        };
        let signature = if hour > 6 { hour - 12 } else { hour };
        let name = |signature, minor| Key { signature, minor }.tonic_name();
        if hour == 6 {
            word(61.0, 9.0, -5.0, name(6, true));
            word(61.0, 9.0, 5.0, name(-6, true));
            word(93.0, 11.0, -6.0, name(6, false));
            word(93.0, 11.0, 6.0, name(-6, false));
        } else {
            word(61.0, 10.0, 0.0, name(signature, true));
            word(93.0, 13.0, 0.0, name(signature, false));
        }
        let sign = if signature < 0 { "♭" } else { "♯" };
        let signs = match signature {
            0 => "0".into(),
            6 => "6♯ 6♭".into(),
            _ => format!("{}{sign}", signature.abs()),
        };
        word(119.0, 10.0, 0.0, signs);
    }
    Drawing { shapes, width: 2.0 * MIDDLE, height: 2.0 * MIDDLE }
}

pub fn fifths() -> Lecture {
    Lecture {
        id: "fifths",
        part: SCALES,
        title: "Vòng quãng 5",
        about: "Tấm bản đồ của mọi giọng",
        summary: [
            "Từ Đô đi theo chiều kim đồng hồ đến Sol rồi Rê.",
            "Đi ngược từ Đô đến Fa rồi Si giáng.",
            "Hai gam trưởng kề nhau trên vòng có sáu cao độ chung nếu bỏ qua quãng tám.",
        ],
        sections: vec![
            section(
                "Mỗi bước thêm một dấu thăng",
                "Từ Đô đếm lên năm tên nốt: Đô, Rê, Mi, Fa, Sol. Từ Đô đến Sol là một quãng 5. \
                 Đi lên một quãng 5 thì giọng mới có thêm đúng một dấu thăng: \
                 Sol trưởng một dấu, Rê trưởng hai dấu, La trưởng ba dấu. \
                 Tiếng mẫu đánh Rê thấp xuống một quãng 8 cho gần, tên nốt vẫn đúng.",
                (
                    vec![written(1, "G4", &["Sol"]), written(2, "D4", &["Rê"]), written(3, "A4", &["La"])],
                    heard("C4 G4 D4 A4"),
                ),
            ),
            section(
                "Đi hết một vòng",
                "Xếp các giọng cách nhau quãng 5 lên một mặt đồng hồ, bắt đầu từ Đô ở trên cùng. \
                 Nửa bên phải, mỗi bước theo chiều kim đồng hồ thêm một dấu thăng; \
                 nửa bên trái, mỗi bước ngược chiều thêm một dấu giáng. \
                 Hai nửa gặp nhau ở dưới cùng: \
                 Fa♯ trưởng và Sol♭ trưởng là cùng những phím đàn ấy, viết bằng hai cách. \
                 Vòng ngoài là giọng trưởng, vòng trong là giọng thứ song song, con số bên cạnh là số dấu. \
                 Tiếng mẫu đi theo chiều kim đồng hồ đủ mười hai bước về lại Đô, có lúc hạ một quãng 8 cho gần.",
                (vec![circle()], heard("C4 G4 D4 A4 E4 B4 F#4 Db4 Ab4 Eb4 Bb4 F4 C4")),
            ),
            section(
                "Giọng gần nhau",
                "Hai giọng đứng cạnh nhau trên vòng chỉ khác nhau một nốt. \
                 Đô trưởng và Sol trưởng chung sáu nốt, chỉ khác Fa và Fa♯. \
                 Vì vậy bản nhạc hay chuyển sang giọng bên cạnh: nghe mới mà vẫn thân thuộc.",
                compared([
                    (C_MAJOR, written(0, C_MAJOR, &["Đô", "Rê", "Mi", "Fa", "Sol", "La", "Si", "Đô"]), "Đô trưởng"),
                    (G_MAJOR, written(1, G_MAJOR, &["Sol", "La", "Si", "Đô", "Rê", "Mi", "Fa♯", "Sol"]), "Sol trưởng"),
                ]),
            ),
        ],
        guide: vec![
            left(
                "Đi theo chiều kim đồng hồ bằng tay trái: Đô, Sol, Rê, La, Mi, Si. \
                 Từ Đô lên Sol, rồi từ Sol xuống Rê thấp hơn: vẫn đến đúng nốt tiếp theo của vòng. \
                 Mỗi cặp dùng ngón 5 và ngón 1, xong một cặp thì dời cả tay lên một phím trắng.",
                "C3=5 G3=1 D3=5 A3=1 E3=5 B3=1/2",
            ),
            right(
                "Đi ngược chiều kim đồng hồ bằng tay phải: Đô, Fa, Si♭, Mi♭, La♭. \
                 Đô xuống Fa bằng ngón 5 và 1, rồi dời tay: Si♭ xuống Mi♭ bằng ngón 5 và 2, La♭ lại là ngón 5. \
                 Vừa đánh vừa đọc tên giọng.",
                "C5=5 F4=1 Bb4=5 Eb4=2 Ab4=5/2",
            ),
            right(
                "Năm nốt đầu của gam Đô trưởng, mỗi ngón một phím. Dừng ở Sol, nốt mở đầu của giọng kế tiếp.",
                "C4=1 D4=2 E4=3 F4=4 G4=5/4",
            ),
            right(
                "Dời ngón cái lên Sol và đánh lại đúng hình ấy: năm nốt đầu của gam Sol trưởng, dừng ở Rê. \
                 Rê lại mở ra giọng tiếp theo.",
                "G4=1 A4=2 B4=3 C5=4 D5=5/4",
            ),
        ],
    }
}

pub fn degrees() -> Lecture {
    Lecture {
        id: "degrees",
        part: SCALES,
        title: "Bậc trong giọng",
        about: "Vai trò của từng nốt trong gam",
        summary: [
            "Âm chủ là bậc I, hạ át là IV, át là V.",
            "Âm dẫn nằm dưới âm chủ một nửa cung.",
            "Khi dịch giai điệu sang giọng trưởng khác, giữ nguyên thứ tự bậc.",
        ],
        sections: vec![
            section(
                "Bảy bậc",
                "Đánh số bảy nốt của gam bằng số La Mã từ I đến VII, mỗi số là một bậc. \
                 Nốt chủ là bậc I, đến quãng 8 lại là bậc I. \
                 Nói bằng bậc thì đúng cho mọi giọng: bậc V của Đô trưởng là Sol, của Sol trưởng là Rê.",
                (vec![written(0, C_MAJOR, &["I", "II", "III", "IV", "V", "VI", "VII", "I"])], heard(C_MAJOR)),
            ),
            section(
                "Ba bậc trụ",
                "Bậc I là nốt chủ, còn gọi là âm chủ, nơi giai điệu nghỉ lại. \
                 Bậc V là âm át, nghe căng và muốn quay về bậc I. \
                 Bậc IV là âm hạ át, đưa giai điệu rời khỏi chỗ nghỉ. \
                 Phần lớn bản nhạc đi quanh ba bậc này.",
                (vec![written(0, "C4 F4 G4 C5", &["I", "IV", "V", "I"])], heard("C4 F4 G4 C5")),
            ),
            section(
                "Âm dẫn",
                "Bậc VII của gam trưởng chỉ cách bậc I nửa cung, nên nghe như bị kéo lên. Nó được gọi là âm dẫn. \
                 Tiếng mẫu dừng lâu ở Si, bạn sẽ thấy tai chờ nghe Đô. \
                 Gam thứ hoà thanh nâng bậc VII chính là để có âm dẫn này.",
                (
                    vec![written(0, "G4 A4 B4 C5", &["V", "VI", "VII", "I"]), piano(&spelled("B4 C5"), Under::Names)],
                    heard("G4 A4 B4/3 C5/2"),
                ),
            ),
            section(
                "Dịch giọng",
                "Giữ nguyên các bậc mà đổi nốt chủ thì giai điệu vẫn là nó, chỉ cao hơn hoặc thấp hơn. \
                 Đây là câu mở đầu của “Twinkle, Twinkle, Little Star”: I I V V VI VI V. \
                 Hình đầu ở Đô trưởng, hình sau ở Sol trưởng. \
                 Ca sĩ cần bài cao hơn thì người đệm dịch giọng theo cách này.",
                {
                    const DEGREES: [&str; 7] = ["I", "I", "V", "V", "VI", "VI", "V"];
                    let (in_c, in_g) = ("C4 C4 G4 G4 A4 A4 G4", "G4 G4 D5 D5 E5 E5 D5");
                    compared([
                        (&format!("{in_c}/2"), written(0, in_c, &DEGREES), "Đô trưởng"),
                        (&format!("{in_g}/2"), written(1, in_g, &DEGREES), "Sol trưởng"),
                    ])
                },
            ),
        ],
        guide: vec![
            left("Tay trái đánh ba bậc trụ của Đô trưởng: I, IV, V rồi về I.", "C3=5 F3=2 G3=1 C3=5"),
            right(
                "Âm dẫn: từ Đô trên lùi xuống Si, dừng lại nghe độ căng, rồi trở về Đô.",
                "C5=5 B4=4/2 C5=5",
            ),
            right(
                "Câu mở đầu của “Twinkle” ở Đô trưởng. \
                 Bàn tay mở rộng hơn mọi khi: ngón 1 ở Đô, ngón 4 ở Sol, ngón 5 ở La. \
                 Vừa đánh vừa đọc số bậc: một, một, năm, năm, sáu, sáu, năm.",
                "C4=1 C4=1 G4=4 G4=4 A4=5 A4=5 G4=4/2",
            ),
            right(
                "Dịch sang Sol trưởng: đặt ngón cái lên Sol, các ngón và các bậc giữ nguyên.",
                "G4=1 G4=1 D5=4 D5=4 E5=5 E5=5 D5=4/2",
            ),
        ],
    }
}
