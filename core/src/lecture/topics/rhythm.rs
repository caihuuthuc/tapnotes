//! The Lectures on rhythm. Their music is written as in `docs/score-text-format.md`.

use super::super::{Lecture, Passage, PianoPassage};
use super::{READING, lesson, music, music_in, section, then};
use crate::lesson::Hand;

/// A passage in bars of `beats`, as in `Meter`, with its fingers in order.
fn right(beats: u8, text: &'static str, score: &str, fingers: &[u8]) -> Passage {
    PianoPassage::of_rhythm(text, Hand::Right, lesson(beats, score), fingers).into()
}

fn left(beats: u8, text: &'static str, score: &str, fingers: &[u8]) -> Passage {
    PianoPassage::of_rhythm(text, Hand::Left, lesson(beats, &format!("L: {score}")), fingers).into()
}

pub fn meters() -> Lecture {
    Lecture {
        id: "meters",
        part: READING,
        title: "Nhịp 2/4, 3/4 và 4/4",
        about: "Số chỉ nhịp, phách mạnh và phách nhẹ",
        summary: [
            "Số trên của nhịp 2/4, 3/4 và 4/4 cho biết số phách mỗi ô.",
            "Số 4 ở dưới lấy nốt đen làm đơn vị phách.",
            "Đếm đều và nhấn phách đầu mỗi ô.",
        ],
        sections: vec![
            section(
                "Hai con số đầu bản nhạc",
                "Hai con số chồng lên nhau ở đầu khuông là số chỉ nhịp. \
                 Ở các nhịp trong bài giảng này, số trên cho biết mỗi ô nhịp có mấy phách. \
                 Số dưới là 4 thì mỗi phách dài bằng một nốt đen. \
                 Bản nhạc này ở nhịp 3/4: mỗi ô ba phách, mỗi phách một nốt đen.",
                music_in(3, "1 2 3 | 1 2 3"),
            ),
            section(
                "Nhịp 2/4",
                "Đếm 1, 2. Phách 1 mạnh, phách 2 nhẹ, đều như hai bước chân. \
                 Nhiều bài hành khúc viết ở nhịp này.",
                music_in(2, "1 2 | 1 & 2 | 1 2 | 1"),
            ),
            section(
                "Nhịp 3/4",
                "Đếm 1, 2, 3. Một phách mạnh rồi hai phách nhẹ, nghe như đang xoay tròn. \
                 Đây là nhịp của điệu valse.",
                music_in(3, "1 2 3 | 1 3 | 1 2 3 | 1 3/r"),
            ),
            section(
                "Nhịp 4/4",
                "Phách 1 mạnh nhất, phách 3 mạnh vừa, phách 2 và 4 nhẹ. \
                 Đây là nhịp hay gặp nhất, nên có bản nhạc chỉ ghi chữ C thay cho hai con số. \
                 Chữ C có gạch dọc là nhịp 2/2: ô nhịp vẫn dài bằng bốn nốt đen, \
                 nhưng chỉ đếm hai phách, mỗi phách một nốt trắng.",
                music("1 2 3 4 | 1 2 3"),
            ),
        ],
        guide: vec![
            right(
                2,
                "Nhịp 2/4: đánh mạnh hơn một chút ở phách 1, nhẹ ở phách 2. \
                 Tiếng gõ nghe kèm là các phách, phách 1 có tiếng gõ khác để dễ nhận ra.",
                "1/C4 2/G4 | 1/E4 2/G4 | 1/C4",
                &[1, 5, 3, 5, 1],
            ),
            right(
                3,
                "Nhịp 3/4: nốt đầu ô mạnh, hai nốt sau nhẹ hơn. Đếm to 1, 2, 3.",
                "1/C4 2/E4 3/E4 | 1/D4 2/F4 3/F4 | 1/E4 2/G4 3/G4 | 1/C4 3/r",
                &[1, 3, 3, 2, 4, 4, 3, 5, 5, 1],
            ),
            left(
                3,
                "Tay trái đệm điệu valse: ngón 5 hoặc ngón 4 đánh nốt trầm ở phách 1, \
                 ngón cái đánh nhẹ hai lần ở phách 2 và 3.",
                "1/C3 2/G3 3/G3 | 1/D3 2/G3 3/G3 | 1/C3 3/r",
                &[5, 1, 1, 4, 1, 1, 5],
            ),
            right(
                4,
                "Nhịp 4/4: phách 1 mạnh nhất, phách 3 mạnh vừa. Đếm to 1, 2, 3, 4 cho đến hết. \
                 Tiếng gõ chỉ nhấn phách 1, nên phách 3 bạn tự nhấn nhẹ.",
                "1/C4 2/D4 3/E4 4/D4 | 1/E4 2/F4 3/G4 4/F4 | 1/E4 2/D4 3/C4",
                &[1, 2, 3, 2, 3, 4, 5, 4, 3, 2, 1],
            ),
        ],
    }
}

