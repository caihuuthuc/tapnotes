---
name: draw-tapnotes-design
description: Change or add the drawing of a TapNotes screen in docs/design/*.figcraft with FigCraft, then export its picture. Use when a screen of the app changed or is being designed, or a drawing in docs/design must be read.
---

# Draw a TapNotes screen

For a new visual direction, show the options on one representative screen for the user to approve before drawing more screens or changing the app. Look at an icon at the size of the header and of a favicon, on light and dark. Keep an option under review in `docs/design/drafts/`. Copy the chosen one into the main file in `docs/design/` before changing the app; for the web that is the page `Current` of `web.figcraft`. Once it is built, compare a picture of the app with that page.

1. Open `docs/design/mobile.figcraft` (or `desktop.figcraft`, `web.figcraft`) with `open_file`. The result lists the ids of the pages.
2. Read from the outside in, and only what you need at each step:
   - `page.select {id}`, then `inspect_document` with `outline: true` and `depth: 2` (about 5,000 characters). All pages at once are more than 100,000. For the page Components, `depth: 1` is enough to get the ids for `instance.create`; `depth: 2` is 22,000.
   - `get_node` with `fields` for the very frame you will change.
   - To find a command: `list_commands` with `brief: true`; for the parameters of one, `filter` with its exact id, such as `transform.scale`.
3. Change it with `batch`. Take buttons, cards and top bars from the page Components with `instance.create`, and set their words with `instance.setProperties`. A new screen is a new page with an English name: the page "Sight reading" becomes the picture `mobile-sight-reading.png`.
   A new screen or part with many shapes and words: write one SVG file in `target/`, with `font-family` on every `<text>` and each part a `<g id="layer name">`, then bring it in with `file.import {path, x, y}`. The text stays editable and the layers keep their names, so a whole screen costs one command. What the page Components has still comes from `instance.create`.
4. Staves: write the shapes `core` draws as SVG, import them and `layers.reparent` them into the frame, so that the drawing equals the app. `tapnotes-cli preview` gives the SVG of a whole lesson.
5. Look at it with `screenshot` and the `ids` of the frame you changed, and of any other frame on the page you moved or scaled. When it is right, `save_file`.
6. Export, naming every page you changed, then look at the pictures:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/export-design.ps1 mobile-home
```

Done when the row of that screen in `docs/design-system.md`, the drawing and its picture all match the app.

## The page Cheatsheet

A script draws this page: change `cheatsheet.py`, then replace all ten frames.

1. Get the ids of the frames there are: `inspect_document` with `depth: 1` on the page Cheatsheet.
2. Run the script with a folder inside the repo (FigCraft can only read there) and those ids:

```powershell
python .claude/skills/draw-tapnotes-design/cheatsheet.py target/cheatsheet-drawing 4009 4292
```

3. Put the JSON it prints into `commands` of `batch`, then go on from step 5 above. The label over each frame is an instance of its own; change it with `instance.setProperties`.

## Gotchas

- `cx`, `cy` of `transform.scale` are page coordinates, while `x`, `y` of `node.set` count from the parent frame.
- `instance.setProperties` reports success but the words stay the same when the text layer of that instance was once edited on its own: use `node.set` on `characters` of the text layer.
- A whole note imported from SVG is filled: the hole must run against the outer edge. Set its `path` again: `M-8.5,0a8.5,5.2 0 1,0 17,0a8.5,5.2 0 1,0 -17,0ZM-4,-1C-3,4.1 5,6.2 4,1C3,-4.1 -5,-6.2 -4,-1Z`.
- A frame imported from SVG has a white background: set `fills: []`.
