---
id: TASK-13
title: Group the home page into Practice and music theory
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:04Z'
updated_date: '2026-12-24T16:56:19Z'
field_updated_at:
  status: '2026-12-24T16:56:19.278Z'
  assignee: '2026-12-24T16:27:23.559Z'
  content: '2026-12-24T16:56:19.278Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-3
  - GLOSSARY.md
type: feature
ordinal: 13000
workflow_history:
  - at: '2026-12-24T15:37:06Z'
    status: To Do
  - at: '2026-12-24T16:27:23Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T16:56:19Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A fifth card for sight-reading would make the home page too narrow on a small phone: at 740 × 360 dp the name `Luyện nhịp` would break into two lines. The user chose to group instead, from a sketch: two large cards, `Thực hành` on the left and `Nhạc lý` on the right.

Second of five tickets from doc-3; it comes before the `Thị tấu` screen, which gets its card on the new page.

Easy to miss:
- `Thực hành` has three cards until `Thị tấu` exists: no card may lead nowhere.
- Back must take the same way when the exercise was opened with `Học tiếp`.
- The page of `Nhạc lý` does not change.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The home page has two cards, `Thực hành` ("Nhịp, đọc nốt, luyện tai", with "thị tấu" added once it exists) and `Nhạc lý` ("Quãng, gam, hợp âm"); the title and `Học tiếp` stay as they are
- [x] #2 `Thực hành` shows the cards `Luyện nhịp`, `Đọc nốt` and `Luyện tai` in one row, with a back button to the home page
- [x] #3 Back from each of the three, by gesture and by its button `‹ Thực hành`, leads to `Thực hành`, also when it was opened with `Học tiếp`; Back from there leads to the home page
- [x] #4 `Học tiếp` still opens the next step directly
- [x] #5 At 740 × 360 dp all text on both pages shows, no name of a card breaks into two lines at normal text size, and with text at 200% everything can be reached by scrolling
- [x] #6 Tests on Compose screens cover both pages, the way back and large text
- [x] #7 docs/design-system.md, docs/exercises.md and the pictures in the README match the screens
- [x] #8 `scripts/check.ps1 -Android` passes, and both pages were looked at on the emulator at 740 × 360 dp
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Home has the cards Thực hành and Nhạc lý; the new page Thực hành holds Luyện nhịp, Đọc nốt and Luyện tai, and Back from each leads there. Tests in PathTest cover both pages, the way back and large text. Both pages looked at on the emulator at 740 x 360 dp, also with text at 200%. check.ps1 -Android passes. Only the home picture of the README was renewed. docs/design/mobile.figcraft still draws the earlier home page.
<!-- SECTION:FINAL_SUMMARY:END -->
