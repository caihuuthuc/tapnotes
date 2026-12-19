# App web TapNotes (Leptos CSR) — thiết kế

Ký hiệu: **[Bạn]** là điều bạn đã nói hoặc chọn. **[Đề xuất]** là điều tôi tự quyết, bạn sửa được.

## Mục đích

**[Bạn]** Tập nhịp để tập piano. Bài soạn trên app desktop, tập ở bất cứ máy nào (điện thoại là chính) chỉ bằng một đường link, không cài, không tài khoản. App chấm độ lệch khi gõ, tính bằng ms.

Hiện app Android chỉ là bản thử (đo độ lệch với một metronome), còn `web/` mới chơi được bài có sẵn mà chưa chấm điểm, chưa nhập bài. **[Bạn]** Cả hai đều chưa hoàn thiện, nên làm một app web đầy đủ, viết bằng Rust (Leptos, render phía trình duyệt) và thay cho cả hai.

## Mục tiêu

- **[Bạn]** Một app web tĩnh, mở link là dùng. Không có server.
- **[Bạn]** Nhập bài từ file `.tapnotes` (do app desktop xuất) ngay trong trình duyệt. Bài lưu trên máy đang dùng.
- **[Bạn]** Chấm độ lệch từng lần gõ bằng ms (sớm hay trễ).
- **[Bạn]** Viết bằng Rust, dùng Leptos CSR, dùng lại `tapnotes-core`.
- **[Đề xuất]** Giữ những gì `web/` đang có: danh sách bài, chỉnh BPM 40–200, đếm ngược 3-2-1, vẽ nốt hai tay (không khuông), sáng nốt đang chạy.
- **[Đề xuất]** Hai ô gõ, nửa màn hình trái là tay trái, nửa phải là tay phải, chấm riêng từng tay. Điện thoại cầm hai ngón cái hợp với cách này; trên máy tính có phím thay thế (ví dụ `F` và `J`).
- **[Bạn]** Hiệu chỉnh độ trễ tự động. **[Đề xuất]** Mặc định app tự lấy độ trễ phát từ trình duyệt (`outputLatency` + `baseLatency`) và ghi "tự động (ước lượng)". Trình duyệt không biết độ trễ chạm và không báo đúng khi dùng tai nghe Bluetooth, nên vẫn có nút hiệu chỉnh tay (gõ theo một chuỗi click, lấy độ lệch trung vị) để thay thế giá trị tự động. Giá trị tay lưu theo máy.
- **[Đề xuất]** Cài được như app (PWA) và chạy offline sau lần mở đầu. => đồng ý
- **[Đề xuất]** Màn kết quả sau mỗi lần chạy: độ lệch trung bình mỗi tay, từng nốt sớm/trễ bao nhiêu ms, số nốt bị bỏ và số lần gõ thừa. => đồng ý

## Không làm

- Không tài khoản, không server, không đồng bộ giữa các máy. Muốn có bài trên máy khác thì nhập file lại.
- Không soạn bài trên web. Soạn vẫn ở desktop.
- Không lưu lịch sử điểm giữa các lần tập (chưa ai yêu cầu). Kết quả chỉ hiện sau mỗi lần chạy.
- Chưa xoá app Android. Khi bản web dùng được thì quyết định riêng.
- Chưa giữ màn hình sáng khi đang chạy (Android có), chưa dùng Wake Lock.

## Chống hiểu sai

Số ms sai nhưng trông như thật là thất bại tệ nhất của app này. Vì vậy: nếu độ trễ chỉ là ước lượng tự động, màn kết quả ghi "độ trễ ước lượng"; nếu trình duyệt không báo gì (Safari) và chưa hiệu chỉnh tay, ghi rõ "chưa hiệu chỉnh, số ms có thể lệch cả chục ms". Không bao giờ giấu điều đó.

## Các cách làm đã cân nhắc

