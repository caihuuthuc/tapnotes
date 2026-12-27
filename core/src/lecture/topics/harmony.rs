//! The Lectures on how chords follow each other.

use super::super::Lecture;
use super::{HARMONY, chord, heard, heard_chords, keyboards, left, progression, right, section, stacked, two_hands, written};

pub fn on_degrees() -> Lecture {
    Lecture {
        id: "diatonic-chords",
        part: HARMONY,
        title: "Hợp âm trên từng bậc",
        about: "Bảy hợp âm có sẵn trong mỗi giọng",
        summary: [
            "Dùng các nốt cách bậc trong gam để dựng hợp âm.",
            "Trong giọng trưởng, I, IV và V là hợp âm trưởng.",
            "Trong La thứ, nâng Sol lên Sol thăng biến Em thành E.",
        ],
        sections: vec![
            section(
                "Bảy hợp âm của Đô trưởng",
                "Dựng trên mỗi bậc của gam một hợp âm ba, chỉ dùng nốt của gam, là có bảy hợp âm: \
                 C, Dm, Em, F, G, Am và B°. \
                 Số La Mã cho biết hợp âm nằm ở bậc nào. \
                 Trong bài giảng về bậc, số chỉ từng nốt nên viết hoa hết; từ đây số chỉ hợp âm: \
                 chữ hoa là hợp âm trưởng, chữ thường là hợp âm thứ, thêm ° là hợp âm giảm.",
                progression(
                    0,
                    &[
                        ("C4+E4+G4", "I"),
                        ("D4+F4+A4", "ii"),
                        ("E4+G4+B4", "iii"),
                        ("F4+A4+C5", "IV"),
                        ("G4+B4+D5", "V"),
                        ("A4+C5+E5", "vi"),
                        ("B4+D5+F5", "vii°"),
                    ],
                ),
            ),
            section(
                "Giọng nào cũng một khuôn",
                "Ở mọi giọng trưởng, I, IV và V là trưởng; ii, iii và vi là thứ; vii° là giảm. \
                 Biết bậc là biết ngay loại hợp âm. \
                 Trong Sol trưởng, I là G, IV là C, V là D và vi là Em.",
                progression(1, &[("G4+B4+D5", "I"), ("C4+E4+G4", "IV"), ("D4+F#4+A4", "V"), ("E4+G4+B4", "vi")]),
            ),
            section(
                "Trong giọng thứ",
                "Giọng La thứ có i là Am, ii° là B°, III là C, iv là Dm, VI là F và VII là G. \
                 Theo gam tự nhiên thì bậc V là hợp âm thứ, Em, kéo về chủ rất yếu. \
                 Vì vậy người ta lấy Sol♯ của gam hoà thanh để có V trưởng, là E.",
                progression(
                    0,
                    &[
                        ("A4+C5+E5", "i"),
                        ("B4+D5+F5", "ii°"),
                        ("C4+E4+G4", "III"),
                        ("D4+F4+A4", "iv"),
                        ("F4+A4+C5", "VI"),
                        ("G4+B4+D5", "VII"),
                        ("E4+G#4+B4", "V"),
                    ],
                ),
            ),
            section(
                "Hợp âm bảy trên từng bậc",
                "Chồng thêm một nốt của gam lên mỗi hợp âm là có bảy hợp âm bảy. \
                 Chỉ bậc V cho ra bảy át, G7. \
                 Cho nên nghe thấy một hợp âm bảy át là đoán được nó muốn về hợp âm có nốt gốc thấp hơn một quãng 5: G7 về C.",
                progression(
                    0,
                    &[
                        ("C4+E4+G4+B4", "Cmaj7"),
                        ("D4+F4+A4+C5", "Dm7"),
                        ("E4+G4+B4+D5", "Em7"),
                        ("F4+A4+C5+E5", "Fmaj7"),
                        ("G4+B4+D5+F5", "G7"),
                        ("A4+C5+E5+G5", "Am7"),
                        ("B4+D5+F5+A5", "Bm7♭5"),
                    ],
                ),
            ),
        ],
        guide: vec![
            right(
                "Bậc I rồi bậc ii: giữ hình bàn tay 1, 3, 5 và dời cả tay lên một phím. Nghe trưởng đổi sang thứ.",
                "C4+E4+G4=135/2 D4+F4+A4=135/2",
            ),
            right("Bậc iii rồi bậc IV, vẫn hình tay ấy: Mi thứ sang Fa trưởng.", "E4+G4+B4=135/2 F4+A4+C5=135/2"),
            right(
                "Bậc V rồi bậc vi: Sol trưởng sang La thứ. Bậc cuối, vii°, bạn đã gặp ở mục “Giảm và tăng” của bài giảng 17.",
                "G4+B4+D5=135/2 A4+C5+E5=135/2",
            ),
            right(
                "Giọng La thứ: hợp âm i rồi V. Ngón 5 giữ yên ở Mi, ngón 1 lùi xuống phím đen Sol♯, còn Si thì đánh bằng ngón 2.",
                "A3+C4+E4=135/2 G#3+B3+E4=125/2",
            ),
        ],
    }
}

