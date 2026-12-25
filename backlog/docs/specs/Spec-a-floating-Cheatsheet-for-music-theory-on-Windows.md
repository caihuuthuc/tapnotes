---
id: doc-4
title: 'Spec: a floating Cheatsheet for music theory on Windows'
created_date: '2026-12-24T20:42:42Z'
labels:
  - spec
  - ready-for-agent
---
## Problem Statement

While using another music app on Windows, the learner often has to look something up: which note this is on the staff, what a third above Mi♭ is, which notes are in Fa♯ minor, which chord is V in Si♭ major. They do not yet know the notes on the staff by heart.

TapNotes knows all of this, but only the exercises on Android show it, one question at a time and in an order the exercise chooses. The desktop app is for writing lessons. The page `nhac-ly.html` is a fixed summary: it cannot be asked for one particular chord, does not help with reading the staff, and disappears behind the other app as soon as that is clicked. The learner does not use it.

## Solution

The Cheatsheet (`bảng tra`) is a small Windows app of its own that floats above other windows. `Ctrl+Alt+N` shows it, and hides it again, from any app.

It has five tabs: `Nốt`, `Quãng`, `Gam`, `Giọng`, `Hợp âm`. In each, the learner chooses something and sees it on the staff, on a piano and in words, and can listen to an Interval, a Scale or a Chord.

`Nốt` is made for someone who cannot read the staff yet. It shows the treble and the bass staff with a few landmark notes named, and lets the learner find any other note by counting from the nearest landmark, with the matching key on the piano.

It asks no questions, gives no score and teaches nothing from the beginning: that stays with the exercises and the Lectures.

## User Stories

Showing and hiding:

1. As a learner using another app, I want the Cheatsheet to stay above other windows, so that I can read it while I work there.
2. As a learner, I want to press `Ctrl+Alt+N` in any app to show it, so that I need not look for its window.
3. As a learner, I want the same keys to hide it, so that it is gone when I am done.
4. As a learner, I want `Esc` to hide it while it has the focus, so that I can dismiss it without the mouse.
5. As a learner, I want it to stay when I click another app, so that it does not vanish just when I need it.
6. As a learner, I want a pin button that turns staying on top off and on, so that it can go behind when it is in the way.
7. As a learner, I want X to put it in the system tray, so that the keys still bring it back.
8. As a learner, I want `Hiện` and `Thoát` in the menu of the tray icon, so that I can bring it back with the mouse or really close it.
9. As a learner, I want opening the program a second time to show the window that is there, so that I never have two.
10. As a learner, I want to be told in the window when another program has taken `Ctrl+Alt+N`, so that I know why the keys do nothing.
11. As a learner, I want it not to start with Windows by itself, so that it runs only when I ask for it.
12. As a learner, I want to move and resize it, so that it fits beside my other app.
13. As a learner, I want it to open where I left it, at the same size, with the same tab, pin and choices, so that I can go on.
14. As a learner who unplugged a screen, I want the window to open on a screen I still have, so that it is not lost.

Tabs:

15. As a learner, I want keys 1 to 5 to change tabs, so that I can switch quickly.
16. As a learner, I want each tab to keep its own choices, so that I can go back and forth.
17. As a learner, I want the memory aids of a tab folded away under it, so that I can open them when I need them and they take no room otherwise.

`Nốt`:

18. As a learner who does not know the notes, I want the treble and the bass staff on one page, so that I can find a note of either hand.
19. As a learner, I want the landmark notes coloured and named, so that I have a few fixed points to remember.
20. As a learner, I want the other notes without their names at first, so that I read the notes and not the letters.
21. As a learner, I want to point at or click a note and see its name, so that I can look up the one I am stuck on.
22. As a learner, I want to see how that note is counted from the nearest landmark, so that I can do it myself next time.
23. As a learner, I want the key of that note marked on the piano, so that I know what to press.
24. As a learner, I want to click a key and see its note on the staff, so that I can look it up the other way round.
25. As a learner, I want middle C (Đô giữa) recognisable as the same key on both staves, so that I see how they join.
26. As a learner in a hurry, I want a button that shows all names, so that I can look several up at a glance.
27. As a learner, I want one sentence on what ♯ and ♭ do to a note, so that I can find those keys too.

