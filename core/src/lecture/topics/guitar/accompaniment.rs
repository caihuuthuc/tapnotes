//! Chords: their diagrams, changes, strumming, picking, a capo, barres and a Song.

use super::super::super::Lecture;
use super::{ACCOMPANIMENT, Strummed, Written, read, section, strum};

/// Where p, i, m and a pluck a chord.
fn strings(chord: &str) -> [&'static str; 4] {
    match chord {
        "Em" => ["E3@6", "G4@3", "B4@2", "E5@1"],
        "G" => ["G3@6", "G4@3", "B4@2", "G5@1"],
        "Am" => ["A3@5", "A4@3", "C5@2", "E5@1"],
        "C" => ["C4@5", "G4@3", "C5@2", "E5@1"],
        "D" => ["D4@4", "A4@3", "D5@2", "F#5@1"],
        _ => panic!("no picking of {chord}"),
    }
}

/// `pattern` over each chord for a bar of `beats`: what is plucked together, as in `p ima ima`, for as long each.
fn picked(pattern: &str, beats: u32, chords: &[&str]) -> Written {
    let plucks: Vec<&str> = pattern.split(' ').collect();
    let length = beats as f64 / plucks.len() as f64;
    let bar = |chord: &&str| {
        let strings = strings(chord);
        let pluck = |fingers: &&str| {
            let note = |f: char| format!("{}:{f}", strings["pima".find(f).expect("a finger")]);
            format!("{}/{length}", fingers.chars().map(note).collect::<Vec<_>>().join("+"))
        };
        plucks.iter().map(pluck).collect::<Vec<_>>().join(" ")
    };
    // Eight notes fill a staff, and so do two bars of fewer.
    let bars: Vec<String> = chords.iter().map(bar).collect();
    let staves: Vec<String> = bars.chunks(if plucks.len() > 4 { 1 } else { 2 }).map(|b| b.join(" ")).collect();
    let held: Vec<(&str, u32)> = chords.iter().map(|&c| (c, beats)).collect();
    Written::new(&staves.join(" | ")).in_bars_of(beats).holding(&held)
}

/// One stroke down for each chord.
fn once(chords: &[(&str, u32)]) -> Strummed {
    Strummed::new("D-------", chords)
}

fn on_the_beat(chords: &[(&str, u32)]) -> Strummed {
    Strummed::new("D-D-D-D-", chords)
}

pub fn diagrams() -> Lecture {
    Lecture {
        id: "guitar-diagrams",
        part: ACCOMPANIMENT,
        title: "Hình thế bấm và ba hợp âm đầu tiên",
        about: "Đọc hình thế bấm, bấm Em, E và Am",
        summary: [
            "Trong hình thế bấm, dây 6 ở bên trái, dây 1 ở bên phải.",
            "Số trong chấm là ngón tay, ○ là dây buông, × là dây không gảy.",
            "Gảy từng dây để kiểm tra trước khi quạt cả hợp âm.",
        ],
        sections: vec![
            section(
                "Đọc hình thế bấm",
                "Hình thế bấm vẽ cần đàn dựng đứng, nhìn từ phía trước: đầu đàn ở trên, dây 6 ở bên trái, dây 1 ở bên phải. \
                 Chấm là chỗ bấm, số trong chấm là ngón tay trái. \
                 Phía trên, ○ là dây buông vẫn gảy, × là dây không gảy. \
                 Đây là Mi thứ, viết tắt là Em: hai ngón ở ngăn 2, gảy cả sáu dây.",
                once(&[("Em", 4)]).example(),
            ),
            section(
                "Từ Mi thứ sang Mi trưởng",
                "Thêm ngón 1 vào ngăn 1 của dây 3 thì Em thành E, tức Mi trưởng. \
                 Chỉ một nốt cao lên nửa cung mà hợp âm từ trầm lắng thành tươi sáng. \
                 Vì sao như vậy đã có trong bài giảng piano “Hợp âm trưởng và hợp âm thứ”.",
                once(&[("Em", 4), ("E", 4)]).example(),
            ),
            section(
                "La thứ",
                "Giữ nguyên dáng tay của E, dời cả ba ngón sang dây mảnh hơn kế bên là có Am, tức La thứ. \
                 Dây 6 có dấu × nên quạt từ dây 5. \
                 Đầu ngón 3 có thể chạm nhẹ vào dây bên cạnh, miễn các dây được gảy đều kêu rõ.",
                once(&[("E", 4), ("Am", 4)]).example(),
            ),
        ],
        guide: vec![
            strum(
                "Đặt ngón 2 và ngón 3 của Em, rồi dùng ngón cái quạt chậm từ dây 6 xuống dây 1. \
                 Mỗi ô nhịp quạt một lần, để tiếng ngân. \
                 Dây nào rè hay câm thì chỉnh lại ngón, đừng bấm mạnh hơn ngay.",
                once(&[("Em", 8)]),
            ),
            strum(
                "Em rồi E. Ngón 2 và ngón 3 không rời dây, chỉ ngón 1 đặt xuống và nhấc lên.",
                once(&[("Em", 4), ("E", 4), ("Em", 4), ("E", 4)]),
            ),
            strum(
                "E rồi Am. Nhấc ba ngón cùng lúc, giữ nguyên dáng, đặt cả ba xuống cùng lúc. \
                 Với Am, bắt đầu quạt từ dây 5.",
                once(&[("E", 4), ("Am", 4), ("E", 4), ("Am", 4)]),
            ),
            strum(
                "Cả ba hợp âm, mỗi phách một lần quạt xuống. Quạt bằng cổ tay, thả lỏng khuỷu tay.",
                on_the_beat(&[("Am", 4), ("Em", 4), ("E", 4), ("Am", 4)]),
            ),
        ],
    }
}