pub fn functions() -> Lecture {
    Lecture {
        id: "functions",
        part: HARMONY,
        title: "Chức năng hoà âm và kết",
        about: "Hợp âm nghỉ, hợp âm rời đi, hợp âm kéo về",
        summary: [
            "Chủ tạo chỗ nghỉ, hạ át dẫn đi và át tạo sức căng.",
            "Kết nửa dừng ở V, kết biến cách đi từ IV về I.",
            "Cuối câu, thử thay I sau V bằng vi để nghe kết tránh.",
        ],
        sections: vec![
            section(
                "Ba vai trò",
                "Hợp âm có ba vai trò. Chủ là chỗ nghỉ: I, và nhẹ hơn là vi, iii. \
                 Hạ át là lúc rời đi: IV và ii. \
                 Át là lúc căng nhất, muốn về chủ: V và vii°. \
                 Ở đây tay trái đánh nốt gốc, tay phải dùng thể đảo để ít phải dời, thành một vòng chủ, hạ át, át, chủ.",
                two_hands(&[("C3+C4+E4+G4", "I"), ("F3+C4+F4+A4", "IV"), ("G3+B3+D4+G4", "V"), ("C3+C4+E4+G4", "I")]),
            ),
            section(
                "Kết trọn",
                "Chỗ câu nhạc dừng lại gọi là kết. \
                 V về I ở cuối câu là kết chính cách. Để kết trọn, cả hai hợp âm phải ở thể gốc và nốt cao nhất khi về I phải là âm chủ. Nếu thiếu một điều kiện, đó là kết chính cách không hoàn toàn. \
                 Dùng V7 thay cho V thì sức kéo còn mạnh hơn.",
                two_hands(&[("G3+D4+G4+B4", "V"), ("C3+E4+G4+C5", "I")]),
            ),
            section(
                "Kết nửa",
                "Dừng lại ở V là kết nửa, nghe như dấu phẩy hoặc một câu hỏi. \
                 Người nghe biết là còn nữa.",
                two_hands(&[("C3+E4+G4+C5", "I"), ("G3+D4+G4+B4", "V")]),
            ),
            section(
                "Kết biến cách",
                "IV về I là kết biến cách, êm và nhẹ hơn kết trọn. \
                 Đó là chữ “A-men” ở cuối các bài thánh ca.",
                two_hands(&[("F3+F4+A4+C5", "IV"), ("C3+E4+G4+C5", "I")]),
            ),
            section(
                "Kết tránh",
                "Tai chờ V về I, nhưng bản nhạc lại đi sang vi: đó là kết tránh. \
                 Am có hai nốt chung với C, nên nghe bất ngờ mà không lạc. \
                 Người viết dùng nó để kéo dài câu nhạc thêm một đoạn.",
                two_hands(&[("G3+B3+D4+G4", "V"), ("A3+C4+E4+A4", "vi")]),
            ),
        ],
        guide: vec![
            left(
                "Nốt gốc của ba vai trò bằng tay trái: chủ, hạ át, át, rồi về chủ.",
                "C3=5 F3=2 G3=1 C3=5",
            ),
            right(
                "Kết trọn: ngón 3 ở yên trên Sol. Ngón 1 lên Mi, ngón 5 lên Đô, chỉ nửa cung từ Si.",
                "D4+G4+B4=135/2 E4+G4+C5=135/2",
            ),
            right(
                "Kết biến cách: ngón 5 giữ Đô. Hai nốt dưới cùng lùi một phím, từ Fa và La xuống Mi và Sol.",
                "F4+A4+C5=135/2 E4+G4+C5=125/2",
            ),
            right(
                "Kết tránh: cả ba ngón cùng nhích lên một phím trắng, từ Sol trưởng sang La thứ. \
                 Đánh thử V về I trước đó, Si–Rê–Sol rồi Đô–Mi–Sol, để nghe chỗ bị đánh lừa.",
                "B3+D4+G4=125/2 C4+E4+A4=125/2",
            ),
        ],
    }
}