`Quãng`:

28. As a learner, I want to choose the lower note and an Interval and see the upper note, so that I can build it.
29. As a learner, I want the number of Half steps, so that I can check it on the piano.
30. As a learner, I want both notes on the staff and on the piano, so that I connect the two.
31. As a learner, I want to hear the Interval, so that I know its sound.

`Gam`:

32. As a learner, I want to choose a tonic and one of the three kinds of Scale, so that I see its notes.
33. As a learner, I want the Degree of each note, so that I can follow what my other app says.
34. As a learner, I want the whole and Half steps between the notes, so that I see how the Scale is built.
35. As a learner, I want the raised Degree VII of harmonic minor to have its sign, so that I do not miss it.
36. As a learner, I want to hear the Scale, so that I know its sound.

`Giọng`:

37. As a learner, I want to choose a key signature and see its major Key and the relative minor, so that I know what key a piece may be in.
38. As a learner, I want the Chords I, IV and V of both Keys, so that I can accompany.
39. As a learner, I want the raised Degree VII of the minor Key, so that I recognise that sign in a piece.
40. As a learner, I want to open one of those Chords in `Hợp âm`, so that I need not choose it again.

`Hợp âm`:

41. As a learner, I want to choose a root and one of the five kinds of Chord, so that I see its notes.
42. As a learner, I want to choose root position or an Inversion, so that I see which note is lowest.
43. As a learner, I want the symbol, such as `Am`, beside the name, so that I recognise it in my other app.
44. As a learner, I want the Half steps between neighbouring notes, so that I see what makes the kind.
45. As a learner, I want to hear the notes one by one and then together, so that I know its sound.

Everywhere:

46. As a learner who cannot read the staff, I want note names always shown outside `Nốt`, so that I am not held up there.
47. As a learner, I want to choose the treble or the bass staff for what is shown, so that I can practise reading either.
48. As a learner, I want choices that are out of range to be faded, so that I can see they exist but are not offered.
49. As a learner listening to something else, I want sound only when I press `Nghe`, so that it never interrupts.
50. As a learner without a working sound device, I want to be told, so that I do not wait for a sound.

## Implementation Decisions

The app:

- It is a new crate in this workspace with its own executable, `tapnotes-cheatsheet.exe`. It is separate from the lesson editor, which stays as it is.
- It uses egui at the version the editor uses, for the look and to call `core` directly. A web view showing the HTML page was considered and dropped when the Cheatsheet became interactive.
- The window is about 420 × 600, resizable, light and opaque.
- The hot key is registered with Windows for the whole system. It cannot be changed in this version. When it is taken, the window says so and the tray still works.
- Only one instance runs. A second start wakes the first and ends.
- What is remembered goes into a small file of its own in the TapNotes data folder, not into the lesson database. A missing or damaged file means the defaults, not an error.
- A saved position that is on no present screen is replaced by one on the main screen.
- It logs with `applog`, like the editor.

First of all, a trial: showing a hidden egui window from the hot key and from the tray on Windows is the greatest risk, because a hidden window may not run its update loop. This is proven before any tab is built. If egui cannot do it, the window is shown and hidden through Windows directly.

The lookup:

- The rules live in `core`, as `CODING_STANDARDS.md` asks: the app sends a choice and paints what comes back. A new module in `core` is the one entrance. For each tab it says which choices exist and which are offered, and turns a choice into drawings, words and sound.
- It is built on what the exercises have: the notes and names of Chords, Scales and Keys, the drawings of staff and piano, and their sounds. What is private to an exercise and needed here is made available rather than written again. The exercises behave as before.
- The staff drawings of the exercises can already put labels under notes. Chords get the names of their notes beside the staff, from low to high.
- The app needs a painter for the shapes of `core`, including piano keys, which the editor does not have.

`Nốt`:

