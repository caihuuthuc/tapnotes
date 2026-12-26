//! Strings, frets and reading in the first position.

use super::super::super::Lecture;
use super::{READING, Written, named, plain, read, section};

pub fn strings() -> Lecture {
    Lecture {
        id: "guitar-strings",
        part: READING,
        title: "Sáu dây đàn",
        about: "Tên sáu dây buông và chỗ của chúng trên khuông nhạc",
        summary: [
            "Dây 1 mảnh và cao nhất, dây 6 dày và thấp nhất.",
            "Từ dây 6 đến dây 1: Mi, La, Rê, Sol, Si, Mi.",
            "Guitar kêu thấp hơn nốt được viết một quãng 8.",
        ],
        sections: vec![
            section(
                "Dây dày thấp, dây mảnh cao",
                "Guitar có sáu dây. Dây 1 mảnh nhất và kêu cao nhất, dây 6 dày nhất và kêu thấp nhất. \
                 Hình vẽ cần đàn như khi bạn ôm đàn và ngả mặt đàn lên để nhìn: đầu đàn ở bên trái, dây 1 ở trên, dây 6 ở gần bạn. \
                 Bấm Nghe để nghe từ dây 6 đến dây 1, dây nào đang kêu thì chỗ đó có màu cam.",
                named("E3@6 A3@5 D4@4 G4@3 B4@2 E5@1").on_the_neck(),
            ),
            section(
                "Dây buông trên khuông nhạc",
                "Gảy dây mà tay trái không bấm gì gọi là dây buông. \
                 Nhạc guitar chỉ dùng một khuông, khoá Sol. \
                 Sol của dây 3 nằm trên dòng 2, đúng chỗ vòng xoắn của khoá. \
                 Dây 5 và dây 6 thấp hơn khuông nên phải nhờ dòng kẻ phụ: La nằm trên dòng kẻ phụ thứ hai, Mi nằm dưới dòng kẻ phụ thứ ba. \
                 Nếu chưa quen với khuông và khoá Sol, hãy xem bài giảng piano “Khuông nhạc và hai khoá”.",
                named("E3@6 A3@5 D4@4 G4@3 B4@2 E5@1").example(false),
            ),
            section(
                "Viết cao, kêu thấp",
                "Guitar kêu thấp hơn nốt được viết đúng một quãng 8. Viết như vậy để hầu hết các nốt nằm gọn trong một khuông. \
                 Ở đây cùng một nốt Đô: lần đầu là tiếng piano, lần sau là tiếng guitar. \
                 Piano bấm Đô giữa, còn guitar kêu như phím Đô thấp hơn một quãng 8. \
                 Vì vậy khi so dây với đàn piano, hãy bấm phím thấp hơn nốt được viết một quãng 8.",
                named("C4/2 C4@5/2").beside_a_piano(),
            ),
        ],
        guide: vec![
            plain(
                "Ngồi thẳng, đặt eo đàn lên đùi, thân đàn áp nhẹ vào người. \
                 Số 0 dưới khuông là dây buông, tay trái chưa phải làm gì. \
                 Dùng ngón cái tay phải gảy xuống dây 6, dây 5 rồi dây 4, mỗi dây một phách.",
                "E3@6 A3@5 D4@4/2",
            ),
            plain(
                "Ba dây cao: ngón trỏ tay phải móc nhẹ từng dây lên phía lòng bàn tay. \
                 Gảy dây 3, dây 2 rồi dây 1, để tiếng ngân hết phách.",
                "G4@3 B4@2 E5@1/2",
            ),
            plain(
                "Cả sáu dây, từ thấp lên cao. Vừa gảy vừa đọc to tên: Mi, La, Rê, Sol, Si, Mi.",
                "E3@6 A3@5 D4@4 G4@3 B4@2 E5@1/3",
            ),
            plain(
                "Các dây không theo thứ tự nữa. Nhìn nốt, nói tên dây rồi mới gảy.",
                "G4@3 D4@4 E5@1 B4@2 A3@5 G4@3 E3@6/2",
            ),
        ],
    }
}

