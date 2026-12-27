//! Tab, the neck up to fret 12, and a melody and its bass on one guitar.

use super::super::super::Lecture;
use super::{SOLO, Written, named, plain, read, section};

pub fn tab() -> Lecture {
    Lecture {
        id: "guitar-tab",
        part: SOLO,
        title: "Đọc tab",
        about: "Sáu đường là sáu dây, số là ngăn",
        summary: [
            "Đường trên cùng của tab là dây 1, dưới cùng là dây 6.",
            "Số trong tab là ngăn, không phải ngón tay.",
            "Tab cho biết chỗ bấm, khuông cho biết nốt và độ dài.",
        ],
        sections: vec![
            section(
                "Sáu đường, sáu dây",
                "Tab vẽ sáu đường cho sáu dây, dây 1 ở trên cùng, dây 6 ở dưới cùng. \
                 Số nằm trên đường nào thì gảy dây ấy, và số ấy là ngăn phải bấm. \
                 Số 0 là dây buông. \
                 Tab được đặt ngay dưới khuông, mỗi số thẳng với nốt của nó.",
                named("E3@6 A3@5 D4@4 G4@3 B4@2 E5@1").example(true),
            ),
            section(
                "Hai số chồng lên nhau",
                "Các số thẳng cột thì gảy cùng lúc. Đây là C bấm từng nốt, rồi gảy cả năm dây và kết ở Đô. \
                 Tab ghi được cả thế bấm: 3, 2, 0, 1, 0 từ dây 5 đến dây 1.",
                Written::new("C4@5 E4@4 G4@3 C5@2 C4@5+E4@4+G4@3+C5@2+E5@1/3 C4@5").example(true),
            ),
            section(
                "Tab thiếu gì",
                "Tab không cho biết tên nốt, và nếu đứng một mình cũng không cho biết nốt dài bao lâu. \
                 Khuông có đủ hai điều đó, nhưng không cho biết bấm ở dây nào. \
                 Vì vậy hai cách viết đi cùng nhau: đọc khuông trước, nhìn tab khi không chắc chỗ bấm.",
                named("G4@3/2 G4@4=4/2").example(true),
            ),
        ],
        guide: vec![
            read(
                "Đọc tab trước: nhìn đường để biết dây, nhìn số để biết ngăn. Rồi nhìn lên khuông để gọi tên nốt.",
                Written::new("E5@1 G5@1 C5@2 D5@2 G4@3 A4@3 G4@3/2").with_tab(),
            ),
            read(
                "Hai dây cùng lúc: ngón cái gảy dây trầm, ngón trỏ gảy dây cao.",
                Written::new("C4@5+C5@2/2 A3@5+C5@2/2 G3@6+B4@2/2 C4@5+C5@2/2").with_tab(),
            ),
            read(
                "Nốt đen và móc đơn. Tab giống nhau, chỉ khuông cho biết chỗ nào nhanh.",
                Written::new("C5@2 C5@2/.5 D5@2/.5 E5@1 E5@1 | F5@1/.5 E5@1/.5 D5@2 C5@2/2").with_tab(),
            ),
        ],
    }
}