pub fn dots() -> Lecture {
    Lecture {
        id: "dots",
        part: READING,
        title: "Nốt chấm dôi, dấu nối và nốt lấy đà",
        about: "Những nốt dài hơn, và những bài không vào từ phách 1",
        summary: [
            "Chấm dôi thêm một nửa giá trị ban đầu.",
            "Dấu nối gộp độ dài hai nốt cùng cao độ, chỉ đánh một lần.",
            "Đếm trước khi vào nốt lấy đà.",
        ],
        sections: vec![
            section(
                "Dấu chấm dôi",
                "Dấu chấm bên phải nốt làm nốt dài thêm một nửa của chính nó. \
                 Nốt trắng dài hai phách, nên nốt trắng chấm dài 2 + 1 = 3 phách. \
                 Một nốt trắng chấm và một nốt đen là vừa đủ một ô 4/4.",
                music("1 4 | 1 4"),
            ),
            section(
                "Nốt đen chấm",
                "Nốt đen chấm dài một phách rưỡi, thường có một móc đơn theo sau cho tròn hai phách. \
                 Đếm “1 và 2 và”: nốt đen chấm rơi vào 1 và ngân qua 2, móc đơn rơi vào chữ “và” sau 2.",
                music("1 2& 3 4 | 1 2& 3"),
            ),
            section(
                "Dấu nối",
                "Dấu nối là đường cong nối hai nốt cùng một phím. \
                 Chỉ đánh nốt đầu, rồi giữ phím cho hết cả nốt sau. \
                 Nhờ vậy một nốt ngân được qua vạch nhịp. \
                 Đường cong đi qua các nốt khác phím thì là dấu luyến: đánh các nốt ấy liền tiếng nhau.",
                music("1 3 | 1/t 3 | 1"),
            ),
            section(
                "Nốt lấy đà",
                "Nhiều bài hát không vào từ phách 1 mà vào trước một hai nốt, gọi là nốt lấy đà. \
                 Bản nhạc thường chỉ viết những nốt ấy trong một ô thiếu, và ô cuối bù phần còn lại. \
                 Ở đây ô đầu được lấp bằng dấu lặng cho dễ đếm: đếm 1, 2, 3 rồi vào ở phách 4.",
                music("1/r 2/r 3/r 4/G4 | 1/C5 2/B4 3/A4 4/B4 | 1/C5"),
            ),
        ],
        guide: vec![
            right(
                4,
                "Nốt trắng chấm: giữ phím và đếm to 1, 2, 3, đến 4 mới sang nốt sau.",
                "1/C4 4/D4 | 1/E4 4/D4 | 1/C4",
                &[1, 2, 3, 2, 1],
            ),
            right(
                4,
                "Hai ô đầu của “Ode to Joy” (Beethoven). Toàn nốt đen, tay phủ đúng năm phím từ Đô đến Sol.",
                "1/E4 2/E4 3/F4 4/G4 | 1/G4 2/F4 3/E4 4/D4",
                &[3, 3, 4, 5, 5, 4, 3, 2],
            ),
            right(
                4,
                "Hai ô tiếp theo của bài ấy, kết bằng nốt đen chấm: \
                 đếm “1 và 2 và”, đến chữ “và” thứ hai mới đánh Rê.",
                "1/C4 2/C4 3/D4 4/E4 | 1/E4 2&/D4 3/D4",
                &[1, 1, 2, 3, 3, 2, 2],
            ),
            right(
                4,
                "Dấu nối: đánh Mi ở phách 3 rồi giữ nguyên qua vạch nhịp thêm hai phách. \
                 Đừng đánh lại ở đầu ô sau.",
                "1/C4 3/E4 | 1/t 3/D4 | 1/C4",
                &[1, 3, 2, 1],
            ),
            right(
                4,
                "Nốt lấy đà: đếm trọn 1, 2, 3 rồi mới vào Sol ở phách 4. \
                 Nốt lấy đà nhẹ, nốt ngay sau nó mới mạnh.",
                "1/r 2/r 3/r 4/G4 | 1/E4 2/F4 3/G4 4/E4 | 1/C4",
                &[5, 3, 4, 5, 3, 1],
            ),
            left(
                4,
                "Tay trái với nốt đen chấm: ngón 5, lần sau là ngón 3, giữ nốt trầm một phách rưỡi, ngón cái chen vào ở chữ “và”.",
                "1/C3 2&/G3 3/E3 4&/G3 | 1/C3",
                &[5, 1, 3, 1, 5],
            ),
        ],
    }
}