pub fn frets() -> Lecture {
    Lecture {
        id: "guitar-frets",
        part: READING,
        title: "Ngăn đàn và ngón tay trái",
        about: "Mỗi ngăn nửa cung, và cách so dây bằng tai",
        summary: [
            "Bấm lên một ngăn thì nốt cao lên nửa cung.",
            "Tay trái: trỏ là 1, giữa là 2, áp út là 3, út là 4.",
            "Ngăn 5 của một dây bằng dây buông kế tiếp, riêng dây 3 là ngăn 4.",
        ],
        sections: vec![
            section(
                "Mỗi ngăn nửa cung",
                "Các thanh kim loại chia cần đàn thành ngăn, đếm từ đầu đàn: ngăn 1, ngăn 2, ngăn 3. \
                 Bấm lên một ngăn thì nốt cao lên nửa cung, giống như sang phím ngay cạnh trên piano. \
                 Bắt đầu từ Mi của dây 1: ngăn 1 là Fa, ngăn 2 là Fa♯, ngăn 3 là Sol. \
                 Cung và nửa cung được giải thích trong bài giảng piano “Cung, nửa cung và gam Đô trưởng”.",
                named("E5@1 F5@1 F#5@1 G5@1").beside_a_piano(),
            ),
            section(
                "Ngăn 12",
                "Đi hết mười hai nửa cung là đủ một quãng 8. \
                 Vì vậy ngăn 12 của mỗi dây mang đúng tên của dây buông, chỉ cao hơn một quãng 8. \
                 Trên đàn thường có hai chấm tròn ở ngăn này để dễ tìm.",
                named("E5@1 E6@1=4 B4@2 B5@2=4").example(false),
            ),
            section(
                "Bốn ngón tay trái",
                "Ngón tay trái có số riêng, khác với piano: trỏ là 1, giữa là 2, áp út là 3, út là 4. \
                 Ngón cái đứng sau cần đàn nên không có số. \
                 Ở thế một, mỗi ngón lo một ngăn: ngón 1 ở ngăn 1, ngón 2 ở ngăn 2, cứ thế đến ngón 4.",
                Written::new("F5@1 F#5@1 G5@1 G#5@1").example(false),
            ),
            section(
                "So dây bằng tai",
                "Khi một dây đã đúng, có thể lên các dây còn lại theo nó. \
                 Ngăn 5 của dây 6 là La, phải kêu giống hệt dây 5 buông. \
                 Dây 5 so với dây 4 và dây 4 so với dây 3 cũng ở ngăn 5. \
                 Riêng dây 3 thì bấm ngăn 4 để so với dây 2, rồi dây 2 lại ngăn 5 để so với dây 1. \
                 Nghe từng cặp: hai tiếng giống nhau là đúng.",
                named("A3@6=4 A3@5 D4@5=4 D4@4 | G4@4=4 G4@3 B4@3 B4@2 | E5@2=4 E5@1").in_bars_of(2).example(false),
            ),
        ],
        guide: vec![
            plain(
                "Bấm bằng đầu ngón tay, ngay sát thanh kim loại phía thân đàn, móng tay cắt ngắn. \
                 Gảy Mi buông, rồi đặt ngón 1 vào ngăn 1 của dây 1 và gảy Fa. \
                 Nếu tiếng bị rè, nhích ngón lại gần thanh kim loại hơn.",
                "E5@1 F5@1 E5@1 F5@1",
            ),
            plain(
                "Bốn ngón, bốn ngăn trên dây 1. Đặt ngón sau xuống thì ngón trước vẫn giữ nguyên.",
                "F5@1 F#5@1 G5@1 G#5@1",
            ),
            plain(
                "Đi ngược lại: nhấc từng ngón một, từ ngón 4 về ngón 1, rồi dây buông.",
                "G#5@1 G5@1 F#5@1 F5@1 E5@1/4",
            ),
            plain(
                "Bài tập ấy trên dây 6. Cổ tay đưa ra phía trước một chút để ngón tay với tới dây dày.",
                "F3@6 F#3@6 G3@6 G#3@6 E3@6/4",
            ),
        ],
    }
}

