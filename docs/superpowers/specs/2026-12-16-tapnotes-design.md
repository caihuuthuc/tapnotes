# TapNotes: bản thiết kế

Ngày: 2026-12-16, sửa 2026-12-18. Trạng thái: đã duyệt 2026-12-18 (cả mục 3 và 9 sửa lại).

Ký hiệu: **[Bạn]** là điều bạn đã nói hoặc đã chọn. **[Đề xuất]** là điều tôi tự quyết, bạn sửa được.

## 1. Mục đích

- **[Bạn]** Mobile app để tập hai tay độc lập, đúng nhịp, và quen đọc ký hiệu trường độ.
- **[Bạn]** Desktop app để soạn bài, rồi xuất ra file cho mobile app nhập vào.

## 2. Phạm vi

**Có trong bản đầu**
- Màn hình chia đôi: trái cho tay trái, phải cho tay phải. **[Bạn]**
- Chọn tempo. **[Bạn]**
- Bài tập có sẵn và tự soạn bài. **[Bạn]**
- Lưu bài bằng SQLite, nhập và xuất được. **[Bạn]**
- Mobile app chạy trên Android, desktop app chạy trên Windows. **[Bạn]**
- Mobile app chấm đúng sai. Người tập gõ lên màn hình điện thoại. **[Bạn]**

**Không có**
- Soạn bài trên điện thoại. **[Đề xuất]**, theo mục 1.
- Màn hình Tập trên máy tính. **[Bạn]**
- Lưu lịch sử điểm. **[Đề xuất]**
- Micro, MIDI, cao độ, tài khoản, server, bản web, iPhone, tự đồng bộ giữa các máy, đưa lên Google Play. **[Đề xuất]**

**Coi là thất bại nếu**
- Nốt sáng lệch với tiếng đến mức nhận ra được.
- Nhịp trôi dần khi chạy lâu.
- Người tập phải đảo mắt liên tục mới theo được hai tay.
- Gõ đúng mà bị chấm sai, vì độ trễ của máy không được bù.

## 3. Các cách đã cân nhắc

| Cách | Được | Mất |
|---|---|---|
| **A. Lõi Rust dùng chung + egui trên máy tính + Kotlin/Jetpack Compose trên Android (bạn chọn)** | Quy tắc bài, chấm điểm, âm thanh và SQLite chỉ viết một lần. Trên Android, tiếng trễ thấp (AAudio) và thời điểm chạm chính xác. | Hai bộ giao diện. Có thêm Kotlin. Build phức tạp hơn. |
| B. Slint cho cả hai máy | Gần như toàn Rust, một bộ giao diện | Có thể không lấy được timestamp chạm và chưa chắc nhận nhiều ngón, phải chạy thử mới biết |
| C. Tauri 2 | Một bộ code, ít việc nhất | Tiếng phát qua WebView trên Android trễ hơn và trễ không đều, làm chấm điểm kém chính xác |

Ban đầu đã duyệt C. Bạn đổi sang A vì muốn viết native, và vì độ chính xác khi chấm điểm là tiêu chí quan trọng nhất.

**[Bạn]** Bản Windows chỉ có Soạn bài. Bản Android có Tập và chấm điểm, không có Soạn bài.

Cách hiển thị: bạn chọn **bản nhạc đứng yên, nốt sáng lên**, thay vì nốt rơi kiểu game.

## 4. Màn hình Tập (chỉ trên điện thoại)

```
 Bài: [Nốt đen & móc đơn ▾]  Tempo [–] 80 [+]  [▶ Chạy]  [x] Chấm điểm
 Âm: [x] Metronome  [x] Tay trái  [x] Tay phải
┌───── TAY TRÁI ─────┬───── TAY PHẢI ─────┐
│  ♩   [♩]   ♩   ♩   │  ♫   [♪]♪   ♩   ♩  │
│  1    2    3   4   │  1 & [2]&   3   4  │
└────────────────────┴────────────────────┘
```

