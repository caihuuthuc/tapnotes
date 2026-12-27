//! The Lectures on what a real score says besides its notes, and on how it is built.

use super::super::{FINGERS_Y, Lecture, PianoPassage, Sound};
use super::{Shown, Hand, SCORES, compared, heard, heard_chords, keyboards, left, music, piano, right, section, spelled, strikes, then, written};
use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::Pitch;
use crate::notation::step_offset;
use crate::view::{Drawing, Shape, Under, dot, fill, line, offset_y, stroke};

const QUARTER: u32 = TICKS_PER_QUARTER;

/// Notes on the treble staff in 4/4, spelled as `C4 D4/2` with their beats, to write marks at.
struct Marked {
    drawing: Drawing,
    /// Where each note stands.
    at: Vec<(f64, f64)>,
}

impl Marked {
    fn new(notes: &str) -> Marked {
        let with_finger = |n: &str| match n.split_once('/') {
            Some((pitch, beats)) => format!("{pitch}=1/{beats} "),
            None => format!("{n}=1 "),
        };
        let strikes = strikes(&notes.split_whitespace().map(with_finger).collect::<String>());
        let y = |p: Pitch| offset_y(step_offset(Hand::Right, p.diatonic()));
        let ys: Vec<f64> = strikes.iter().map(|s| y(s.notes[0].0)).collect();
        let mut drawing = PianoPassage::new("", Hand::Right, strikes).staff();
        // The fingers tell where the notes are, and are not shown.
        let finger = |s: &Shape| match s {
            Shape::Text { x, y, text, .. } if *y == FINGERS_Y => Some((*x, text != "Ngón")),
            _ => None,
        };
        let xs: Vec<f64> = drawing.shapes.iter().filter_map(finger).filter(|f| f.1).map(|f| f.0).collect();
        drawing.shapes.retain(|s| finger(s).is_none());
        Marked { drawing, at: xs.into_iter().zip(ys).collect() }
    }

    fn with(mut self, shapes: impl IntoIterator<Item = Shape>) -> Marked {
        self.drawing.shapes.extend(shapes);
        self
    }

    /// Words at the height `y`, each under or over a note.
    fn words(self, y: f64, size: f64, words: &[(usize, &str)]) -> Marked {
        let word = |&(i, text): &(usize, &str)| Shape::Text { x: self.at[i].0, y, size, text: text.into() };
        let words: Vec<Shape> = words.iter().map(word).collect();
        self.with(words)
    }

    /// Below the heads of the notes from one to another, which have their stems up.
    fn slur(self, from: usize, to: usize) -> Marked {
        let ((x1, y1), (x2, y2)) = (self.at[from], self.at[to]);
        let (dx, dy) = (x2 - x1, y2 - y1);
        let d = format!("M0,0Q{},{} {dx},{dy}", dx / 2.0, y1.max(y2) - y1 + 14.0);
        self.with([stroke(&d, x1, y1 + 8.0, 1.4)])
    }

    /// Opens or closes from one note to another, below the staff.
    fn hairpin(self, from: usize, to: usize, opens: bool) -> Marked {
        let (x1, x2) = (self.at[from].0, self.at[to].0);
        let (point, wide) = if opens { (x1, x2) } else { (x2, x1) };
        self.with([-4.0, 4.0].map(|dy| line(point, 104.0, wide, 104.0 + dy, 1.2)))
    }
}

/// Notes that all last as long, and how much of it they sound.
fn even(notes: &str, step: u32, sounding: u32) -> Sound {
    Sound::timed(&spelled(notes).into_iter().map(|p| (p, sounding, step)).collect::<Vec<_>>())
}

fn dynamics() -> Shown {
    let marked = Marked::new("C4 D4 E4 F4 G4 F4 E4 D4 C4/4")
        .words(108.0, 14.0, &[(0, "p"), (4, "f"), (8, "p")])
        .hairpin(1, 3, true)
        .hairpin(5, 7, false);
    let sound = even("C4 D4 E4 F4 G4 F4 E4 D4", QUARTER, QUARTER).then(even("C4", 4 * QUARTER, 4 * QUARTER));
    (vec![marked.drawing], Some(sound.with_loudness(&[(0, 0.15), (4 * QUARTER, 1.0), (8 * QUARTER, 0.15)])))
}