pub fn changes() -> Lecture {
    Lecture {
        id: "guitar-chord-changes",
        part: ACCOMPANIMENT,
        title: "Hợp âm mở và cách đổi thế",
        about: "C, G, D, Dm, A và các hợp âm bảy",
        summary: [
            "Ngón nào dùng chung cho hai hợp âm thì giữ nguyên.",
            "Đổi thế ở phách cuối để kịp phách 1 của hợp âm mới.",
            "Tay phải không dừng, dù tay trái chưa bấm xong.",
        ],
        sections: vec![
            section(
                "Đô trưởng và Sol trưởng",
                "Với C, ngón 3 bấm nốt gốc Đô ở dây 5 nên quạt từ dây 5. \
                 Với G, nốt gốc Sol ở dây 6 nên quạt cả sáu dây. \
                 Cong các ngón lên để dây buông ở giữa vẫn kêu.",
                once(&[("C", 4), ("G", 4)]).example(),
            ),
            section(
                "Rê trưởng, Rê thứ và La trưởng",
                "D và Dm chỉ quạt bốn dây, từ Rê của dây 4. \
                 A quạt từ dây 5, ba ngón chen nhau trong cùng ngăn 2. \
                 Hãy để ý: từ D sang Dm chỉ nốt ở dây 1 đổi, từ Fa♯ xuống Fa.",
                once(&[("D", 4), ("Dm", 4), ("A", 4)]).example(),
            ),
            section(
                "Giữ ngón chung",
                "Từ C sang Am, ngón 1 và ngón 2 đứng yên, chỉ ngón 3 di chuyển. \
                 Trước mỗi lần đổi, hãy tìm ngón có thể giữ nguyên hoặc trượt theo dây. \
                 Không có ngón chung thì nhấc cả bàn tay thành một khối, đừng đặt từng ngón.",
                once(&[("C", 4), ("Am", 4)]).example(),
            ),
            section(
                "Hợp âm bảy",
                "Hợp âm bảy thêm một nốt vào hợp âm trưởng, nghe như đang muốn đi tiếp. \
                 G7 muốn về C, D7 muốn về G, E7 muốn về Am. \
                 Cách lập các hợp âm này có trong bài giảng piano “Hợp âm bảy”.",
                once(&[("G7", 4), ("C", 4), ("D7", 4), ("G", 4)]).example(),
            ),
        ],
        guide: vec![
            strum(
                "C sang Am: giữ ngón 1 và ngón 2. Quạt bốn phách rồi đổi.",
                on_the_beat(&[("C", 4), ("Am", 4), ("C", 4), ("Am", 4)]),
            ),
            strum(
                "Em sang G: ngón 2 dời từ dây 5 sang dây 6, các ngón khác đặt theo nó.",
                on_the_beat(&[("Em", 4), ("G", 4), ("Em", 4), ("G", 4)]),
            ),
            strum(
                "G sang D: không có ngón chung, nên nhấc tay ở phách 4 và đặt cả ba ngón của D xuống ở phách 1.",
                on_the_beat(&[("G", 4), ("D", 4), ("G", 4), ("D", 4)]),
            ),
            strum(
                "Bốn hợp âm dùng cho rất nhiều bài hát. \
                 Tập ở tốc độ 0,5× trước, chỉ tăng khi cả bốn lần đổi đều kịp phách.",
                on_the_beat(&[("G", 4), ("Em", 4), ("C", 4), ("D", 4)]),
            ),
            strum(
                "Vòng có hợp âm bảy, mỗi hợp âm hai phách ở ô nhịp cuối cùng.",
                on_the_beat(&[("Am", 4), ("Dm", 4), ("G7", 4), ("C", 2), ("E7", 2)]),
            ),
        ],
    }
}