pub fn first_string() -> Lecture {
    Lecture {
        id: "guitar-string-1",
        part: READING,
        title: "Dây 1: Mi, Fa, Sol",
        about: "Ba nốt đầu tiên đọc từ khuông nhạc",
        summary: [
            "Dây 1 buông là Mi, ngăn 1 là Fa, ngăn 3 là Sol.",
            "Mi ở khe 4, Fa ở dòng 5, Sol nằm ngay trên khuông.",
            "Mắt nhìn nốt kế tiếp trong khi nốt này còn ngân.",
        ],
        sections: vec![
            section(
                "Ba nốt trên dây 1",
                "Mi ở khe 4 là dây buông. Fa ở dòng 5 là ngăn 1, ngón 1. \
                 Sol nằm ngay trên khuông là ngăn 3, ngón 3. \
                 Mi và Fa cách nhau nửa cung nên ở sát nhau, còn Fa và Sol cách nhau một cung nên bỏ qua một ngăn.",
                named("E5@1 F5@1 G5@1/2").example(false),
            ),
            section(
                "Nốt trên khuông, chỗ trên cần đàn",
                "Mỗi nốt trong các bài đầu chỉ có một chỗ bấm. \
                 Nhìn nốt đi lên một bậc thì tay đi lên nốt kế tiếp, nhìn nốt đứng yên thì tay đứng yên. \
                 Đừng đọc thầm “ngăn 3”, hãy đọc “Sol”: tên nốt mới giúp bạn đọc được mọi bản nhạc. \
                 Hình nốt và độ dài đã có trong bài giảng piano “Độ dài nốt và phách”.",
                named("E5@1 E5@1 F5@1 G5@1 G5@1 F5@1 E5@1/2").example(false),
            ),
        ],
        guide: vec![
            plain("Đi lên rồi quay về, mỗi nốt một phách. Đếm đều 1, 2, 3, 4.", "E5@1 F5@1 G5@1 F5@1 E5@1/4"),
            plain(
                "Có nốt trắng dài hai phách: gảy một lần rồi để dây ngân, ngón tay trái giữ nguyên đến hết phách thứ hai.",
                "G5@1/2 E5@1/2 F5@1 G5@1 E5@1/2",
            ),
            plain(
                "Nốt nhảy từ Mi thẳng lên Sol. Ngón 3 hạ xuống gần dây sẵn trong khi Mi còn ngân.",
                "E5@1 G5@1 E5@1 G5@1 F5@1 E5@1 F5@1/2",
            ),
            plain(
                "Dấu lặng: chạm nhẹ tay phải vào dây để tắt tiếng, vẫn đếm đủ phách.",
                "E5@1 F5@1 G5@1 r | F5@1 E5@1 E5@1 r",
            ),
        ],
    }
}