fn tempo() -> Shown {
    const TUNE: &str = "C4 E4 G4 E4";
    let marked = |word| Marked::new("C4 E4 G4 E4").words(10.0, 12.0, &[(0, word)]).drawing;
    let sound = even(TUNE, 3 * QUARTER / 2, 3 * QUARTER / 2).then(even(TUNE, QUARTER / 2, QUARTER / 2));
    (vec![marked("Largo"), marked("Allegro")], Some(sound))
}

fn articulation() -> Shown {
    const TUNE: &str = "C4 D4 E4 F4";
    let slurred = Marked::new(TUNE).slur(0, 3);
    let short = Marked::new(TUNE);
    let dots: Vec<Shape> = short.at.iter().map(|&(x, y)| dot(x, y + 11.0, 1.8)).collect();
    let short = short.with(dots);
    let strong = Marked::new(TUNE);
    let accent = |&(x, y): &(f64, f64)| [-3.0, 3.0].map(|dy| line(x + 6.0, y + 12.0, x - 6.0, y + 12.0 + dy, 1.2));
    let accents: Vec<Shape> = strong.at.iter().step_by(2).flat_map(accent).collect();
    let strong = strong.with(accents);
    let sound = even(TUNE, QUARTER, QUARTER).then(even(TUNE, QUARTER, QUARTER / 4));
    let sound = sound.then(even(TUNE, QUARTER, QUARTER)).with_loudness(&[
        (0, 0.6), (8 * QUARTER - 1, 0.6), (8 * QUARTER, 1.0), (9 * QUARTER, 0.4),
        (10 * QUARTER - 1, 0.4), (10 * QUARTER, 1.0), (11 * QUARTER, 0.4),
    ]);
    (vec![slurred.drawing, short.drawing, strong.drawing], Some(sound))
}

fn ornaments() -> Shown {
    let trill = Marked::new("E4/2 C4/2").words(24.0, 13.0, &[(0, "tr")]);
    let mordent = Marked::new("E4/2 C4/2");
    let zigzag = stroke("M-9,3L-5,-2L-1,3L3,-2L7,3L10,-1", mordent.at[0].0, 20.0, 1.6);
    let mordent = mordent.with([zigzag]);
    let grace = Marked::new("E4/2 C4/2");
    // A small eighth note, crossed out, on D before the E.
    let (x, y) = (grace.at[0].0 - 14.0, offset_y(-1));
    let small = [
        dot(x, y, 3.0),
        line(x + 2.6, y, x + 2.6, y - 20.0, 1.0),
        line(x + 2.6, y - 20.0, x + 8.0, y - 14.0, 1.2),
        line(x - 2.0, y - 9.0, x + 8.0, y - 16.0, 1.0),
    ];
    let grace = grace.with(small);
    let quick = |notes: &str, step: u32, last: u32| {
        let mut notes: Vec<_> = spelled(notes).into_iter().map(|p| (p, step, step)).collect();
        let end = notes.len() - 1;
        (notes[end].1, notes[end].2) = (last, last);
        Sound::timed(&notes)
    };
    let close = || even("C4", 3 * QUARTER, 2 * QUARTER);
    let sound = quick("E4 F4 E4 F4 E4 F4 E4 F4 E4", 2, 8).then(close());
    let sound = sound.then(quick("E4 F4 E4", 2, 20)).then(close());
    let sound = sound.then(quick("D4 E4", 2, 22)).then(close());
    (vec![trill.drawing, mordent.drawing, grace.drawing], Some(sound))
}

fn repeats() -> Shown {
    let marked = Marked::new("C4 D4 E4 C4 E4/2 D4/2 D4/2 C4/2");
    let x = |i: usize| marked.at[i].0;
    let (first, end) = ((x(3) + x(4)) / 2.0, x(7) + 18.0);
    let second = (x(5) + x(6)) / 2.0;
    let bracket = |from: f64, to: f64, number: &str| {
        let text = Shape::Text { x: from + 8.0, y: 20.0, size: 11.0, text: number.into() };
        [line(from, 10.0, to, 10.0, 1.0), line(from, 10.0, from, 22.0, 1.0), text]
    };
    let thick = |x: f64| fill(format!("M0,0h3V{}h-3Z", offset_y(0) - offset_y(8)), x, offset_y(8));
    let mut shapes = vec![thick(second + 2.0), thick(end), line(end - 3.0, offset_y(8), end - 3.0, offset_y(0), 1.0)];
    shapes.extend([3, 5].map(|o| dot(second - 5.0, offset_y(o), 1.8)));
    shapes.extend(bracket(first + 2.0, second - 2.0, "1"));
    shapes.extend(bracket(second + 4.0, end, "2"));
    let mut drawing = marked.with(shapes).drawing;
    drawing.width = drawing.width.max(end + 7.0);
    let bar = || even("C4 D4 E4 C4", QUARTER, QUARTER);
    let half = |notes| even(notes, 2 * QUARTER, 2 * QUARTER);
    (vec![drawing], Some(bar().then(half("E4 D4")).then(bar()).then(half("D4 C4"))))
}