pub fn progressions() -> Lecture {
    Lecture {
        id: "progressions",
        part: HARMONY,
        title: "Vòng hợp âm và nối hợp âm",
        about: "Những vòng hay gặp, và cách chuyển tay cho mượt",
        summary: [
            "Đọc vòng bằng bậc để chuyển sang giọng khác.",
            "Giữ nốt chung và chọn thể đảo để tay di chuyển ít hơn.",
            "Trong Đô trưởng, ii–V–I có thể chơi bằng Dm7, G7 và Cmaj7.",
        ],
        sections: vec![
            section(
                "Vòng I, V, vi, IV",
                "Vòng hợp âm là một chuỗi hợp âm lặp đi lặp lại dưới giai điệu. \
                 I, V, vi, IV là vòng quen thuộc nhất của nhạc pop. \
                 Ở Đô trưởng đó là C, G, Am, F, tay trái đánh nốt gốc.",
                two_hands(&[("C3+C4+E4+G4", "I"), ("G3+B3+D4+G4", "V"), ("A3+C4+E4+A4", "vi"), ("F3+C4+F4+A4", "IV")]),
            ),
            section(
                "Vòng I, vi, IV, V",
                "Bắt đầu từ chủ, nốt gốc đi Đô, La, Fa rồi dừng ở át là Sol, nên cứ hết vòng là muốn quay lại từ đầu. \
                 Rất nhiều bản tình ca xưa dùng vòng này.",
                two_hands(&[("C3+C4+E4+G4", "I"), ("A3+C4+E4+A4", "vi"), ("F3+C4+F4+A4", "IV"), ("G3+B3+D4+G4", "V")]),
            ),
            section(
                "Vòng ii, V, I",
                "Đi từ hạ át sang át rồi về chủ, mỗi bước nốt gốc xuống một quãng 5, hoặc lên một quãng 4 cũng đến đúng nốt ấy. \
                 Đây là xương sống của nhạc jazz, thường chơi bằng hợp âm bảy: Dm7, G7, Cmaj7. \
                 Thêm vi ở đầu thì thành vi, ii, V, I, vẫn đi theo vòng quãng 5.",
                two_hands(&[("D3+D4+F4+A4+C5", "Dm7"), ("G3+D4+F4+G4+B4", "G7"), ("C3+C4+E4+G4+B4", "Cmaj7")]),
            ),
            section(
                "Nối hợp âm",
                "Nếu hợp âm nào cũng ở thể gốc thì tay phải nhảy xa và tiếng nghe giật. \
                 Hãy giữ yên nốt chung, đưa các nốt còn lại đến phím gần nhất. \
                 Cùng là C, F, G, C: ở hình đầu mọi hợp âm ở thể gốc nên tay nhảy, ở hình sau nối bằng thể đảo. \
                 Bấm Nghe thử để nghe hình đầu rồi đến hình sau.",
                {
                    let jumping = [("C4+E4+G4", "C"), ("F4+A4+C5", "F"), ("G4+B4+D5", "G"), ("C4+E4+G4", "C")];
                    let joined = [("C4+E4+G4", "C"), ("C4+F4+A4", "F/C"), ("B3+D4+G4", "G/B"), ("C4+E4+G4", "C")];
                    let mut drawings = vec![stacked(0, &jumping), stacked(0, &joined)];
                    drawings.extend(keyboards(&[jumping, joined].concat()));
                    (drawings, heard_chords([jumping, joined].concat().iter().map(|c| c.0)))
                },
            ),
        ],
        guide: vec![
            right(
                "C, F rồi G, nối cho mượt. Từ C sang F ngón 1 giữ Đô, từ F sang G cả bàn tay chỉ lùi nhẹ xuống.",
                "C4+E4+G4=135/2 C4+F4+A4=135/2 B3+D4+G4=125/4",
            ),
            right(
                "Vòng I, V, vi, IV: tay gần như đứng yên suốt bốn hợp âm. Đánh chậm, chuyển đúng phách.",
                "C4+E4+G4=135/2 B3+D4+G4=125/2 C4+E4+A4=135/2 C4+F4+A4=135/2",
            ),
            left(
                "Nốt gốc của vòng ấy bằng tay trái: Đô, Sol, La, Fa, mỗi nốt hai phách. \
                 Khi đã quen, ghép với tay phải ở đoạn trước: hai tay cùng xuống ở phách 1 và phách 3. \
                 Tập từng cặp hợp âm thật chậm rồi mới chơi cả vòng.",
                "C3=5/2 G3=2/2 A3=1/2 F3=3/2",
            ),
            left(
                "Đệm kiểu Alberti: rải hợp âm theo thứ tự thấp, cao, giữa, cao bằng móc đơn. \
                 Đếm “1 và 2 và 3 và 4 và”.",
                "C3=5/.5 G3=1/.5 E3=3/.5 G3=1/.5 C3=5/.5 G3=1/.5 E3=3/.5 G3=1/.5",
            ),
        ],
    }
}