pub fn high_strings() -> Lecture {
    Lecture {
        id: "guitar-strings-2-3",
        part: READING,
        title: "Dây 2 và dây 3",
        about: "Si, Đô, Rê rồi Sol, La",
        summary: [
            "Dây 2: Si buông, Đô ngăn 1, Rê ngăn 3.",
            "Dây 3: Sol buông, La ngăn 2.",
            "Ba dây cao cho tám nốt liền nhau, từ Sol đến Sol.",
        ],
        sections: vec![
            section(
                "Dây 2: Si, Đô, Rê",
                "Si ở dòng 3 là dây 2 buông. Đô ở khe 3 là ngăn 1, Rê ở dòng 4 là ngăn 3. \
                 Các ngón giống hệt dây 1: buông, ngón 1, ngón 3.",
                named("B4@2 C5@2 D5@2/2").example(false),
            ),
            section(
                "Dây 3: Sol, La",
                "Sol ở dòng 2 là dây 3 buông, La ở khe 2 là ngăn 2, ngón 2. \
                 Dây này chỉ có hai nốt, vì ngăn 4 là Si, trùng với dây 2 buông.",
                named("G4@3/2 A4@3/2").example(false),
            ),
            section(
                "Ba dây nối liền",
                "Ghép ba dây lại là có tám nốt đi từng bậc, từ Sol dòng 2 lên Sol trên khuông. \
                 Hết nốt của dây này thì sang dây buông kế tiếp.",
                named("G4@3 A4@3 B4@2 C5@2 D5@2 E5@1 F5@1 G5@1").example(false),
            ),
        ],
        guide: vec![
            plain("Dây 2: đi lên, quay về, rồi nhảy từ Si lên Rê.", "B4@2 C5@2 D5@2 C5@2 B4@2 D5@2 B4@2/2"),
            plain("Dây 3: ngón 2 bấm La, nhấc lên là Sol. Rồi sang dây 2.", "G4@3 A4@3 G4@3 A4@3 B4@2 A4@3 G4@3/2"),
            plain("Cả tám nốt đi lên. Trước khi hết một dây, mắt đã nhìn sang nốt của dây sau.", "G4@3 A4@3 B4@2 C5@2 D5@2 E5@1 F5@1 G5@1"),
            plain(
                "Hai câu đầu của Khúc hoan ca, chỉ dùng dây 1 và dây 2. \
                 Cuối câu là nốt đen chấm dài một phách rưỡi rồi đến móc đơn: đếm “1 và 2 và”.",
                "E5@1 E5@1 F5@1 G5@1 G5@1 F5@1 E5@1 D5@2 | C5@2 C5@2 D5@2 E5@1 E5@1/1.5 D5@2/.5 D5@2/2 \
                 | E5@1 E5@1 F5@1 G5@1 G5@1 F5@1 E5@1 D5@2 | C5@2 C5@2 D5@2 E5@1 D5@2/1.5 C5@2/.5 C5@2/2",
            ),
        ],
    }
}

pub fn low_strings() -> Lecture {
    Lecture {
        id: "guitar-strings-4-6",
        part: READING,
        title: "Ba dây trầm",
        about: "Dây 4, dây 5, dây 6 và các dòng kẻ phụ",
        summary: [
            "Dây 4: Rê, Mi, Fa ở ngăn 0, 2, 3.",
            "Dây 5: La, Si, Đô ở ngăn 0, 2, 3.",
            "Dây 6: Mi, Fa, Sol ở ngăn 0, 1, 3, cùng tên với dây 1.",
        ],
        sections: vec![
            section(
                "Dây 4: Rê, Mi, Fa",
                "Rê nằm ngay dưới khuông là dây 4 buông. Mi ở dòng 1 là ngăn 2, Fa ở khe 1 là ngăn 3. \
                 Từ Rê đến Mi là một cung nên bỏ qua ngăn 1.",
                named("D4@4 E4@4 F4@4/2").example(false),
            ),
            section(
                "Dây 5: La, Si, Đô",
                "Đô giữa trên dòng kẻ phụ thứ nhất là ngăn 3 của dây 5. \
                 Si nằm ngay dưới dòng ấy là ngăn 2, La trên dòng kẻ phụ thứ hai là dây buông. \
                 Đếm dòng kẻ phụ từ khuông xuống, đừng đếm từ dưới lên.",
                named("A3@5 B3@5 C4@5/2").example(false),
            ),
            section(
                "Dây 6: Mi, Fa, Sol",
                "Sol nằm dưới dòng kẻ phụ thứ hai là ngăn 3. Fa nằm trên dòng kẻ phụ thứ ba là ngăn 1. \
                 Mi nằm dưới dòng ấy là dây buông, nốt thấp nhất của đàn. \
                 Dây 6 và dây 1 cùng tên nên các ngăn cũng giống hệt nhau.",
                named("E3@6 F3@6 G3@6/2").example(false),
            ),
        ],
        guide: vec![
            plain("Dây 4: ngón 2 cho Mi, ngón 3 cho Fa.", "D4@4 E4@4 F4@4 E4@4 D4@4 F4@4 D4@4/2"),
            plain("Dây 5: các ngón y như dây 4.", "A3@5 B3@5 C4@5 B3@5 A3@5 C4@5 A3@5/2"),
            plain("Dây 6: các ngón y như dây 1.", "E3@6 F3@6 G3@6 F3@6 E3@6 G3@6 E3@6/2"),
            plain(
                "Ba dây trầm nối liền, từ Mi thấp nhất lên đến Fa, rồi xuống. \
                 Ngón cái tay phải gảy cả ba dây.",
                "E3@6 F3@6 G3@6 A3@5 B3@5 C4@5 D4@4 E4@4 | F4@4 E4@4 D4@4 C4@5 B3@5 A3@5 E3@6/2",
            ),
        ],
    }
}