pub fn fifth_position() -> Lecture {
    Lecture {
        id: "guitar-fifth-position",
        part: SOLO,
        title: "Thế năm",
        about: "Bàn tay ở ngăn 5 và các nốt cao hơn Sol",
        summary: [
            "Số của thế là ngăn mà ngón 1 đứng.",
            "Một nốt có nhiều chỗ bấm, chọn chỗ gần bàn tay nhất.",
            "Ở thế năm, dây 1 cho La, Si và Đô cao.",
        ],
        sections: vec![
            section(
                "Một nốt, nhiều chỗ",
                "Mi của dây 1 buông cũng nằm ở ngăn 5 của dây 2 và ngăn 9 của dây 3. \
                 Cả ba chỗ là cùng một nốt trên khuông, chỉ màu tiếng hơi khác: dây dày hơn nghe tròn hơn. \
                 Người chơi chọn chỗ nào gần các nốt trước và sau nhất.",
                named("E5@1 E5@2=1 E5@3=1/2").example(false),
            ),
            section(
                "Dời tay lên ngăn 5",
                "Thế một chỉ đến Sol trên khuông. \
                 Đặt ngón 1 ở ngăn 5 thì dây 1 có thêm La ở ngăn 5, Si ở ngăn 7 và Đô ở ngăn 8. \
                 La nằm trên dòng kẻ phụ thứ nhất phía trên khuông, Đô nằm trên dòng kẻ phụ thứ hai.",
                named("A5@1=1 B5@1=3 C6@1=4/2").example(false),
            ),
            section(
                "Gam Đô trưởng ở thế năm",
                "Bắt đầu từ ngăn 5 của dây 3 bằng ngón 1, cả gam nằm trên ba dây mà bàn tay hầu như đứng yên. \
                 Không có dây buông nào, nên thế này dời đi đâu cũng được. \
                 Chỉ Si ở ngăn 4, trước khi vào gam, cần ngón 1 lùi lại một ngăn.",
                Written::new("C5@3=1 D5@3=3 E5@2=1 F5@2=2 G5@2=4 A5@1=1 B5@1=3 C6@1=4").example(false),
            ),
        ],
        guide: vec![
            plain(
                "Ngón cái ở sau cần đàn đi cùng bàn tay lên ngăn 5. \
                 Ba nốt trên dây 1: La, Si, Đô.",
                "A5@1=1 B5@1=3 C6@1=4 B5@1=3 A5@1=1/4",
            ),
            plain(
                "Gam đi lên rồi đi xuống, bàn tay không trượt.",
                "C5@3=1 D5@3=3 E5@2=1 F5@2=2 G5@2=4 A5@1=1 B5@1=3 C6@1=4 \
                 | C6@1=4 B5@1=3 A5@1=1 G5@2=4 F5@2=2 E5@2=1 D5@3=3 C5@3=1",
            ),
            plain(
                "Khúc hoan ca, vẫn các nốt ở bài “Dây 2 và dây 3” nhưng bấm hết ở thế năm.",
                "E5@2=1 E5@2=1 F5@2=2 G5@2=4 G5@2=4 F5@2=2 E5@2=1 D5@3=3 \
                 | C5@3=1 C5@3=1 D5@3=3 E5@2=1 E5@2=1/1.5 D5@3=3/.5 D5@3=3/2",
            ),
            plain(
                "Dời tay giữa câu: Mi buông cho bạn đúng một phách để đưa tay từ thế một lên ngăn 5. \
                 Mắt nhìn ngăn sắp đến, đừng nhìn ngăn vừa rời.",
                "C5@2 D5@2 E5@1 A5@1=1 | B5@1=3 C6@1=4 A5@1=1/2",
            ),
        ],
    }
}

pub fn twelfth_fret() -> Lecture {
    Lecture {
        id: "guitar-fret-12",
        part: SOLO,
        title: "Lên đến ngăn 12",
        about: "Thế bảy, thế chín và cách dời tay êm",
        summary: [
            "Dấu tròn trên cần đàn giúp tìm ngăn 5, 7, 9 và 12.",
            "Nới lực, trượt nhẹ theo dây rồi mới bấm lại.",
            "Từ ngăn 12, tên nốt lặp lại như từ dây buông.",
        ],
        sections: vec![
            section(
                "Một dây từ đầu đến ngăn 12",
                "Đi hết dây 1 từ Mi buông đến Mi ở ngăn 12 là đủ tám nốt của một quãng 8. \
                 Mi–Fa và Si–Đô ở sát nhau, các nốt khác cách nhau hai ngăn. \
                 Dấu tròn ở ngăn 3, 5, 7, 9 và 12 của đàn giúp mắt tìm chỗ.",
                named("E5@1 F5@1=1 G5@1=3 A5@1=1 B5@1=3 C6@1=4 D6@1=2 E6@1=4").example(false),
            ),
            section(
                "Thế bảy: gam Sol trưởng",
                "Ngón 1 đứng ở ngăn 7, gam Sol trưởng bắt đầu từ ngăn 10 của dây 5 và đi qua bốn dây. \
                 Cả bốn ngón lo đúng bốn ngăn 7, 8, 9, 10. \
                 Fa♯ nằm ở ngăn 7 của dây 2.",
                Written::new("G4@5=4 A4@4=1 B4@4=3 C5@4=4 D5@3=1 E5@3=3 F#5@2=1 G5@2=2").in_key(1).example(false),
            ),
            section(
                "Thế chín: đến Mi cao nhất",
                "Ngón 1 ở ngăn 9 thì ngón 4 với tới ngăn 12. \
                 Rê ở ngăn 10 là ngón 2, Mi ở ngăn 12 là ngón 4. \
                 Mi này cần ba dòng kẻ phụ phía trên khuông, và nằm đúng trên dòng thứ ba.",
                named("A5@2=2 B5@2=4 D6@1=2 E6@1=4").example(false),
            ),
        ],
        guide: vec![
            plain(
                "Dời tay dọc dây 1. Ngón 1 bấm Fa rồi La: nới lực, để ngón trượt trên dây đến ngăn 5 rồi bấm lại.",
                "E5@1 F5@1=1 G5@1=3 A5@1=1 | B5@1=3 C6@1=4 A5@1=1/2",
            ),
            read(
                "Gam Sol trưởng ở thế bảy, đi lên rồi đi xuống. Bàn tay đứng yên.",
                Written::new(
                    "G4@5=4 A4@4=1 B4@4=3 C5@4=4 D5@3=1 E5@3=3 F#5@2=1 G5@2=2 \
                     | G5@2=2 F#5@2=1 E5@3=3 D5@3=1 C5@4=4 B4@4=3 A4@4=1 G4@5=4",
                )
                .in_key(1),
            ),
            read(
                "Hai câu đầu của Twinkle Twinkle Little Star ở thế bảy.",
                Written::new(
                    "G4@5=4 G4@5=4 D5@3=1 D5@3=1 E5@3=3 E5@3=3 D5@3=1/2 \
                     | C5@4=4 C5@4=4 B4@4=3 B4@4=3 A4@4=1 A4@4=1 G4@5=4/2",
                )
                .in_key(1),
            ),
            plain(
                "Dời tay từ thế năm lên thế chín: sau nốt Đô, cả bàn tay đi lên để ngón 2 đến Rê, rồi ngón 4 bấm Mi ở ngăn 12.",
                "A5@1=1 B5@1=3 C6@1=4/2 | D6@1=2 E6@1=4 D6@1=2/2 | E6@1=4/4",
            ),
        ],
    }
}