pub fn beyond() -> Lecture {
    Lecture {
        id: "beyond-the-key",
        part: HARMONY,
        title: "Nốt ngoài hợp âm, hợp âm mượn và chuyển giọng",
        about: "Bước ra khỏi giọng rồi quay về",
        summary: [
            "Nốt lướt nối hai nốt, nốt thêu rời rồi trở về cùng một nốt.",
            "Hợp âm mượn có thể đến từ giọng cùng tên.",
            "Át phụ có thể làm nổi một hợp âm mà chưa đổi hẳn âm chủ.",
        ],
        sections: vec![
            section(
                "Nốt lướt và nốt thêu",
                "Giai điệu không chỉ dùng nốt của hợp âm. \
                 Nốt lướt đi ngang qua giữa hai nốt hợp âm, như Rê giữa Đô và Mi. \
                 Nốt thêu rời một nốt sang phím bên cạnh rồi trở lại, như Mi, Fa, Mi. \
                 Chúng thường rơi vào phách nhẹ nên không làm mờ hợp âm. \
                 Tiếng mẫu có thêm hợp âm C do tay trái giữ, để nghe ra nốt nào nằm ngoài.",
                (vec![written(0, "C4 D4 E4 F4 E4", &["Đô", "lướt", "Mi", "thêu", "Mi"])], heard("C4 D4 E4 F4 E4").map(|s| s.over(&chord("C3+E3+G3")))),
            ),
            section(
                "Nốt treo",
                "Nốt treo là nốt của hợp âm trước được giữ lại khi hợp âm đã đổi. \
                 Fa của hợp âm F còn ngân trên nền C, nghe chỏi, rồi mới xuống Mi. \
                 Khác với nốt lướt, nó rơi vào phách mạnh, vì vậy nghe rất da diết. \
                 Ba nốt Đô, Fa, Sol ấy chính là Csus4; tiếng mẫu đánh lại Fa cho dễ nghe.",
                progression(0, &[("C4+F4+A4", "F/C"), ("C4+F4+G4", "treo"), ("C4+E4+G4", "C")]),
            ),
            section(
                "Hợp âm mượn",
                "Đang ở Đô trưởng, có thể mượn một hợp âm của Đô thứ, giọng cùng tên. \
                 Hay gặp nhất là iv, Fm, thay cho F: chỉ một nốt La hạ xuống La♭. \
                 Câu nhạc tối đi trong chốc lát rồi sáng lại khi về C.",
                progression(0, &[("C4+E4+G4", "C"), ("C4+F4+A4", "F/C"), ("C4+F4+Ab4", "Fm/C"), ("C4+E4+G4", "C")]),
            ),
            section(
                "Át phụ",
                "Bảy át kéo về hợp âm nằm dưới nó một quãng 5, dù hợp âm ấy không phải là chủ. \
                 D7 kéo về G, nên trước G ta đặt D7 để làm nổi bật G. \
                 D7 gọi là át của V, viết V7/V: gạch chéo giữa hai số La Mã nghĩa là “của”, không phải nốt trầm như ở C/E. \
                 Dấu hiệu nhận ra là một dấu hoá lạ, ở đây là Fa♯.",
                progression(
                    0,
                    &[("C4+E4+G4", "I"), ("C4+D4+F#4+A4", "V7/V"), ("B3+D4+G4", "V"), ("C4+E4+G4", "I")],
                ),
            ),
            section(
                "Chuyển giọng",
                "Chuyển giọng là đổi hẳn sang một nốt chủ mới. \
                 Cách êm nhất là đi qua một hợp âm có trong cả hai giọng: Am là vi của Đô trưởng, cũng là ii của Sol trưởng. \
                 D7 rồi G có thể chỉ làm nổi bật Sol trong chốc lát. Nghe thêm C, D7 rồi G ở thể gốc để cảm nhận Sol đã thành chỗ nghỉ. \
                 Nếu bản nhạc ở lại đó lâu, hoá biểu cũng được đổi theo.",
                progression(
                    0,
                    &[("C4+E4+G4", "C"), ("C4+E4+A4", "Am/C"), ("C4+D4+F#4+A4", "D7/C"), ("B3+D4+G4", "G/B"),
                      ("C4+E4+G4", "C"), ("D4+F#4+A4+C5", "D7"), ("G4+B4+D5", "G")],
                ),
            ),
        ],
        guide: vec![
            right(
                "Nốt lướt Rê, rồi nốt thêu Fa. Đánh Đô và Mi rõ hơn một chút, Rê và Fa nhẹ hơn.",
                "C4=1 D4=2 E4=3 F4=4 E4=3/4",
            ),
            right(
                "F, Fm rồi C: ngón 5 lùi từ La xuống La♭, rồi xuống Sol. Nghe nốt cao nhất của mỗi hợp âm, mỗi lần xuống nửa cung.",
                "C4+F4+A4=135/2 C4+F4+Ab4=135/2 C4+E4+G4=135/4",
            ),
            right(
                "Chuyển sang Sol trưởng: Am, D7 bỏ nốt La, rồi G. Ngón 4 đánh Fa♯, rồi ngón 5 đánh Sol ngay trên nó: đó là lúc về nhà mới.",
                "C4+E4+A4=125/2 C4+D4+F#4=124/2 B3+D4+G4=125/4",
            ),
            left(
                "Nốt gốc của đoạn chuyển giọng: Đô, La, Rê, Sol.",
                "C3=5 A3=1 D3=4 G3=1",
            ),
        ],
    }
}