- Bấm nút Chạy để chạy và dừng. Mỗi lần chạy bắt đầu từ đầu bài.
- Đếm vào đúng 1 ô nhịp, hiện số phách thật lớn. Sau đó bài lặp đến khi dừng, không đếm lại giữa các vòng.
- Khi đếm vào, metronome luôn kêu, kể cả lúc đang tắt.
- **[Bạn]** Nốt đang vang thì sáng và to hơn trong suốt trường độ của nó. Nốt liền trước và liền sau to hơn các nốt khác. Dấu lặng sáng mờ hơn.
- Đầu mỗi nốt, cả nửa màn hình của tay đó nháy nhẹ khoảng 120 ms. Dấu lặng không nháy.
- Hai tay dùng hai màu khác nhau. Phách 1 của metronome có tiếng cao hơn.
- Tempo 40–200 BPM, tính theo nốt đen. Đổi được khi đang chạy, vị trí trong bài giữ nguyên.
- Mỗi bài có tempo gợi ý. Chọn bài thì tempo về mức đó.
- Đổi bài khi đang chạy thì dừng.
- Bài dài thì xuống dòng theo ô nhịp. Hai nửa luôn xuống dòng ở cùng một ô.
- Nốt to lên không được làm xê dịch các nốt khác hay làm xuống dòng lại.

**Riêng cho điện thoại**
- Khóa màn hình ngang để giữ hai nửa trái phải.
- Màn hình không tự tắt khi đang chạy.
- App bị đưa xuống nền thì dừng. Mở lại thì bấm Chạy để bắt đầu lại.
- Nút đủ lớn để chạm bằng ngón tay.
- Khi đang chạy, chạm vào vùng nốt không cuộn, không phóng to và không bấm nhầm nút.

![Màn hình tập bài Hai tay luân phiên trên Android, với nốt tay phải sáng ở phách 2.](../../images/android-practice.png)

## 5. Chấm điểm (chỉ trên điện thoại)

- **[Bạn]** Gõ lên màn hình: chạm vào nửa trái tính cho tay trái, nửa phải tính cho tay phải. **[Đề xuất]** Chạm ở đâu trong nửa đó cũng được, và nhận nhiều ngón cùng lúc.
- Bật bằng công tắc "Chấm điểm" cạnh nút Chạy, mặc định bật. Các lần chạm lúc đếm vào không tính.
- Mỗi lần chạm được ghép với nốt gần nhất chưa được ghép của tay đó. Khoảng ghép tối đa ±120 ms, nhưng không quá nửa khoảng cách tới nốt kề bên.

| Kết quả | Điều kiện | Hiển thị dưới nốt |
|---|---|---|
| Đúng | lệch ≤ 40 ms | xanh lá |
| Sớm / Muộn | lệch 40–120 ms | vàng, kèm số ms |
| Bỏ lỡ | qua khoảng ghép mà chưa chạm | đỏ |
| Thừa | chạm không ghép được nốt nào, kể cả trong dấu lặng | dấu × đỏ tại chỗ chạm |

- Màu kết quả của vòng trước được xóa khi bài lặp sang vòng mới.
- Cuối mỗi vòng hiện phần trăm "Đúng" của từng tay và số lần thừa. Không lưu lại.
- Ngưỡng 40 / 120 ms là **[Đề xuất]**, sẽ chỉnh sau khi bạn thử thật.

**Bù độ trễ:** điện thoại phát tiếng và nhận chạm đều có độ trễ. Nếu không bù, gõ đúng cũng bị chấm muộn.
- Nút "Đo độ trễ": app gõ 8 phách đều, bạn chạm theo. App lấy độ lệch trung bình (bỏ 2 phách đầu) làm giá trị bù cho máy đó.
- Thanh trượt -100 đến +500 ms để chỉnh tay. Giá trị này vừa dời hình so với tiếng, vừa bù khi chấm. App nhớ giá trị trên từng máy.
- Nếu chưa từng đo, lần đầu bật chấm điểm app nhắc đo.

![Màn hình đo độ trễ trên Android ở phách thứ 5 trong 8 phách.](../../images/android-latency.png)

*Trong giao diện dự kiến, dòng «Phách 5 / 8» thể hiện tiến độ đo. Ký hiệu nhịp 5/8 phía trên là chi tiết thừa của ảnh minh họa.*

## 6. Bài học

**Dữ liệu một bài:** tên, loại nhịp (2/4, 3/4, 4/4), số ô nhịp (1–8), tempo gợi ý, dãy nốt tay trái, dãy nốt tay phải.

**Đơn vị thời gian:** 12 tick cho một nốt đen, toàn số nguyên để không có sai số cộng dồn.

| Trường độ | Tick |
|---|---|
| Tròn | 48 |
| Trắng chấm | 36 |
| Trắng | 24 |
| Đen chấm | 18 |
| Đen | 12 |
| Móc đơn chấm | 9 |
| Móc đơn | 6 |
| Chùm ba móc đơn | 4 + 4 + 4 |
| Móc kép | 3 |