pub fn sixteenths() -> Lecture {
    Lecture {
        id: "sixteenths",
        part: READING,
        title: "Móc kép, chùm ba và đảo phách",
        about: "Chia nhỏ một phách, và đánh lệch khỏi phách",
        summary: [
            "Trong nhịp 4/4, bốn móc kép vừa một phách.",
            "Chia đều một phách thành ba để chơi chùm ba móc đơn.",
            "Khi đảo phách, giữ nhịp đều dù tay vào giữa hai lần gõ.",
        ],
        sections: vec![
            section(
                "Móc kép",
                "Móc kép dài một phần tư phách: bốn móc kép vừa một phách, nối nhau bằng hai gạch ngang. \
                 Đếm “1 e và a”, mỗi tiếng một nốt.",
                music("1 e & a 2 3 e & a 4"),
            ),
            section(
                "Móc đơn đi với móc kép",
                "Một phách có thể là một móc đơn và hai móc kép, hoặc hai móc kép trước, móc đơn sau. \
                 Móc đơn chấm đi với một móc kép thì nghe nhún nhảy: \
                 vẫn đếm “1 e và a”, nhưng chỉ đánh ở 1 và ở a.",
                music("1 & a 2 e & 3 a 4"),
            ),
            section(
                "Chùm ba",
                "Chùm ba chia một phách thành ba phần bằng nhau, có số 3 ghi kèm. \
                 Đếm “1 la li”, ba tiếng dài như nhau. \
                 Phách vẫn đều, chỉ có cách chia bên trong thay đổi.",
                music("1 la li 2 3 la li 4"),
            ),
            section(
                "Đảo phách",
                "Thường thì nốt dài bắt đầu ngay đầu phách. \
                 Đảo phách là khi nốt bắt đầu ở chỗ nhẹ rồi ngân qua chỗ mạnh, nghe như vào sớm. \
                 Ở đây nốt đen thứ nhất bắt đầu ở chữ “và” của phách 1 và ngân qua đầu phách 2.",
                music("1 & 2& 3 4 | 1 & 2& 3"),
            ),
        ],
        guide: vec![
            right(
                4,
                "Bốn móc kép là bốn ngón liền nhau, đều và nhẹ. \
                 Tập thật chậm trước: chậm mà đều thì sau này mới nhanh được.",
                "1/C4 e/D4 &/E4 a/F4 2/G4 3/G4 e/F4 &/E4 a/D4 4/C4",
                &[1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            ),
            right(
                4,
                "Nhịp nhún nhảy: giữ nốt chấm cho đủ dài, rồi nốt ngắn chạy sát vào nốt kế tiếp.",
                "1/C4 a/D4 2/E4 a/F4 3/G4",
                &[1, 2, 3, 4, 5],
            ),
            right(
                4,
                "Chùm ba: đếm “1 la li”, nốt nào cũng dài bằng nhau. Đừng dồn hai nốt đầu lại.",
                "1/C4 la/D4 li/E4 2/F4 3/E4 la/D4 li/C4 4/D4 | 1/C4",
                &[1, 2, 3, 4, 3, 2, 1, 2, 1],
            ),
            right(
                4,
                "Đảo phách: chân gõ đều bốn phách, tay đánh Mi giữa hai lần gõ. \
                 Đến phách 3 thì tay và chân gặp lại nhau.",
                "1/C4 &/E4 2&/E4 3/G4 4/E4 | 1/C4",
                &[1, 3, 3, 5, 3, 1],
            ),
            left(
                4,
                "Tay trái chạy móc kép từ ngón 5 đến ngón 1. Tay này thường yếu hơn, nên tập chậm hơn tay phải.",
                "1/C3 e/D3 &/E3 a/F3 2/G3 3/E3 4/C3",
                &[5, 4, 3, 2, 1, 3, 5],
            ),
        ],
    }
}

pub fn compound() -> Lecture {
    Lecture {
        id: "compound",
        part: READING,
        title: "Nhịp 6/8, 9/8 và 12/8",
        about: "Khi mỗi phách chia làm ba",
        summary: [
            "Một phách lớn gồm ba móc đơn.",
            "Nhịp 6/8 có hai phách lớn, 9/8 có ba và 12/8 có bốn.",
            "Trong 6/8, đếm sáu móc đơn và nhấn ở 1 và 4.",
        ],
        sections: vec![
            section(
                "Phách chia ba",
                "Ở nhịp 2/4, 3/4 và 4/4 mỗi phách chia đôi thành hai móc đơn. \
                 Ở nhịp 6/8 mỗi phách chia ba: một phách là một nốt đen chấm, bằng ba móc đơn. \
                 Mỗi ô 6/8 có hai phách như vậy.",
                music_in(6, "1 4 | 1 2 3 4 5 6 | 1 4"),
            ),
            section(
                "Đếm nhịp 6/8",
                "Số dưới là 8 thì đếm theo móc đơn, và số trên cho biết mỗi ô có sáu móc đơn, chứ không phải sáu phách. \
                 Đếm từ 1 đến 6, nhấn ở 1 và 4 vì đó là đầu hai phách. \
                 Tiếng gõ ở nhịp này đi theo từng móc đơn, gõ nhấn ở đầu mỗi phách. \
                 Một nốt đen đi với một móc đơn cho cảm giác đung đưa, hay gặp trong các bài hát ru.",
                music_in(6, "1 3 4 6 | 1 3 4"),
            ),
            section(
                "3/4 và 6/8 khác nhau ở đâu",
                "Ô nào cũng có sáu móc đơn. \
                 Nhịp 3/4 gộp thành ba nhóm hai nốt, nhịp 6/8 gộp thành hai nhóm ba nốt. \
                 Nhìn các gạch ngang là nhận ra. \
                 Bấm Nghe thử để nghe ô 3/4 trước, rồi đến ô 6/8.",
                then(music_in(3, "1 & 2 & 3 &"), music_in(6, "1 2 3 4 5 6")),
            ),
            section(
                "Nhịp 9/8 và 12/8",
                "Hai nhịp này cũng có phách chia ba, chỉ khác số phách. \
                 Lấy số trên chia cho 3: 9/8 có ba phách, 12/8 có bốn phách. \
                 Nhịp 12/8 hay gặp trong các bài ballad chậm và blues.",
                then(music_in(9, "1 2 3 4 5 6 7 8 9"), music_in(12, "1 2 3 4 5 6 7 8 9 10 11 12")),
            ),
        ],
        guide: vec![
            right(
                6,
                "Sáu móc đơn, nhấn nhẹ ở nốt 1 và nốt 4. Đếm to từ 1 đến 6.",
                "1/C4 2/D4 3/E4 4/F4 5/E4 6/D4 | 1/C4",
                &[1, 2, 3, 4, 3, 2, 1],
            ),
            right(
                6,
                "Dài, ngắn, dài, ngắn: nốt đen giữ hai số đếm, móc đơn một số đếm. Để tay đung đưa theo.",
                "1/C4 3/D4 4/E4 6/F4 | 1/G4 3/F4 4/E4",
                &[1, 2, 3, 4, 5, 4, 3],
            ),
            left(
                6,
                "Phần đệm tay trái ở nhịp 6/8: rải Đô, Sol, Mi hai lần mỗi ô, nốt trầm ở 1 và 4 mạnh hơn.",
                "1/C3 2/G3 3/E3 4/C3 5/G3 6/E3 | 1/C3",
                &[5, 1, 3, 5, 1, 3, 5],
            ),
            right(
                9,
                "Nhịp 9/8: ba nhóm ba nốt, nhấn ở đầu mỗi nhóm. Ô sau mỗi nốt dài trọn một phách.",
                "1/C4 2/D4 3/E4 4/D4 5/E4 6/F4 7/E4 8/F4 9/G4 | 1/E4 4/D4 7/C4",
                &[1, 2, 3, 2, 3, 4, 3, 4, 5, 3, 2, 1],
            ),
        ],
    }
}