1. **[Bạn chọn]** Leptos CSR, build bằng `trunk`. Một ngôn ngữ, dùng `core` trực tiếp (không cầu JSON), signal hợp với việc cập nhật nốt đang sáng theo từng khung hình, file WASM nhỏ.
2. HTML/JS thuần + WASM (hướng hiện tại). Ít công cụ nhất, nhưng bạn muốn Rust.
3. TypeScript + Vite. Có type check, nhưng thêm Node và vẫn là hai ngôn ngữ.
4. Dioxus. Mạnh khi chung code với app native, mà ở đây không cần.

Lưu bài: **[Đề xuất]** dùng `localStorage` (bài chỉ vài KB, giới hạn 5 MB chứa được hàng nghìn bài) thay cho IndexedDB đã nói lúc đầu, vì không cần API bất đồng bộ. Ghi chú `shortcut:` trong code: đổi sang IndexedDB nếu dữ liệu vượt hạn mức.

## Thiết kế

### Cấu trúc

- `web/` thành crate Leptos CSR (`cdylib` + `index.html` cho `trunk`). Phụ thuộc `tapnotes-core` với `default-features = false`, giống hiện tại. `web/main.js` và cầu JSON (`lessons()`, `render()` qua wasm-bindgen) bị thay bằng component Rust. `web/style.css` giữ lại và chỉnh nếu cần.
- **[Đề xuất]** `scripts/build-web.ps1` đổi sang gọi `trunk serve` / `trunk build --release`. README cập nhật. => đồng ý
- **[Đề xuất]** Xoá `server/` (chỉ là trang "Hello", web đã là tĩnh) và bỏ khỏi workspace. => đồng ý
- Phần dựng âm thanh cả bài thành mẫu (`render`) chuyển nguyên vào crate `web` như hiện tại.

### Màn hình

**[Bạn]** Một màn hình chính, theo hình vẽ tay của bạn (màn nằm ngang):

```
┌────┐
│ ≡  │                 │
└────┘                 │
   ┌───────────────┐   │   ┌───────────────┐
   │ nốt tay trái  │   │   │ nốt tay phải  │
   └───────────────┘   │   └───────────────┘
```

- Màn chính **chỉ hiện nốt nhạc**. Nửa trái là tay trái, nửa phải là tay phải, ngăn giữa bằng một đường dọc màu đen (sửa 2026-12-19: chỉ dài nửa màn hình, quanh khu vực nốt). Màu cam và vàng trong hình chỉ để phân biệt khi vẽ, không phải màu giao diện.
- Góc trên trái có nút ba gạch mở ngăn điều hướng, chứa BPM, chọn bài, thêm bài, hiệu chỉnh độ trễ và các thứ tương tự.
- **[Đề xuất]** Hai nửa này chính là hai ô gõ, nên nốt nào ở nửa nào thì gõ ở nửa đó. => đồng ý
- **[Bạn]** Nốt vẽ trên một hàng ngang, không có dòng kẻ khuông, không có khoá. Chỉ thấy nhịp, không thấy cao độ. Cao độ vẫn có trong bài và vẫn được phát ra tiếng khi nghe thử.
- **[Bạn]** Nút Chạy/Dừng nằm ngoài màn chính, cạnh nút ba gạch.
- **[Đề xuất]** Port phần vẽ nốt, dấu lặng, dấu chấm, cờ, nốt chùm ba từ `main.js` sang component Leptos, bỏ phần dòng kẻ và khoá, cho mọi nốt cùng một độ cao. => đồng ý

Trong ngăn điều hướng:
- **BPM** 40–200: **[Bạn]** nút cộng/trừ theo bước 10 (40 → 50 → 60…) và ô nhập tay. **[Đề xuất]** ô nhập tay nhận mọi số nguyên trong 40–200 (ví dụ 85); ngoài khoảng thì kẹp về 40 hoặc 200 (`clamp_bpm` của `core`). Nút cộng/trừ từ 85 nhảy tới 90, 80 (làm tròn tới bội của 10).
- **Bài**: bài có sẵn, bài đã nhập, "Thêm bài" (chọn file `.tapnotes`), xoá bài đã nhập. Lỗi file hiện đúng thông điệp tiếng Việt của `FileError`. Trùng tên thì đổi bằng `unique_name`. => BPM theo bước nhảy 10, nhảy từ 40 -> 50, cho nút cộng trừ và nhập tay 
- **Hiệu chỉnh độ trễ**: hiện giá trị đã lưu, nút đặt lại, nút "Hiệu chỉnh tay". Bấm nút thì ngăn đóng lại và hiện một lớp phủ trên màn chính (cùng cơ chế với đếm ngược và kết quả): "Gõ theo tiếng click", 8 click đều, gõ vào nửa nào cũng được. Xong hiện "Độ trễ: X ms" với nút Lưu/Huỷ. **Không có màn hình riêng.**
- Đếm ngược 3-2-1 và màn kết quả sau khi chạy hiện đè lên màn chính.