/// Four bars with the way back to the first, and the two signs to go to.
fn da_capo() -> Shown {
    let marked = Marked::new("C4 E4 G4 E4 C4/4 D4 F4 A4 F4 G4/4").words(12.0, 12.0, &[(4, "Fine"), (9, "D.C.")]);
    // An S with a stroke through it and a dot on either side; a ring with a cross.
    let signs = [
        stroke("M7,-9C3,-14 -7,-12 -6,-6C-5,0 6,0 7,6C8,12 -3,14 -7,9", 30.0, 24.0, 2.0),
        stroke("M8,-13L-8,13", 30.0, 24.0, 1.4),
        dot(21.0, 27.0, 1.8),
        dot(39.0, 21.0, 1.8),
        stroke("M-7,0a7,9 0 1,1 14,0a7,9 0 1,1 -14,0Z", 90.0, 24.0, 2.0),
        stroke("M0,-14V14M-12,0H12", 90.0, 24.0, 1.4),
        Shape::Text { x: 30.0, y: 56.0, size: 11.0, text: "Segno".into() },
        Shape::Text { x: 90.0, y: 56.0, size: 11.0, text: "Coda".into() },
    ];
    let signs = Drawing { shapes: signs.into(), width: 120.0, height: 62.0 };
    (vec![marked.drawing, signs], heard("C4 E4 G4 E4 C4/4 D4 F4 A4 F4 G4/4 C4 E4 G4 E4 C4/4"))
}

fn pedal() -> Shown {
    let marked = Marked::new("C4 E4 G4 E4 C4/4").words(110.0, 11.0, &[(0, "Ped"), (4, "✱")]);
    let (x, _) = marked.at[4];
    let fermata = [stroke("M-9,0C-8,-13 8,-13 9,0", x, 22.0, 1.6), dot(x, 19.0, 1.8)];
    let notes: Vec<(Pitch, u32, u32)> = (0..)
        .zip(spelled("C4 E4 G4 E4 C4"))
        // Under the pedal every note sounds until it is let go.
        .map(|(i, p)| if i < 4 { (p, (4 - i) * QUARTER, QUARTER) } else { (p, 6 * QUARTER, 6 * QUARTER) })
        .collect();
    (vec![marked.with(fermata).drawing], Some(Sound::timed(&notes)))
}