pub fn strumming() -> Lecture {
    Lecture {
        id: "guitar-strumming",
        part: ACCOMPANIMENT,
        title: "Quạt dây",
        about: "Quạt xuống, quạt lên và ba điệu quạt",
        summary: [
            "Tay phải luôn đi xuống ở đầu phách và đi lên ở giữa phách.",
            "Chỗ không gảy thì tay vẫn đi, chỉ không chạm dây.",
            "Quạt lên chỉ cần chạm vài dây mảnh.",
        ],
        sections: vec![
            section(
                "Xuống và lên",
                "Mũi tên xuống là quạt từ dây dày sang dây mảnh, mũi tên lên là quạt ngược lại. \
                 Các số là phách, chữ “và” là giữa phách. \
                 Tay đi xuống ở mỗi số và đi lên ở mỗi chữ “và”, đều như con lắc.",
                Strummed::new("DUDUDUDU", &[("Em", 4)]).example(),
            ),
            section(
                "Bỏ bớt một lần chạm",
                "Điệu quạt hay ở chỗ có lúc không chạm dây. \
                 Ở đây tay vẫn đi lên sau phách 1 và phách 3, nhưng không gảy. \
                 Nhờ tay không dừng nên nhịp không bị vấp.",
                Strummed::new("D-DUD-DU", &[("G", 4)]).example(),
            ),
            section(
                "Đảo phách",
                "Bỏ lần quạt xuống ở phách 3 thì tiếng ở giữa phách 2 ngân qua phách 3. \
                 Đó là đảo phách, điệu quạt quen thuộc nhất của nhạc nhẹ. \
                 Đọc to “xuống, xuống lên, lên xuống lên” trong khi quạt.",
                Strummed::new("D-DU-UDU", &[("G", 4)]).example(),
            ),
            section(
                "Nhịp ba phách",
                "Bài nhịp 3/4 có ba phách trong một ô nhịp: một phách mạnh, hai phách nhẹ. \
                 Quạt phách 1 mạnh hơn và gần các dây dày, hai phách sau nhẹ hơn. \
                 Các loại nhịp có trong bài giảng piano “Nhịp 2/4, 3/4 và 4/4”.",
                Strummed::new("D-D-D-", &[("C", 3), ("G", 3)]).example(),
            ),
        ],
        guide: vec![
            strum(
                "Chỉ một hợp âm Em, lên xuống đều. Mắt nhìn tay phải, vai thả lỏng.",
                Strummed::new("DUDUDUDU", &[("Em", 8)]),
            ),
            strum(
                "Điệu thứ hai với hai hợp âm. Lần quạt lên cuối ô nhịp là lúc tay trái bắt đầu đổi.",
                Strummed::new("D-DUD-DU", &[("G", 4), ("Em", 4), ("G", 4), ("Em", 4)]),
            ),
            strum(
                "Điệu đảo phách. Tập với một hợp âm đến khi không phải đếm nữa, rồi mới đổi hợp âm.",
                Strummed::new("D-DU-UDU", &[("G", 4), ("Em", 4), ("C", 4), ("D", 4)]),
            ),
            strum(
                "Nhịp 3/4: đếm 1, 2, 3 và nhấn vào 1.",
                Strummed::new("D-DUDU", &[("C", 3), ("Am", 3), ("Dm", 3), ("G7", 3)]),
            ),
        ],
    }
}