- The notes are those on the staff and up to one ledger line on each side: middle C to the high A on the treble staff, the low E to middle C on the bass staff. Only notes without signs.
- The landmarks are middle C on both staves, Sol on the second line and Đô in the third space of the treble staff, Fa on the fourth line and Đô in the second space of the bass staff. Lines and spaces count from the bottom.
- The other notes say how far they are from the nearest landmark, for example "La: trên Sol một bậc".
- `Hiện hết tên` is off at first.
- The piano has every key these notes need, and a key and its note mark each other. Middle C marks its note on both staves.

The range of the other tabs:

- Key signatures go up to four sharps or flats, as in the exercises, so `Gam` and `Giọng` offer the nine major Keys and nine minor Keys of those.
- `Gam` has major, natural minor and harmonic minor. `Hợp âm` has major, minor, diminished, augmented and the dominant seventh, with first and second Inversion for the triads, as in the exercises.
- Intervals go from 1 to 8 with the qualities the exercises name.
- A choice that would need a double sharp or double flat is faded.

Sound:

- One `Nghe` button in `Quãng`, `Gam` and `Hợp âm`. Changing the choice or the tab, or hiding the window, stops the sound.

The HTML page:

- Its memory aids move into the tabs: naming an Interval in two steps, what a sign does to an Interval, the table of Intervals between notes without signs, the three kinds of Scale, reading a key signature, finding the relative minor, the order of signs, and the seven Chords on a major Scale.
- Then `nhac-ly.html` is deleted. The user has confirmed this, knowing it was never committed and that the A4 printout goes with it.

Words and documents:

- `GLOSSARY.md` gets **Cheatsheet** (bảng tra). The README, `docs/design-system.md` and the drawings in `docs/design` are updated in the same change as the screen.

## Testing Decisions

- A good test makes a choice and looks at what comes out: names, notes, words, what is marked, what sounds. It does not look at how the lookup finds it.
- One seam for the rules, the existing one: `core`, through the public functions of the new module.
  - Every choice offered in every tab gives an answer, and none that is offered needs a double sharp or flat; the faded ones are exactly those out of range.
  - Known answers: Intervals, the nine major and nine minor Keys, the raised Degree VII, Chords and their Inversions, names and symbols.
  - `Nốt`: every note in range has the right name, key and distance from its nearest landmark; going from a note to its key and back gives the same note; only landmarks are named until all names are asked for.
  - Every shape stays inside its drawing, and labels do not overlap.
  - The sound has the notes that are shown.
- The app gets only a few tests, without a real window, for what exists only there: keys 1 to 5 and `Esc`, choices kept per tab, the file of remembered things when missing or damaged, and a position on a screen that is gone.
- Prior art: the tests of Chords, Scales, Intervals and drawings in `core`; the windowless screen tests of the editor.
- By hand on the real app, by whoever builds it: hot key, tray, second start, pin, X, hot key taken by another program, and a picture of each tab.
- Only the user can check: that the sounds are right, and that the window is not in the way beside their own music app.

## Out of Scope

- Finding the name of a Chord or an Interval from pressed keys. One key has several names, so it needs decisions of its own.
- Other Chords (maj7, m7, sus), other Scales, more than four signs in a key signature, inversions of the seventh.
- Changing the hot key, starting with Windows, a transparent or click-through window.
- Questions, scores and progress. Learning to read notes stays with note reading on Android.
- A printed sheet.
- Android, the web, macOS and Linux.
- An installer or an update check.

## Further Notes

- Agreed with the user: an app of its own in this repo; choosing something and seeing it, instead of a fixed page; egui; always on top and clickable; the name Cheatsheet; the range; memory aids folded away; `Nghe` only on request; the keys, the tray and no start with Windows; the tab `Nốt` with landmarks and names hidden at first; names always shown elsewhere; deleting the HTML page after its aids are moved; what counts as done.
- Worked out while writing, not discussed: opening a Chord of `Giọng` in `Hợp âm`, stopping the sound when the window hides, a settings file apart from the database, and leaving out inversions of the seventh.
- This is more than one ticket. The trial of window, hot key and tray stands alone and comes first. Then the lookup in `core` with the tab `Nốt`, which the user needs most; then the other four tabs; then sound.
- It does not depend on the Lectures planned for the web and does not change them.