/// Twinkle Twinkle Little Star in C major: the first two lines, then the middle one, each with its bass.
const TWINKLE: [&str; 2] = [
    "C5@2 C5@2 G5@1=4 G5@1=4 A5@1=4 A5@1=4 G5@1=4/2 | F5@1 F5@1 E5@1 E5@1 D5@2=4 D5@2=4 C5@2/2",
    "C4@5/2 C4@5/2 F4@4/2 C4@5/2 F4@4/2 C4@5/2 G3@6/2 C4@5/2",
];
const MIDDLE: [&str; 2] =
    ["G5@1=4 G5@1=4 F5@1 F5@1 E5@1 E5@1 D5@2=4/2", "C4@5/2 F4@4/2 C4@5/2 G3@6/2"];

pub fn fingerstyle() -> Lecture {
    Lecture {
        id: "guitar-fingerstyle",
        part: SOLO,
        title: "Fingerstyle",
        about: "Một cây đàn chơi cả giai điệu lẫn bè trầm",
        summary: [
            "Ngón cái đánh bè trầm, các ngón khác đánh giai điệu.",
            "Đuôi nốt lên là giai điệu, đuôi nốt xuống là bè trầm.",
            "Tập riêng từng bè rồi mới ghép.",
        ],
        sections: vec![
            section(
                "Hai bè trên một khuông",
                "Fingerstyle là một mình chơi cả giai điệu và phần đệm. \
                 Hai bè viết chung một khuông: giai điệu có đuôi nốt đi lên, bè trầm có đuôi nốt đi xuống. \
                 Hai nốt thẳng cột thì gảy cùng lúc, ngón cái và một ngón khác khép lại như nhặt vật nhỏ.",
                Written::new("C5@2 D5@2=4 E5@1/2").over("C4@5/2 C4@5/2").example(false),
            ),
            section(
                "Ngón cái đổi dây",
                "Trong kiểu trầm luân phiên, ngón cái gảy đều mỗi phách và đổi giữa hai dây trầm. \
                 Các ngón i và m chen vào giữa phách. \
                 Tay trái chỉ giữ hợp âm C, vậy mà nghe như hai người chơi.",
                Written::new("C4@5:p/.5 G4@3:i/.5 E4@4:p/.5 C5@2:m/.5 C4@5:p/.5 G4@3:i/.5 E4@4:p/.5 C5@2:m/.5")
                    .holding(&[("C", 4)])
                    .example(false),
            ),
            section(
                "Giai điệu nổi lên trên",
                "Người nghe theo nốt cao nhất, nên gảy giai điệu rõ hơn bè trầm một chút. \
                 Bè trầm ngân dài, ngón tay trái phải giữ nó trong khi ngón khác bấm giai điệu. \
                 Vì vậy hãy tìm trước ngón nào phải đứng yên.",
                Written::new("E5@1 F5@1 G5@1=4/2").over("C4@5/4").example(false),
            ),
        ],
        guide: vec![
            read(
                "Hợp âm C, trầm luân phiên. Bắt đầu chỉ với ngón cái, khi đều rồi mới thêm i và m.",
                Written::new(
                    "C4@5:p/.5 G4@3:i/.5 E4@4:p/.5 C5@2:m/.5 C4@5:p/.5 G4@3:i/.5 E4@4:p/.5 C5@2:m/.5 \
                     | A3@5:p/.5 A4@3:i/.5 E4@4:p/.5 C5@2:m/.5 A3@5:p/.5 A4@3:i/.5 E4@4:p/.5 C5@2:m/.5",
                )
                .holding(&[("C", 4), ("Am", 4)]),
            ),
            read(
                "Nốt Đô ở dây 5 giữ suốt ô nhịp bằng ngón 3, giai điệu đi ở dây 1 và dây 2.",
                Written::new("C5@2 E5@1 G5@1=4 E5@1 | F5@1 E5@1 C5@2/2").over("C4@5/4 C4@5/4"),
            ),
            read(
                "Hai câu đầu của Twinkle Twinkle Little Star. \
                 Ngón 4 bấm Sol và La ở dây 1 để ngón 3 giữ bè trầm.",
                Written::new(TWINKLE[0]).over(TWINKLE[1]),
            ),
            read("Đoạn giữa: bè trầm đi Đô, Fa, Đô, Sol.", Written::new(MIDDLE[0]).over(MIDDLE[1])),
        ],
    }
}