pub fn expression() -> Lecture {
    Lecture {
        id: "expression",
        part: SCORES,
        title: "Sắc thái, tốc độ và các dấu trình diễn",
        about: "To nhỏ, nhanh chậm, luyến, nảy, nhắc lại",
        summary: [
            "Sắc thái chỉ độ to nhỏ, tốc độ chỉ nhịp đi nhanh hay chậm.",
            "Nghe sự khác biệt giữa luyến, nảy và nhấn.",
            "Trước khi chơi, tìm dấu nhắc lại và đoạn kết.",
        ],
        sections: vec![
            section(
                "To và nhỏ",
                "Chữ p (piano) là nhỏ, f (forte) là to; pp và ff là rất nhỏ và rất to. \
                 Ở giữa có mp là hơi nhỏ và mf là hơi to. \
                 Hình kẹp mở dần là to dần (crescendo), khép dần là nhỏ dần (diminuendo).",
                dynamics(),
            ),
            section(
                "Tốc độ",
                "Chữ ghi trên đầu khuông cho biết nhanh hay chậm. \
                 Từ chậm đến nhanh: Largo, Adagio, Andante, Moderato, Allegro, Presto. \
                 Có bản ghi thẳng số phách mỗi phút, ví dụ 120. \
                 Chữ rit nghĩa là chậm dần, a tempo là trở lại tốc độ cũ. \
                 Bạn sẽ nghe cùng bốn nốt, lần đầu Largo, lần sau Allegro.",
                tempo(),
            ),
            section(
                "Luyến, nảy, nhấn",
                "Dấu luyến là đường cong ôm nhiều nốt: đánh liền tiếng, nốt sau xuống rồi nốt trước mới nhấc. \
                 Dấu chấm dưới hoặc trên nốt là nảy (staccato): đánh ngắn, nhấc tay ngay. \
                 Dấu > là nhấn: đánh nốt đó mạnh hơn. \
                 Nghe ba lần cùng bốn nốt. Lần đầu đánh luyến, lần hai đánh nảy, lần ba nhấn nốt đầu và nốt thứ ba.",
                articulation(),
            ),
            section(
                "Nốt hoa mỹ",
                "Chữ tr là láy rền: đánh luân phiên thật nhanh nốt chính và nốt ngay trên nó. \
                 Dấu răng cưa là láy một lần: nốt chính, nốt trên, rồi lại nốt chính. \
                 Nốt nhỏ có gạch chéo là nốt dựa ngắn, lướt thật nhanh vào nốt chính. \
                 Bạn sẽ nghe lần lượt ba kiểu.",
                ornaments(),
            ),
            section(
                "Nhắc lại",
                "Vạch đậm có hai chấm nghĩa là quay lại chơi lần nữa. \
                 Lần đầu đi qua ô có số 1, lần sau bỏ ô ấy và nhảy sang ô có số 2.",
                repeats(),
            ),
            section(
                "Quay về đầu bài, quay về dấu",
                "D.C. (Da Capo) là quay về đầu bài, D.S. (Dal Segno) là quay về dấu Segno. \
                 Ở lần chơi lại, gặp chữ Fine thì dừng hẳn. \
                 Có bản ghi To Coda: ở lần chơi lại, đến đó thì nhảy thẳng tới đoạn kết có dấu Coda. \
                 Ở đây chơi hết bốn ô, gặp D.C. thì quay về đầu, rồi dừng ở Fine sau ô thứ hai.",
                da_capo(),
            ),
            section(
                "Pedal và dấu ngân tự do",
                "Chữ Ped là đạp pedal bên phải, dấu hoa thị là nhả ra. \
                 Khi đạp, nốt vẫn ngân dù đã nhấc tay, nên hãy nhả và đạp lại mỗi khi đổi hợp âm. \
                 Hình vòm có dấu chấm (fermata) cho phép giữ nốt lâu hơn, tuỳ người chơi.",
                pedal(),
            ),
        ],
        guide: vec![
            right(
                "Đánh luyến năm nốt: chỉ nhấc ngón cũ khi ngón mới đã xuống, đừng để hở tiếng. \
                 Trong phần tập này nút Nghe thử phát các nốt đều nhau, phần sắc thái là của bạn.",
                "C4=1 D4=2 E4=3 F4=4 G4=5/4",
            ),
            right(
                "Đánh nảy: chạm phím rồi bật tay lên ngay, cổ tay thả lỏng. Vẫn đếm đủ phách.",
                "G4=5 E4=3 C4=1 E4=3 G4=5 E4=3 C4=1 r",
            ),
            right(
                "To dần rồi nhỏ dần: bắt đầu thật nhẹ ở Đô, to nhất ở Sol, rồi nhẹ dần về Đô.",
                "C4=1 D4=2 E4=3 F4=4 G4=5 F4=4 E4=3 D4=2 C4=1/4",
            ),
            right(
                "Tập láy rền: ngón 2 và ngón 3 luân phiên bằng móc đơn. Đều trước, nhanh sau.",
                "E4=2/.5 F4=3/.5 E4=2/.5 F4=3/.5 E4=2/.5 F4=3/.5 E4=2/.5 F4=3/.5 E4=2/4",
            ),
            left(
                "Dùng pedal: đánh Đô, đạp pedal ngay sau đó, rồi mới sang Sol. \
                 Đô và Sol ngân chung một lần đạp. \
                 Đúng lúc đánh Fa thì nhả pedal, rồi đạp lại ngay khi còn giữ Fa, để tiếng cũ không lẫn vào.",
                "C3=5/2 G3=1/2 F3=2/2 C4=1/2",
            ),
        ],
    }
}