Quy tắc:
- Mỗi phần tử là nốt hoặc dấu lặng.
- Mỗi ô nhịp của mỗi tay phải đầy đúng: 24, 36 hoặc 48 tick.
- Nốt không vượt qua vạch nhịp. Bản đầu không có dấu nối.
- Chùm ba luôn đi đủ 3 phần tử và bắt đầu ở đầu phách. Từng phần tử có thể là dấu lặng.

**Số đếm dưới nốt:** phách `1 2 3 4`, móc đơn thêm `&`, móc kép là `1 e & a`, chùm ba là `1 la li`.

**12 bài có sẵn, từ dễ đến khó:**
1. Nốt đen, hai tay cùng lúc
2. Nốt tròn và nốt trắng
3. Trái nốt trắng, phải nốt đen
4. Dấu lặng đen
5. Hai tay luân phiên
6. Trái nốt đen, phải móc đơn
7. Nhịp 3/4: trái phách 1, phải phách 2 và 3
8. Đen chấm và móc đơn
9. Móc kép
10. Đảo phách
11. Chùm ba
12. 3 chọi 2: trái 2 móc đơn, phải chùm ba

Bài có sẵn có trên cả hai máy, không sửa hay xóa được. Trên máy tính, bấm "Sao chép để sửa" để tạo bản riêng.

## 7. Soạn bài (chỉ trên máy tính)

- Màn hình vẫn chia đôi như lúc tập. Bấm vào nửa nào thì soạn tay đó.
- Thanh công cụ có các trường độ, nút chuyển nốt/lặng và nút chùm ba.
- Bấm một trường độ để thêm vào cuối dãy của tay đang chọn. Trường độ không vừa phần còn lại của ô nhịp thì nút bị mờ.
- Bấm vào một nốt đã có để đổi nốt thành lặng hoặc ngược lại. "Xóa nốt cuối" bỏ phần tử cuối; chùm ba bị bỏ cả nhóm.
- Nút "Nghe thử" phát bài đang soạn với metronome và tempo gợi ý, nốt sáng theo tiếng như lúc tập. Không đếm vào, không chấm điểm, phát một lần rồi dừng. **[Đề xuất]**
- Khi lưu, phần còn trống tự điền dấu lặng. Tên bài không được trống hay trùng.
- Đổi loại nhịp hoặc giảm số ô nhịp làm mất nốt thì app hỏi trước.
- Thoát khi chưa lưu thì app hỏi trước. Xóa bài cũng hỏi trước.

![Màn hình soạn bài trên Windows, tay trái chơi nốt đen và tay phải chơi móc đơn.](../../images/windows-editor.png)

## 8. Lưu và chia sẻ

- Mỗi máy có một file `tapnotes.db`. Máy tính: `%APPDATA%\TapNotes\tapnotes.db`. Android: thư mục dữ liệu riêng của app. SQLite đóng kèm trong app.
- Bài có sẵn nằm trong code, không nằm trong SQLite. Nhờ vậy bản mới sửa bài có sẵn mà không đụng dữ liệu của bạn.
- Máy tính: "Xuất bài" ghi bài đang chọn ra một file `.tapnotes` (JSON, có số phiên bản định dạng).
- Điện thoại: "Nhập bài" mở trình chọn file của Android. File có thể đến từ Zalo, email, Drive hoặc cáp USB.
- Điện thoại: bài nhập vào xóa được (có hỏi trước), không sửa được.
- Khi nhập, app kiểm tra toàn bộ quy tắc ở mục 6 trước khi lưu. File hỏng hoặc phiên bản mới hơn app thì báo lỗi rõ ràng và không lưu gì.
- Trùng tên khi nhập thì thêm `(2)`, không ghi đè bài cũ.
- Trên Android, gỡ app là mất bài đã nhập. Bản gốc vẫn nằm trên máy tính.

## 9. Cách làm

**Cấu trúc** trong `D:\GitHub\tapnotes`:

| Phần | Công nghệ | Việc |
|---|---|---|
| `core/` | Rust | Quy tắc bài học, 12 bài có sẵn, số đếm, tính vị trí nốt để vẽ, chấm điểm, SQLite (`rusqlite` bundled), đọc và ghi file `.tapnotes` (`serde_json`), bộ máy âm thanh (`cpal`; Android dùng AAudio). Không biết gì về giao diện. |
| `desktop/` | Rust, `eframe`/egui | App soạn bài trên Windows. Hộp thoại lưu file dùng `rfd`. Ghi log bằng `applog`. |
| `ffi/` | Rust, UniFFI | Bọc `core` thành thư viện `.so` cho Android, sinh code Kotlin tự động. |
| `android/` | Kotlin, Jetpack Compose, Gradle | App tập trên Android. Chỉ lo màn hình, chạm, trình chọn file, khóa màn hình ngang, giữ màn hình sáng. |