pub fn first_position() -> Lecture {
    Lecture {
        id: "guitar-first-position",
        part: READING,
        title: "Cả thế một",
        about: "Mười bảy nốt trên sáu dây, gam Đô trưởng và các giai điệu",
        summary: [
            "Thế một là khi ngón 1 đứng ở ngăn 1.",
            "Gam Đô trưởng bắt đầu từ ngăn 3 của dây 5.",
            "Xem trước cả câu nhạc rồi mới gảy.",
        ],
        sections: vec![
            section(
                "Mười bảy nốt",
                "Khi ngón 1 đứng ở ngăn 1, bàn tay ở thế một. \
                 Ở thế này có đủ các nốt không dấu từ Mi thấp nhất đến Sol trên khuông. \
                 Chỉ dây 3 có hai nốt, năm dây còn lại đều có ba.",
                named("E3@6 F3@6 G3@6 A3@5 B3@5 C4@5 D4@4 E4@4 | F4@4 G4@3 A4@3 B4@2 C5@2 D5@2 E5@1 F5@1 | G5@1/4").example(false),
            ),
            section(
                "Gam Đô trưởng",
                "Từ Đô ở dây 5 đi lên tám nốt là gam Đô trưởng. \
                 Hai chỗ nửa cung, Mi–Fa và Si–Đô, là hai ngăn sát nhau: ngăn 2 và 3 ở dây 4, dây buông và ngăn 1 ở dây 2.",
                named("C4@5 D4@4 E4@4 F4@4 G4@3 A4@3 B4@2 C5@2").example(false),
            ),
            section(
                "Xem trước khi gảy",
                "Trước khi gảy một câu, tìm nốt cao nhất và nốt thấp nhất để biết sẽ dùng những dây nào. \
                 Rồi tìm chỗ nốt nhảy xa, vì đó là lúc phải đổi dây. \
                 Câu này đi từ Đô lên La: chỉ có dây 5 và dây 3, bỏ qua dây 4.",
                named("C4@5 C4@5 G4@3 G4@3 A4@3 A4@3 G4@3/2").example(false),
            ),
        ],
        guide: vec![
            plain("Gam Đô trưởng đi lên. Giữ các ngón gần dây, đừng nhấc cao.", "C4@5 D4@4 E4@4 F4@4 G4@3 A4@3 B4@2 C5@2"),
            plain("Gam đi xuống. Đọc tên từng nốt trong đầu.", "C5@2 B4@2 A4@3 G4@3 F4@4 E4@4 D4@4 C4@5"),
            plain(
                "Kìa con bướm vàng: móc đơn đi từng đôi, đếm “1 và 2 và”.",
                "C4@5 D4@4 E4@4 C4@5 C4@5 D4@4 E4@4 C4@5 | E4@4 F4@4 G4@3/2 E4@4 F4@4 G4@3/2 \
                 | G4@3/.5 A4@3/.5 G4@3/.5 F4@4/.5 E4@4 C4@5 G4@3/.5 A4@3/.5 G4@3/.5 F4@4/.5 E4@4 C4@5 \
                 | C4@5 G3@6 C4@5/2 C4@5 G3@6 C4@5/2",
            ),
            plain(
                "Twinkle Twinkle Little Star: từ dây 5 nhảy thẳng sang dây 3, tay phải phải tìm đúng dây trước khi gảy.",
                "C4@5 C4@5 G4@3 G4@3 A4@3 A4@3 G4@3/2 | F4@4 F4@4 E4@4 E4@4 D4@4 D4@4 C4@5/2 \
                 | G4@3 G4@3 F4@4 F4@4 E4@4 E4@4 D4@4/2 | G4@3 G4@3 F4@4 F4@4 E4@4 E4@4 D4@4/2 \
                 | C4@5 C4@5 G4@3 G4@3 A4@3 A4@3 G4@3/2 | F4@4 F4@4 E4@4 E4@4 D4@4 D4@4 C4@5/2",
            ),
        ],
    }
}