/// Ode to Joy in C major: its first two lines, each with its bass.
const ODE: [[&str; 2]; 2] = [
    [
        "E5@1 E5@1 F5@1 G5@1=4 G5@1=4 F5@1 E5@1 D5@2=4 | C5@2 C5@2 D5@2=4 E5@1 E5@1/1.5 D5@2=4/.5 D5@2=4/2",
        "C4@5/4 C4@5/2 G3@6/2 C4@5/2 G3@6/2 C4@5/2 G3@6/2",
    ],
    [
        "E5@1 E5@1 F5@1 G5@1=4 G5@1=4 F5@1 E5@1 D5@2=4 | C5@2 C5@2 D5@2=4 E5@1 D5@2=4/1.5 C5@2/.5 C5@2/2",
        "C4@5/4 C4@5/2 G3@6/2 C4@5/2 G3@6/2 G3@6/2 C4@5/2",
    ],
];

pub fn solo() -> Lecture {
    Lecture {
        id: "guitar-solo",
        part: SOLO,
        title: "Độc tấu một bài",
        about: "Khúc hoan ca cho một cây đàn, từng bè rồi ghép",
        summary: [
            "Chia bài thành câu ngắn, mỗi lần một câu.",
            "Giai điệu, bè trầm, rồi mới cả hai.",
            "Chậm mà đều trước, nhanh sau.",
        ],
        sections: vec![
            section(
                "Nghe giai điệu trước",
                "Đây là câu đầu, chỉ có giai điệu. \
                 Các ngón đã chọn sao cho ngón 3 rảnh để giữ bè trầm: Rê và Sol dùng ngón 4 thay vì ngón 3. \
                 Đừng đổi ngón, dù lúc này chưa thấy cần.",
                Written::new(ODE[0][0]).example(false),
            ),
            section(
                "Rồi bè trầm",
                "Bè trầm chỉ có Đô ở dây 5 và Sol ở dây 6, đều ở ngăn 3. \
                 Ngón 3 đi qua lại giữa hai dây, ngón cái tay phải gảy.",
                Written::new("C4@5/4 C4@5/2 G3@6/2 | C4@5/2 G3@6/2 C4@5/2 G3@6/2").example(false),
            ),
            section(
                "Ghép hai bè",
                "Khi ghép, chỉ cần để ý những phách có cả hai nốt. \
                 Ở các phách khác, ngón cái nghỉ và bè trầm vẫn ngân. \
                 Tập từng ô nhịp đến khi tay tự biết, rồi mới nối.",
                Written::new(ODE[0][0]).over(ODE[0][1]).example(false),
            ),
        ],
        guide: vec![
            plain("Giai điệu của câu đầu, đúng các ngón đã ghi.", ODE[0][0]),
            read("Câu đầu với bè trầm. Bắt đầu ở tốc độ 0,5×.", Written::new(ODE[0][0]).over(ODE[0][1])),
            read(
                "Câu thứ hai kết ở Đô: bè trầm đi Sol rồi về Đô.",
                Written::new(ODE[1][0]).over(ODE[1][1]),
            ),
            read(
                "Cả hai câu liền nhau. Đến đây bạn đã đọc nốt, đệm và độc tấu trên cùng một cây đàn.",
                Written::new(&[ODE[0][0], ODE[1][0]].join(" | ")).over(&[ODE[0][1], ODE[1][1]].join(" ")),
            ),
        ],
    }
}