/// The twelve bars of a blues in C, four in a row.
fn twelve_bars() -> Drawing {
    const BARS: [[&str; 4]; 3] = [["C7"; 4], ["F7", "F7", "C7", "C7"], ["G7", "F7", "C7", "C7"]];
    const WIDTH: f64 = 52.0;
    const HEIGHT: f64 = 32.0;
    let mut shapes = Vec::new();
    for (row, bars) in (0..).zip(BARS) {
        let y = 4.0 + row as f64 * HEIGHT;
        let edge = |i: u32| line(4.0 + i as f64 * WIDTH, y + 4.0, 4.0 + i as f64 * WIDTH, y + HEIGHT - 4.0, 1.0);
        shapes.extend((0..=4).map(edge));
        for (i, chord) in (0..).zip(bars) {
            shapes.push(Shape::Text { x: 4.0 + (i as f64 + 0.5) * WIDTH, y: y + 21.0, size: 14.0, text: chord.into() });
        }
    }
    Drawing { shapes, width: 4.0 * WIDTH + 8.0, height: 3.0 * HEIGHT + 8.0 }
}

pub fn form() -> Lecture {
    const PENTATONIC: &str = "C4 D4 E4 G4 A4 C5";
    const BLUES: &str = "C4 Eb4 F4 F#4 G4 Bb4 C5";
    const DORIAN: &str = "D4 E4 F4 G4 A4 B4 C5 D5";
    const MIXOLYDIAN: &str = "G4 A4 B4 C5 D5 E5 F5 G5";
    let scale = |notes: &str, names: &[&str]| {
        (vec![written(0, notes, names), piano(&spelled(notes), Under::Names)], heard(notes))
    };
    // Heard one after the other, each drawn on its own.
    let in_turn = |scores: &[&str]| scores.iter().map(|s| music(s)).reduce(then).expect("some music");
    Lecture {
        id: "form",
        part: SCORES,
        title: "Câu nhạc, hình thức, ngũ cung, blues và điệu thức",
        about: "Bản nhạc được ghép thế nào, và những gam khác",
        summary: [
            "Nghe chỗ nghỉ để nhận ra câu nhạc, nghe ý lặp lại để nhận ra hình thức.",
            "Bỏ IV và VII của gam trưởng để có ngũ cung trưởng.",
            "Cùng các phím trắng, đổi âm chủ có thể tạo màu sắc điệu thức khác.",
        ],
        sections: vec![
            section(
                "Câu hỏi và câu đáp",
                "Nhạc cũng có câu như lời nói, thường dài bốn hoặc tám ô nhịp. \
                 Câu đầu dừng ở nốt căng, ở đây là Rê, nghe như câu hỏi. \
                 Câu sau mở đầu khác đi rồi về nốt chủ Đô, nghe như câu trả lời. \
                 Ví dụ ở đây rút gọn, mỗi câu hai ô.",
                in_turn(&["1/C4 2/E4 3/G4 4/E4 | 1/D4", "1/D4 2/F4 3/E4 4/D4 | 1/C4"]),
            ),
            section(
                "Hình thức",
                "Người ta gọi mỗi đoạn bằng một chữ cái, đoạn trở lại thì dùng lại chữ cũ. \
                 A B A là một ý, một ý khác, rồi ý đầu quay về, như ba hình ở đây. \
                 Bài hát phổ thông thường là phiên khúc rồi điệp khúc, lặp vài lần, thêm một đoạn chuyển trước khi kết. \
                 Rondo là A B A C A, đoạn A cứ quay lại.",
                in_turn(&["1/C4 2/E4 3/G4", "1/A4 2/F4 3/D4", "1/C4 2/E4 3/G4"]),
            ),
            section(
                "Ngũ cung",
                "Gam ngũ cung là gam có năm nốt. \
                 Dân ca nhiều nơi dùng gam như vậy, trong đó có Việt Nam, với nhiều dạng khác nhau. \
                 Dạng hay gặp nhất là ngũ cung trưởng: gam trưởng bỏ bậc IV và bậc VII. \
                 Các bước đều rộng ít nhất một cung, thuận tiện để bắt đầu ứng tác. \
                 Cùng năm nốt ấy mà lấy La làm chủ thì thành ngũ cung thứ.",
                scale(PENTATONIC, &["Đô", "Rê", "Mi", "Sol", "La", "Đô"]),
            ),
            section(
                "Gam blues",
                "Ngũ cung thứ bắt đầu từ Đô là Đô, Mi♭, Fa, Sol, Si♭. \
                 Thêm một nốt nằm giữa bậc IV và bậc V, ở đây là Fa♯, là có gam blues. \
                 Nốt thêm ấy, cũng viết là Sol♭, là một nốt blue: lướt qua nó chứ đừng dừng lại lâu.",
                scale(BLUES, &["Đô", "Mi♭", "Fa", "Fa♯", "Sol", "Si♭", "Đô"]),
            ),
            section(
                "Blues mười hai ô",
                "Phần lớn bản blues đi theo một vòng mười hai ô nhịp, chỉ với I, IV và V. \
                 Khác với giọng trưởng thường, blues dùng hợp âm bảy át cho cả ba bậc: C7, F7 và G7. \
                 Mỗi ô ở đây là một ô nhịp, đọc từng hàng từ trái sang phải, hết thì quay lại từ đầu. \
                 Tiếng mẫu đánh mỗi ô một hợp âm ngắn; C7 và G7 bỏ nốt 5, F7 ở thể đảo cho gọn tay.",
                {
                    let (c, f, g) = (("C4+E4+Bb4", "C7"), ("C4+Eb4+F4+A4", "F7"), ("B3+F4+G4", "G7"));
                    let bars = [c, c, c, c, f, f, c, c, g, f, c, c];
                    let mut drawings = keyboards(&bars);
                    drawings.insert(0, twelve_bars());
                    (drawings, heard_chords(bars.map(|c| c.0)))
                },
            ),
            section(
                "Điệu thức",
                "Giữ nguyên bảy phím trắng mà đổi nốt chủ thì được bảy điệu thức. \
                 Từ Đô là Ionian, tức gam trưởng; từ La là Aeolian, tức gam thứ tự nhiên. \
                 Từ Rê là Dorian, thứ nhưng sáng hơn; từ Sol là Mixolydian, trưởng với bậc VII thấp. \
                 Từ Mi là Phrygian, từ Fa là Lydian, từ Si là Locrian. \
                 Ở đây là Dorian rồi Mixolydian.",
                compared([
                    (DORIAN, written(0, DORIAN, &["Rê", "Mi", "Fa", "Sol", "La", "Si", "Đô", "Rê"]), "Rê Dorian"),
                    (MIXOLYDIAN, written(0, MIXOLYDIAN, &["Sol", "La", "Si", "Đô", "Rê", "Mi", "Fa", "Sol"]), "Sol Mixolydian"),
                ]),
            ),
        ],
        guide: vec![
            right(
                "Câu hỏi và câu đáp: hơi dừng lại ở Rê như chờ trả lời, rồi đánh câu sau và nghỉ hẳn ở Đô.",
                "C4=1 E4=3 G4=5 E4=3 D4=2/4 D4=2 F4=4 E4=3 D4=2 C4=1/4",
            ),
            right(
                "Ngũ cung trưởng từ Đô: 1, 2, 3 rồi luồn ngón cái sang Sol. \
                 Thử đổi thứ tự các nốt. Nếu có đệm, hãy nghe xem nốt nào hợp với hợp âm đang vang.",
                "C4=1 D4=2 E4=3 G4=1 A4=2 C5=4",
            ),
            right(
                "Gam blues từ Đô: ngón 1, 2, 3, 4 rồi luồn ngón cái sang Sol. Ngón 4 lướt nhanh qua phím đen Fa♯.",
                "C4=1 Eb4=2 F4=3 F#4=4 G4=1 Bb4=2 C5=3",
            ),
            left(
                "Tay trái đệm blues: ngón 5 ở yên trên Đô và đánh lại mỗi phách, ngón 2 đánh Sol rồi ngón 1 đánh La. \
                 Hình này vừa một ô, lặp lại cho mỗi ô C7.",
                "C3+G3=52 C3+G3=52 C3+A3=51 C3+A3=51",
            ),
            right(
                "Điệu Dorian trên phím trắng, từ Rê đến Rê: 1, 2, 3 rồi luồn ngón cái sang Sol.",
                "D4=1 E4=2 F4=3 G4=1 A4=2 B4=3 C5=4 D5=5",
            ),
        ],
    }
}