pub fn signs() -> Lecture {
    Lecture {
        id: "guitar-signs",
        part: READING,
        title: "Dấu thăng và dấu giáng ở thế một",
        about: "Một chỗ bấm có hai tên, và hai hoá biểu đầu tiên",
        summary: [
            "Dấu thăng: lên một ngăn. Dấu giáng: xuống một ngăn.",
            "Dây buông không xuống được, nên nốt giáng của nó nằm trên dây thấp hơn.",
            "Sol trưởng có Fa♯, Fa trưởng có Si♭.",
        ],
        sections: vec![
            section(
                "Một chỗ bấm, hai tên",
                "Dấu thăng đưa nốt lên một ngăn, dấu giáng đưa nốt xuống một ngăn. \
                 Từ Fa lên một ngăn và từ Sol xuống một ngăn đều đến ngăn 4 của dây 4. \
                 Vì vậy Fa♯ và Sol♭ là cùng một chỗ bấm, chỉ khác cách viết.",
                named("F4@4 F#4@4 G4@3 Gb4@4").example(false),
            ),
            section(
                "Giáng của dây buông",
                "Dây buông không thể xuống thêm một ngăn. \
                 Muốn có nốt giáng của nó thì sang dây thấp hơn liền kề: Mi♭ là ngăn 4 của dây 2, Si♭ là ngăn 3 của dây 3. \
                 Dấu hoá giữ hiệu lực đến hết ô nhịp, như trong bài giảng piano “Dấu hoá, dấu bình và nốt trùng âm”.",
                named("E5@1 Eb5@2 B4@2 Bb4@3").example(false),
            ),
            section(
                "Giọng Sol trưởng",
                "Hoá biểu có một dấu thăng ở dòng Fa: mọi nốt Fa đều là Fa♯. \
                 Trên dây 1 đó là ngăn 2 thay cho ngăn 1, trên dây 4 là ngăn 4 thay cho ngăn 3. \
                 Đây là giọng rất thuận tay trên guitar.",
                named("G4@3 A4@3 B4@2 C5@2 D5@2 E5@1 F#5@1 G5@1").in_key(1).example(false),
            ),
            section(
                "Giọng Fa trưởng",
                "Hoá biểu có một dấu giáng ở dòng Si: mọi nốt Si đều là Si♭, ngăn 3 của dây 3. \
                 Ở dây 5, Si♭ là ngăn 1.",
                named("F4@4 G4@3 A4@3 Bb4@3 C5@2 D5@2 E5@1 F5@1").in_key(-1).example(false),
            ),
        ],
        guide: vec![
            plain(
                "Đi từng nửa cung trên dây 4 rồi sang dây 3. Ngón 4 bấm Fa♯, để ngón 3 giữ sẵn ở Fa.",
                "E4@4 F4@4 F#4@4 G4@3 F#4@4 F4@4 E4@4/2",
            ),
            read(
                "Giọng Sol trưởng: hai nốt Fa trong câu này không ghi dấu, nhưng hoá biểu đã báo là Fa♯.",
                Written::new("G5@1 F#5@1 E5@1 D5@2 E5@1 F#5@1 G5@1/2").in_key(1),
            ),
            read(
                "Fa♯ ở cả hai chỗ: ngăn 4 của dây 4 và ngăn 2 của dây 1.",
                Written::new("D4@4 E4@4 F#4@4 G4@3 A4@3 B4@2 G4@3/2 | D5@2 E5@1 F#5@1 G5@1 F#5@1 D5@2 G4@3/2").in_key(1),
            ),
            read(
                "Giọng Fa trưởng: ngón 3 bấm Si♭ ở dây 3, ngay cạnh ngón 2 vừa bấm La.",
                Written::new("F4@4 A4@3 C5@2 A4@3 Bb4@3 G4@3 F4@4/2").in_key(-1),
            ),
        ],
    }
}