**Nguyên tắc**
- `core` là nơi duy nhất quyết định bài có hợp lệ hay không, và là nơi duy nhất chấm điểm. Kotlin và egui không tự kiểm tra hay tự chấm.
- **Âm thanh là đồng hồ gốc.** Vị trí trong bài tính từ số mẫu âm thanh đã phát, theo timestamp mà `cpal` báo cho từng khối âm thanh. Giao diện hỏi `core` "bây giờ đang ở tick nào", trừ độ trễ thiết bị và giá trị bù. Giao diện không tự đếm giờ.
- **Thời điểm chạm** lấy từ timestamp của `MotionEvent`, không lấy lúc code xử lý xong. Kotlin gửi timestamp đó cho `core`; `core` đổi sang đồng hồ âm thanh rồi chấm. Hai đồng hồ phải cùng gốc (monotonic). Bản thử ở bước 1 xác nhận điều này trên máy thật.
- Chấm điểm là hàm thuần: nhận danh sách nốt và danh sách lần chạm, trả kết quả. Test được mà không cần màn hình hay âm thanh.
- `core` tính sẵn vị trí từng nốt, vạch nhịp, số đếm, chỗ xuống dòng. egui và Compose chỉ vẽ theo, nên hai app hiện bài giống nhau.
- Đường dẫn file dữ liệu do mỗi app truyền vào `core`.
- **Log, chỉ trên máy tính** **[Bạn]**: `desktop` dùng crate `applog` (`D:\GitHub\applog-crate`, khai báo bằng path). `core` không ghi log, nên bản Android không kéo theo `applog`; lỗi từ `core` trả về cho `desktop` ghi.
  - Trước `applog::init()`, `desktop` chuyển thư mục làm việc sang `%APPDATA%\TapNotes`. Lý do: `applog` tìm `applog.conf` và tạo `logs/` theo thư mục làm việc, mà mở từ shortcut thì thư mục đó có thể không ghi được.
  - Ghi log khi: mở app, mở hoặc tạo SQLite, lưu, xóa, xuất bài, và mọi lỗi (SQLite, âm thanh, ghi file).
  - Có test `applog::assert_unique_ids("src")` trong `desktop`.
- Android dùng Logcat cho phần Kotlin. `core` không ghi gì ra Logcat.
- Nhập file trên Android: Kotlin mở trình chọn file, đọc nội dung, gửi chuỗi JSON cho `core` kiểm tra và lưu.
- Ba loại tiếng được tạo bằng code, không cần file âm thanh.
- Không mở được thiết bị âm thanh, hoặc thiết bị bị rút khi đang chạy: dừng và báo lỗi.
- Không mở được SQLite: báo lỗi, vẫn tập được bài có sẵn. Không tự xóa hay tạo lại file dữ liệu.
- Nốt nhạc vẽ bằng hình, không phụ thuộc font. Font chữ phải hiện đủ dấu tiếng Việt.
- Test tự động trong `core` cho: kiểm tra bài hợp lệ, 12 bài có sẵn đều hợp lệ, số đếm, đổi tick sang thời gian, đổi tempo khi đang chạy, chấm điểm (đúng, sớm, muộn, bỏ lỡ, thừa, nốt sát nhau ở tempo nhanh), lưu rồi đọc lại, nhập file hỏng.

**Thứ tự làm**
1. Bản thử trên điện thoại thật, đi đủ đường Kotlin → UniFFI → `core` → AAudio: metronome, một nốt sáng và chạm để đo độ lệch. Bạn xác nhận hình khớp tiếng và độ lệch đo được hợp lý rồi mới làm tiếp.
2. Quy tắc bài học, bài có sẵn, màn hình Tập.
3. Chấm điểm và đo độ trễ trên điện thoại.
4. SQLite và soạn bài trên máy tính.
5. Xuất file trên máy tính, nhập file trên điện thoại.
6. Đóng gói bộ cài Windows và file `.apk` đã ký. Khóa ký do bạn tạo và giữ, không đưa vào git. Mất khóa thì không cập nhật đè lên bản đã cài được.

**Công cụ:** Android Studio đã cài, có JDK và Kotlin. Còn cần NDK, Rust target cho Android, `cargo-ndk`. Điện thoại bật "Gỡ lỗi USB".

## 10. Để người viết code quyết

Màu cụ thể, kích thước nốt, âm sắc, cách chia file nguồn, câu chữ thông báo.
