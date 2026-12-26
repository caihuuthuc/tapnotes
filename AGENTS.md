# TapNotes

- Tra cứu code khi repo có `.codegraph/`: gọi `codegraph_explore` trước khi tìm hoặc đọc code. Ghi chính xác tên file hoặc symbol trong query.
- Sửa log hoặc truy ngược một sự kiện: xem `docs/logging.md`.
- Đổi mascot ứng dụng: cập nhật ảnh nguồn và chạy `scripts/update-icons.ps1`. Xem mục Cross-platform trong `docs/design-system.md`.

- Thêm, xem, kiểm tra bài nhạc: dùng `tapnotes-cli`, hướng dẫn ở `.claude/skills/run-tapnotes-cli/SKILL.md`.
- Chạy thử app Android trên máy ảo: `.claude/skills/run-tapnotes-android/SKILL.md`.
- Chạy thử app desktop: `.claude/skills/run-tapnotes-desktop/SKILL.md`.
- Chạy thử và kiểm tra app web: `.claude/skills/run-tapnotes-web/SKILL.md`.
- `web/` chỉ để dạy bằng bài giảng (Lecture), Android giữ mọi bài tập: `docs/adr/0002-web-teaches-android-trains.md`. Task về bài tập thì bỏ qua phần web, kể cả khi tiêu chí của task có nhắc web.
- Tiêu chí cần người nghe hoặc cần điện thoại thật: tách thành task riêng giao cho người dùng (`-a @user`) và nêu ra trước khi viết code, vì chỉ họ kiểm tra được. Task code đóng khi các tiêu chí còn lại đạt.
- Review theo `CODING_STANDARDS.md`. Commit chưa review: `scripts/unreviewed.ps1`.
- Định dạng file text của bài: `docs/score-text-format.md`.
- Tổng quan repo, build và test: `README.md`.
- Cách tập, cách chấm và từng cấp của mỗi bài tập: `docs/exercises.md`.
- Nhánh: `main` chỉ nhận PR từ `develop` (check `from-develop`), `develop` chỉ nhận PR từ nhánh làm việc. Quy trình: skill `git-flow`.
- Merge vào `learning-path`: hook tự chạy `scripts/check.ps1 -Android` (vài phút), nên chạy lệnh merge ở nền và để hook kiểm tra thay vì tự chạy trước.
- Thay đổi nhỏ (vài file): làm trực tiếp, không tạo ticket hay subagent, review nhiều nhất một lần.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 2.0.0 -->
<h2>Backlog.md</h2>
<p>This project uses Backlog.md for tasks (plans, acceptance criteria, Q&amp;A), drafts, milestones, docs and project decisions.</p>
<ul>
<li><code>backlog agent-instructions</code> — Start here for Backlog work.</li>
<li><code>backlog &lt;command&gt; --help</code> — Commands and options (record changes via CLI only).</li>
</ul>
<!-- BACKLOG.MD GUIDELINES END -->
