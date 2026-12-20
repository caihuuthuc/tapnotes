# TapNotes Android (Kotlin, Compose)

Ngày: 2026-12-19. Trạng thái: chờ duyệt.

## Mục đích

App Android native viết bằng Kotlin, trông và dùng giống bản web hiện tại.
**[Đề xuất]** Lý do: một app cài hẳn trên điện thoại, đo thời điểm gõ ổn định hơn trình duyệt.

## Mục tiêu

Đủ mọi thứ bản web đang có:

- Hai nửa màn hình là hai vùng gõ, trái xanh pastel `#E3EFFF`, phải hồng pastel `#FFE5EF`, không vạch ngăn.
- Nốt đen trên nền sáng, hình nốt giống web. Cuộn theo ô nhịp: ô trước, ô hiện tại, hai ô sau, cùng cỡ, mờ dần (0.55, 1, 0.75, 0.39), trượt trong 0,5 s. Tắt hiệu ứng khi máy tắt animation.
- Nút menu, đếm 3-2-1, bảng kết quả từng tay.
- **Khác web:** không có nút Chạy/Dừng.
  - Đang dừng: chạm vào giữa màn hình để chạy; ở đó có dấu ▶ mờ.
  - Đang chạy: giữa màn hình là vùng gõ bình thường (nửa trái hoặc phải). Dừng bằng nút hoặc cử chỉ **Quay lại**.
  - **[Đề xuất]** Quay lại còn đóng menu hoặc bảng đang mở; không có gì mở và không chạy thì thoát app.
- Menu: BPM (nút ±10 và ô gõ), độ trễ, hiệu chỉnh tay, đặt lại, chọn bài, xoá bài đã thêm, thêm bài từ file `.tapnotes`.
- Nhớ bài, BPM, độ trễ và các bài đã thêm.
- Chữ tiếng Việt y như web.

## Không làm

- Không phát tiếng khi gõ (web cũng không).
- Không soạn bài, không chế độ tối, không đăng Play Store, không iOS.
- Web không đổi cách chạy.

## Cách đã cân nhắc

| Cách | Được | Mất |
|---|---|---|
| **A. Rust dùng chung, Kotlin chỉ vẽ và nhận chạm (đã chọn)** | Web và Android chấm giống nhau, test dùng lại | Build thêm bước NDK và UniFFI |
| B. Toàn bộ Kotlin | Dự án Android thuần | Viết lại logic và test, sửa luật ở hai nơi |
| Tauri (WebView) | Ít việc nhất | Không phải native |

## Kiến trúc

```
core  (Rust)  luật chấm, đo độ trễ, thư viện bài, bố cục nốt, âm thanh
  ├── web      (Leptos, như cũ, gọi core)
  ├── desktop  (như cũ)
  └── ffi      (UniFFI, mới) ── android (Kotlin, Compose)
```

### Chuyển từ `web` vào `core`

- `timing.rs`: `note_times_ms`, `score`, `calibrate`, `choose_latency` và các hằng số hiệu chỉnh. `ClockSync` ở lại web (chỉ trình duyệt cần).
- `library.rs`: `Library`, `step_bpm`, `parse_bpm`. `localStorage` ở lại web.
- `notes.rs`: phần tính toán (`layout`, `beams`, `current_bar`, `look`, đường vẽ đầu nốt, đuôi nốt, dấu lặng). Phần SVG ở lại web.
- `results.rs`: các câu chữ về độ lệch và độ trễ.

Test đi theo code. Web vẽ và chấm như trước.

### `core::audio`

Thêm bộ phát một buffer đã dựng sẵn (cùng `render` và `click` như web, nên tiếng giống nhau), cho biết:

- vị trí đang nghe được;
- vị trí âm thanh ứng với một cú chạm xảy ra cách đây `age_ms`;
- đã phát xong hay bị lỗi.

`Engine` hiện có của desktop giữ nguyên.

### `ffi`

Một đối tượng "phiên tập" (chạy, dừng, gõ, đọc khung hình hiện tại, lấy kết quả, hiệu chỉnh) và các hàm cho thư viện bài và bố cục nốt. Kotlin không tự tính luật nào.

Phần `android_init` (đưa JavaVM cho `cpal`) lấy lại từ `1867e02~1`.

### `android`

Dựng lại khung Gradle từ `1867e02~1`, bỏ màn hình metronome cũ. `minSdk` 26, ABI `arm64-v8a` và `x86_64`, APK cài tay. `scripts/build-android.ps1` khôi phục.

- **Chạm:** mỗi ngón chạm xuống là một cú gõ, hai tay gõ cùng lúc đều được ghi. Thời điểm lấy từ `eventTime` của sự kiện, không phải lúc code xử lý.
- **Đường nốt:** Compose đọc đúng chuỗi đường vẽ mà web dùng.
- **Lưu:** `SharedPreferences`, cùng tên khoá với web.
- **Thêm bài:** trình chọn file của hệ thống.

## Độ trễ

Bộ phát đã trừ độ trễ đầu ra mà thiết bị báo. Phần còn lại (chạm, loa Bluetooth) do **Hiệu chỉnh tay** đo, như trên web. Chưa hiệu chỉnh thì báo "Chưa hiệu chỉnh, số ms có thể lệch cả chục ms".

## Tình huống lỗi

- App vào nền hoặc mở menu: dừng.
- Xoay máy: không dừng, không mất trạng thái.
- Rút tai nghe làm mất luồng âm thanh: dừng, báo "Không phát được âm thanh".
- File bài hỏng: báo lỗi như web, không mất bài đã lưu.

## Kiểm tra

- `cargo test --workspace` và build web qua sau khi chuyển code.
- Test cho bộ phát và phiên tập (phần không cần thiết bị âm thanh).
- Build APK, chạy trên emulator, so ảnh với web ở màn ngang và dọc.
- **Chỉ bạn kiểm được:** trên máy thật, gõ hai tay, độ trễ, tiếng, tai nghe.

## Người làm tự quyết

Tên hàm trong `ffi`, cách chia file Kotlin, phiên bản Gradle và thư viện (theo bản cũ nếu còn chạy).