pub fn picking() -> Lecture {
    Lecture {
        id: "guitar-picking",
        part: ACCOMPANIMENT,
        title: "Rải hợp âm",
        about: "Ngón p, i, m, a và ba kiểu rải",
        summary: [
            "Tay phải: p là cái, i là trỏ, m là giữa, a là áp út.",
            "p lo các dây trầm, i dây 3, m dây 2, a dây 1.",
            "Tay trái giữ nguyên hợp âm để các dây ngân nối vào nhau.",
        ],
        sections: vec![
            section(
                "Tên ngón tay phải",
                "Ngón tay phải có tên bằng chữ để khỏi lẫn với số của tay trái: p là ngón cái, i là trỏ, m là giữa, a là áp út. \
                 Ngón i lo dây 3, m lo dây 2, a lo dây 1. \
                 Ngón p gảy nốt trầm ở dây 4, 5 hoặc 6. \
                 Rải là gảy lần lượt các nốt của hợp âm thay vì quạt một lượt.",
                picked("p i m a", 4, &["Em"]).example(false),
            ),
            section(
                "Nốt trầm đổi theo hợp âm",
                "Ngón p gảy nốt gốc của hợp âm: dây 6 cho Em và G, dây 5 cho Am và C, dây 4 cho D. \
                 Ba ngón còn lại không đổi dây. \
                 Vì vậy khi đổi hợp âm, chỉ cần nghĩ xem ngón p đi đâu.",
                picked("p i m a", 4, &["C", "D"]).example(false),
            ),
            section(
                "Trầm rồi chùm",
                "Kiểu này hợp với nhịp 3/4: p gảy nốt trầm ở phách 1, rồi i, m, a gảy cùng lúc ở phách 2 và phách 3. \
                 Ba ngón khép vào lòng bàn tay như nắm nhẹ, đừng giật dây lên.",
                picked("p ima ima", 3, &["Am", "Em"]).example(false),
            ),
        ],
        guide: vec![
            read(
                "Đặt sẵn bốn ngón tay phải lên bốn dây rồi mới gảy từng ngón. Mỗi phách một nốt.",
                picked("p i m a", 4, &["Em", "Am"]),
            ),
            read(
                "Móc đơn đi lên rồi quay về. Các nốt đều nhau, nốt trầm nhấn hơn một chút.",
                picked("p i m a m i m i", 4, &["C", "Am"]),
            ),
            read(
                "Nhịp 3/4 với nốt trầm và chùm ba nốt. Giữ hợp âm đến hết ô nhịp.",
                picked("p ima ima", 3, &["C", "Am", "D", "G"]),
            ),
            read(
                "Rải sáu nốt trong nhịp 3/4, hợp với các bài chậm. \
                 Nghe thử rồi tập ở tốc độ 0,5×, cho đến khi hai lần đổi hợp âm không bị ngắt.",
                picked("p i m a m i", 3, &["Am", "C", "G", "Em"]),
            ),
        ],
    }
}