### Chấm điểm

- **Thời điểm gõ**: lấy `PointerEvent.timeStamp` (hoặc `KeyboardEvent.timeStamp`) lúc `pointerdown`, không lấy lúc xử lý. Ô gõ dùng `touch-action: none`. Hai ngón chạm cùng lúc vào hai ô là hai sự kiện `pointerdown` riêng (mỗi ngón một `pointerId`, mỗi sự kiện có `timeStamp` riêng), nên mỗi ô gắn handler `pointerdown` của riêng nó. Không dùng `click`.
- **Quy về đồng hồ âm thanh**: dùng `AudioContext.getOutputTimestamp()` (cặp `contextTime`/`performanceTime`) để đổi mốc giờ của sự kiện sang giờ của `AudioContext`. Trừ độ trễ phát (`outputLatency` nếu máy báo, cộng độ trễ đã hiệu chỉnh). Đổi sang tick bằng `Transport` của `core`.
- **Ghép gõ với nốt**: logic thuần, nằm trong `core` (module mới `core/src/tap.rs`), test bằng `cargo test`. Mỗi nốt (không tính dấu lặng) của một tay nhận lần gõ gần nhất của tay đó, mỗi lần gõ chỉ dùng một lần. Lần gõ không ghép được là gõ thừa; nốt không có lần gõ là bỏ. Độ lệch ms tính bằng `offset_to_grid_ms` / công thức tương đương, âm là sớm.
- **Hiệu chỉnh**: độ trễ dùng để trừ lấy theo thứ tự: giá trị hiệu chỉnh tay (nếu có), rồi giá trị tự động từ trình duyệt, rồi 0. Hiệu chỉnh tay chạy 8 click đều, người dùng gõ theo, lấy trung vị độ lệch. Dùng chung đường quy đổi ở trên để số đo nhất quán.

### Kiểm thử

- Ghép gõ–nốt, trung vị hiệu chỉnh: test Rust trong `core`.
- Quy đổi thời gian, giao diện, PWA, nhập file: kiểm bằng tay trên trình duyệt máy tính và ít nhất một điện thoại thật.
- Bắt buộc thử trên iPhone (Safari) nếu có: Safari không báo `outputLatency` và có thể thiếu `getOutputTimestamp`. Nếu thiếu, dự phòng bằng `currentTime` và `performance.now()` lấy lúc bắt đầu chạy, và ghi chú giới hạn trong code.

## Việc để người xây tự quyết

- Cách chia component và file trong `web/src/`.
- Ngưỡng ghép gõ–nốt (cửa sổ tối đa quanh một nốt, ví dụ nửa khoảng cách tới nốt kế bên, tối đa vài trăm ms).
- Phím tắt gõ trên máy tính, kiểu hiển thị kết quả.
- Icon và manifest PWA (có sẵn ảnh trong `docs/images/`), chiến lược cache của service worker (cache-first cho file build).
- Phiên bản: Leptos **0.8.x** (bản ổn định mới nhất 0.8.23; 0.9 mới ở dạng rc nên không dùng), `trunk` 0.22. Xác nhận lại khi bắt đầu.

## Còn mở, cần bạn quyết sau (không chặn việc làm)

- Host ở đâu (GitHub Pages hay Cloudflare Pages hay chỗ khác). Mọi nơi chứa file tĩnh đều được; nên chốt trước khi làm PWA để đặt đúng đường dẫn gốc.