pub fn capo() -> Lecture {
    Lecture {
        id: "guitar-capo",
        part: ACCOMPANIMENT,
        title: "Kẹp capo",
        about: "Đổi giọng mà vẫn bấm các thế cũ",
        summary: [
            "Kẹp capo lên một ngăn thì mọi hợp âm cao lên nửa cung.",
            "Đếm ngăn và hình thế bấm bắt đầu từ capo.",
            "Kẹp ngăn 2, bấm G thì nghe là A.",
        ],
        sections: vec![
            section(
                "Capo làm gì",
                "Capo là chiếc kẹp chặn cả sáu dây ở một ngăn, như dời đầu đàn lên chỗ đó. \
                 Kẹp sát thanh kim loại, thẳng hàng, để không dây nào rè. \
                 Kẹp ở ngăn 2 rồi bấm hình G thì nghe là A, vì mọi nốt cao lên hai nửa cung.",
                once(&[("G", 4)]).with_capo(2).example(),
            ),
            section(
                "Vẫn là hợp âm ấy",
                "Đây là A bấm không có capo. \
                 So với ví dụ trước, hai hợp âm cùng tên, chỉ khác cách xếp nốt nên màu tiếng hơi khác. \
                 Vì vậy hai người cùng đệm một bài thường dùng hai thế khác nhau, một người kẹp capo.",
                once(&[("A", 4)]).example(),
            ),
            section(
                "Chọn ngăn để kẹp",
                "Nếu bài hát viết với G, C, D mà giọng của bạn cần cao hơn một cung, kẹp ngăn 2 và bấm y như cũ. \
                 Cao hơn một cung rưỡi thì kẹp ngăn 3. \
                 Muốn thấp hơn thì phải chọn bộ hợp âm khác, vì capo chỉ đưa lên.",
                on_the_beat(&[("G", 4), ("C", 4)]).with_capo(3).example(),
            ),
        ],
        guide: vec![
            strum("Chưa kẹp capo: vòng G, C, D quen thuộc.", on_the_beat(&[("G", 4), ("C", 4), ("D", 4), ("G", 4)])),
            strum(
                "Kẹp ngăn 2, bấm y hệt. Tai nghe thấy A, D, E, còn tay vẫn bấm G, C, D.",
                on_the_beat(&[("G", 4), ("C", 4), ("D", 4), ("G", 4)]).with_capo(2),
            ),
            strum(
                "Kẹp ngăn 4 với điệu đảo phách. Các ngăn ở trên cao hẹp hơn, nên các ngón phải khép lại.",
                Strummed::new("D-DU-UDU", &[("G", 4), ("Em", 4), ("C", 4), ("D", 4)]).with_capo(4),
            ),
        ],
    }
}

pub fn barre() -> Lecture {
    Lecture {
        id: "guitar-barre",
        part: ACCOMPANIMENT,
        title: "Hợp âm chặn",
        about: "F, Bm, B♭ và cách dời một thế bấm dọc cần đàn",
        summary: [
            "Chặn là một ngón bấm nhiều dây cùng một ngăn.",
            "Dạng E có nốt gốc ở dây 6, dạng A có nốt gốc ở dây 5.",
            "Dời cả thế lên một ngăn thì hợp âm cao lên nửa cung.",
        ],
        sections: vec![
            section(
                "Fa bốn dây",
                "Bắt đầu với F chỉ gảy bốn dây mảnh. \
                 Ngón 1 nằm ngang, chặn dây 1 và dây 2 ở ngăn 1, hai ngón kia giữ dáng của C nhưng sang dây mảnh hơn kế bên. \
                 Hơi nghiêng ngón 1 về phía đầu đàn, vì cạnh ngón cứng hơn bụng ngón.",
                once(&[("F (4 dây)", 4)]).example(),
            ),
            section(
                "Dạng E: F, Fm, G",
                "Bấm hình E bằng ngón 2, 3, 4, dời lên một ngăn, rồi ngón 1 chặn cả sáu dây thay cho đầu đàn: đó là F. \
                 Nhấc ngón 2 lên thì thành Fm. \
                 Dời cả bàn tay đến ngăn 3 thì thành G, đến ngăn 5 thì thành A. \
                 Nốt gốc ở dây 6 cho biết tên hợp âm.",
                once(&[("F", 4), ("Fm", 4), ("G (chặn)", 4), ("A (chặn)", 4)]).example(),
            ),
            section(
                "Dạng A: B♭, Bm, C",
                "Làm như vậy với hình A thì nốt gốc nằm ở dây 5: ngăn 1 là B♭, ngăn 3 là C. \
                 Từ hình Am, dời đến ngăn 2 thì có Bm. \
                 Quạt từ dây 5, đầu ngón 1 chạm nhẹ dây 6 để nó câm.",
                once(&[("Bb", 4), ("Bm", 4), ("C (chặn)", 4)]).example(),
            ),
        ],
        guide: vec![
            strum(
                "Từ C sang F bốn dây: ngón 1 đang ở dây 2, chỉ cần ngả xuống để chặn thêm dây 1.",
                on_the_beat(&[("C", 4), ("F (4 dây)", 4), ("C", 4), ("F (4 dây)", 4)]),
            ),
            strum(
                "F đủ sáu dây. Kéo nhẹ khuỷu tay về phía sau để lấy lực, đừng siết ngón cái. \
                 Mỏi thì nghỉ: vài phút mỗi ngày tốt hơn cố một lần.",
                once(&[("F", 4), ("C", 4), ("F", 4), ("G", 4)]),
            ),
            strum(
                "Vòng có Bm: ngón 1 chặn ngăn 2 trước, ba ngón kia đặt theo.",
                on_the_beat(&[("G", 4), ("D", 4), ("Bm", 4), ("A", 4)]),
            ),
            strum(
                "Chỉ một dáng tay dạng E, dời từ ngăn 1 lên ngăn 3 và ngăn 5. \
                 Khi dời thì nới lực nhưng ngón không rời dây.",
                on_the_beat(&[("F", 4), ("G (chặn)", 4), ("A (chặn)", 4), ("G (chặn)", 4)]),
            ),
            strum(
                "F, B♭ và C là ba hợp âm chính của giọng Fa trưởng.",
                on_the_beat(&[("F", 4), ("Bb", 4), ("C (chặn)", 4), ("F", 4)]),
            ),
        ],
    }
}

/// The first two lines of Twinkle Twinkle Little Star in G major, the middle two, and their chords.
const TUNE: &str = "G4 G4 D5 D5 E5 E5 D5/2 | C5 C5 B4 B4 A4 A4 G4/2";
const TUNE_CHORDS: [(&str, u32); 7] = [("G", 4), ("C", 2), ("G", 2), ("C", 2), ("G", 2), ("D", 2), ("G", 2)];
const MIDDLE: &str = "D5 D5 C5 C5 B4 B4 A4/2 | D5 D5 C5 C5 B4 B4 A4/2";
const MIDDLE_CHORDS: [(&str, u32); 8] =
    [("G", 2), ("C", 2), ("G", 2), ("D", 2), ("G", 2), ("C", 2), ("G", 2), ("D", 2)];

pub fn song() -> Lecture {
    Lecture {
        id: "guitar-accompany",
        part: ACCOMPANIMENT,
        title: "Đệm một bài hát",
        about: "Twinkle Twinkle Little Star với G, C và D",
        summary: [
            "Chữ trên khuông cho biết hợp âm và lúc đổi.",
            "Nghe giai điệu trong đầu trước, rồi mới quạt.",
            "Lỡ một hợp âm thì bỏ qua, vào lại ở phách 1 kế tiếp.",
        ],
        sections: vec![
            section(
                "Khuông có tên hợp âm",
                "Bản nhạc để đệm hát ghi giai điệu trên khuông và tên hợp âm phía trên. \
                 Hợp âm giữ cho đến khi gặp tên mới. \
                 Ở đây tiếng piano đi giai điệu, guitar chỉ quạt mỗi phách một lần.",
                on_the_beat(&TUNE_CHORDS).to(1, TUNE).example(),
            ),
            section(
                "Vì sao là G, C và D",
                "Bài này ở giọng Sol trưởng, ba hợp âm chính của giọng là G, C và D. \
                 Nốt của giai điệu ở phách mạnh thường nằm trong hợp âm: Đô và Mi có trong C, Si và Rê có trong G. \
                 Vai trò của ba hợp âm này có trong bài giảng piano “Chức năng hoà âm và kết”.",
                once(&[("G", 4), ("C", 4), ("D", 4), ("G", 4)]).example(),
            ),
        ],
        guide: vec![
            strum(
                "Hai câu đầu. Từ ô nhịp 2, hợp âm đổi sau mỗi hai phách, nên hãy xem trước hợp âm kế tiếp. \
                 Hát theo thì càng tốt.",
                on_the_beat(&TUNE_CHORDS).to(1, TUNE),
            ),
            strum(
                "Đoạn giữa: hai câu giống nhau, mỗi câu kết ở D và chờ quay về G.",
                on_the_beat(&MIDDLE_CHORDS).to(1, MIDDLE),
            ),
            strum(
                "Cả bài, quạt xuống lên. Nếu chưa kịp, chỉ quạt ở phách 1 và phách 3.",
                Strummed::new("D-DUD-DU", &[&TUNE_CHORDS[..], &MIDDLE_CHORDS, &TUNE_CHORDS].concat())
                    .to(1, &[TUNE, MIDDLE, TUNE].join(" | ")),
            ),
        ],
    }
}
