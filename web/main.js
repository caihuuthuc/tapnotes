import init, { lessons, render } from "./pkg/tapnotes_web.js";

const COUNT_IN = 3; // beats; must match COUNT_IN_BEATS in web/src/lib.rs
const TICKS_PER_BEAT = 12;
const MIN_BPM = 40, MAX_BPM = 200;

const $ = (id) => document.getElementById(id);
let list = [];
let lessonIndex = Number(localStorage.lesson ?? 0);
let bpm = Number(localStorage.bpm ?? 80);

let ctx = null, source = null, startAt = 0, duration = 0, raf = 0;
let lit = [];

function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text) e.textContent = text;
  return e;
}

function showTab(tab) {
  if (tab !== "practice") stop();
  for (const s of ["practice", "lessons", "settings"]) $(s).hidden = s !== tab;
  for (const b of document.querySelectorAll("#nav button")) b.classList.toggle("on", b.dataset.tab === tab);
}

const SVG = "http://www.w3.org/2000/svg";
const GAP = 10; // between staff lines
const HALF = GAP / 2; // one diatonic step
const STAVES = [
  { key: "right", top: 30, bottomStep: 30, clef: "\u{1D11E}" }, // treble: bottom line E4
  { key: "left", top: 110, bottomStep: 18, clef: "\u{1D122}" }, // bass: bottom line G2
];
const BAR_W = 300, BAR_H = 190;

function svg(tag, attrs = {}, parent) {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  parent?.append(e);
  return e;
}

function drawRest(g, x, top, ticks) {
  const dot = (y) => svg("circle", { cx: x + 11, cy: y, r: 2 }, g);
  if (ticks >= 48) svg("rect", { x: x - 7, y: top + GAP, width: 14, height: 5 }, g);
  else if (ticks >= 24) {
    svg("rect", { x: x - 7, y: top + 2 * GAP - 5, width: 14, height: 5 }, g);
    if (ticks === 36) dot(top + 2 * GAP - 8);
  } else if (ticks >= 12) {
    svg("polyline", { points: `${x - 2},${top + 8} ${x + 3},${top + 15} ${x - 3},${top + 22} ${x + 3},${top + 29}`, fill: "none", "stroke-width": 2.5 }, g);
    if (ticks === 18) dot(top + 14);
  } else {
    svg("circle", { cx: x - 2, cy: top + 16, r: 2.5 }, g);
    svg("line", { x1: x + 4, y1: top + 12, x2: x - 2, y2: top + 30, "stroke-width": 2 }, g);
  }
}

// One note head with its ledger lines, accidental, dot and stem. Returns the stem tip.
function drawNote(g, x, st, n, { flags, noStem }) {
  const step = n.diatonic - st.bottomStep; // 0 = bottom line
  const y = st.top + 4 * GAP - step * HALF;
  // Ledger lines: every line position beyond the staff, up to the note.
  const ledgers = step <= -2 ? Array.from({ length: Math.floor(-step / 2) }, (_, i) => -2 - 2 * i)
    : step >= 10 ? Array.from({ length: Math.floor((step - 8) / 2) }, (_, i) => 10 + 2 * i) : [];
  for (const s of ledgers) {
    const ly = st.top + 4 * GAP - s * HALF;
    svg("line", { x1: x - 10, y1: ly, x2: x + 10, y2: ly, "stroke-width": 1.5 }, g);
  }
  const hollow = n.ticks >= 24;
  svg("ellipse", {
    cx: x, cy: y, rx: n.ticks >= 48 ? 7 : 6, ry: 4.5, transform: `rotate(-20 ${x} ${y})`,
    fill: hollow ? "none" : "currentColor", "stroke-width": 2,
  }, g);
  if (n.alter) svg("text", { x: x - 18, y: y + 5, "font-size": 16, "stroke-width": 0, fill: "currentColor" }, g).textContent = n.alter > 0 ? "\u266F" : "\u266D";
  if ([36, 18, 9].includes(n.ticks)) svg("circle", { cx: x + 11, cy: y - (step % 2 === 0 ? HALF : 0) , r: 2 }, g);
  if (n.ticks >= 48 || noStem) return { x, y, up: step < 4 };
  const up = step < 4;
  const sx = up ? x + 5.5 : x - 5.5;
  const tip = up ? y - 35 : y + 35;
  svg("line", { x1: sx, y1: y, x2: sx, y2: tip, "stroke-width": 1.5 }, g);
  for (let f = 0; f < flags; f++) {
    const fy = up ? tip + f * 6 : tip - f * 6;
    svg("path", { d: `M${sx},${fy} q8,${up ? 6 : -6} 5,${up ? 16 : -16}`, fill: "none", "stroke-width": 2 }, g);
  }
  return { x: sx, y: tip, up };
}

function drawStaff(root, st, notes, bar, lesson, x0, x1) {
  for (let i = 0; i < 5; i++) svg("line", { x1: 4, y1: st.top + i * GAP, x2: BAR_W, y2: st.top + i * GAP, class: "line" }, root);
  svg("text", { x: 6, y: st.top + (st.key === "right" ? 33 : 24), "font-size": st.key === "right" ? 46 : 36, class: "clef" }, root).textContent = st.clef;
  const span = x1 - x0;
  const xOf = (n) => x0 + ((n.start % lesson.bar_ticks) / lesson.bar_ticks) * span + 14;
  const mine = notes.filter((n) => Math.floor(n.start / lesson.bar_ticks) === bar);
  for (let i = 0; i < mine.length; i++) {
    const n = mine[i];
    const g = svg("g", { class: n.rest ? "note rest" : "note", "data-start": n.start, "data-end": n.start + n.ticks }, root);
    const x = xOf(n);
    if (n.rest) { drawRest(g, x, st.top, n.ticks); continue; }
    const tri = n.ticks === 4;
    n.tip = drawNote(g, x, st, n, { flags: tri ? 0 : n.ticks === 3 ? 2 : n.ticks <= 9 ? 1 : 0, noStem: false });
    // Triplet: a beam over every group of three, and a "3".
    if (tri && (n.start % 12) === 8) {
      const [a, , c] = [mine[i - 2], mine[i - 1], n];
      if (a?.tip && c.tip) {
        const up = a.tip.up, off = up ? -4 : 4;
        svg("line", { x1: a.tip.x, y1: a.tip.y, x2: c.tip.x, y2: c.tip.y, "stroke-width": 4, class: "beam" }, root);
        svg("text", { x: (a.tip.x + c.tip.x) / 2, y: a.tip.y + (up ? -8 : 16), "font-size": 12, "text-anchor": "middle", class: "beam-num" }, root).textContent = "3";
      }
    }
  }
  svg("line", { x1: BAR_W - 1, y1: st.top, x2: BAR_W - 1, y2: st.top + 4 * GAP, class: "line" }, root);
}

function drawCells() {
  const lesson = list[lessonIndex];
  const box = $("cells");
  box.replaceChildren();
  for (let bar = 0; bar < lesson.bars; bar++) {
    const cell = el("div", "cell");
    const root = svg("svg", { viewBox: `0 0 ${BAR_W} ${BAR_H}`, role: "img", "aria-label": `Ô nhịp ${bar + 1}` }, cell);
    // Bar 1 also carries the time signature.
    const x0 = bar === 0 ? 70 : 52;
    for (const st of STAVES) drawStaff(root, st, lesson[st.key], bar, lesson, x0, BAR_W - 8);
    if (bar === 0) {
      for (const st of STAVES) {
        svg("text", { x: 52, y: st.top + 18, "font-size": 24, "font-weight": 700, "text-anchor": "middle", class: "timesig" }, root).textContent = lesson.beats;
        svg("text", { x: 52, y: st.top + 38, "font-size": 24, "font-weight": 700, "text-anchor": "middle", class: "timesig" }, root).textContent = 4;
      }
    }
    box.append(cell);
  }
}

function drawLessons() {
  const ul = $("lesson-list");
  ul.replaceChildren();
  list.forEach((l, i) => {
    const li = el("li", i === lessonIndex ? "on" : "", l.name);
    li.onclick = () => {
      lessonIndex = i;
      localStorage.lesson = i;
      drawLessons();
      drawCells();
      showTab("practice");
    };
    ul.append(li);
  });
}

function setBpm(v) {
  bpm = Math.min(MAX_BPM, Math.max(MIN_BPM, v));
  localStorage.bpm = bpm;
  $("bpm-value").textContent = `${bpm} BPM`;
}

function light(tick) {
  const lesson = list[lessonIndex];
  const bar = Math.floor(tick / lesson.bar_ticks);
  const pos = tick - bar * lesson.bar_ticks;
  for (const n of lit) n.classList.remove("on", "down");
  lit = [];
  const cell = $("cells").children[bar];
  if (!cell) return;
  for (const n of cell.querySelectorAll(".note:not(.rest)")) {
    if (pos >= Number(n.dataset.start) && pos < Number(n.dataset.end)) {
      n.classList.add("on");
      if (Number(n.dataset.start) === 0) n.classList.add("down");
      lit.push(n);
    }
  }
}

function frame() {
  // Audio clock, minus the delay before sound reaches the speaker.
  const secs = ctx.currentTime - (ctx.outputLatency || 0) - startAt;
  if (secs > duration) return stop();
  const tick = (secs * bpm / 60) * TICKS_PER_BEAT - COUNT_IN * TICKS_PER_BEAT;
  if (tick < 0) {
    $("count").hidden = false;
    $("count").textContent = Math.ceil(-tick / TICKS_PER_BEAT);
  } else {
    $("count").hidden = true;
    light(tick);
  }
  raf = requestAnimationFrame(frame);
}

async function play() {
  ctx ??= new AudioContext();
  await ctx.resume(); // browsers allow audio only after a tap; this runs from one
  const samples = render(lessonIndex, bpm, ctx.sampleRate);
  const buffer = ctx.createBuffer(1, samples.length, ctx.sampleRate);
  buffer.copyToChannel(samples, 0);
  duration = buffer.duration;
  source = ctx.createBufferSource();
  source.buffer = buffer;
  source.connect(ctx.destination);
  startAt = ctx.currentTime + 0.1;
  source.start(startAt);
  $("play").textContent = "■  Dừng";
  $("play").classList.add("running");
  raf = requestAnimationFrame(frame);
}

function stop() {
  cancelAnimationFrame(raf);
  source?.stop();
  source = null;
  light(-1);
  $("count").hidden = true;
  $("play").textContent = "▶  Chạy";
  $("play").classList.remove("running");
}

await init();
list = JSON.parse(lessons());
if (!list[lessonIndex]) lessonIndex = 0;
drawCells();
drawLessons();
setBpm(bpm);

$("play").onclick = () => (source ? stop() : play());
$("bpm-down").onclick = () => setBpm(bpm - 5);
$("bpm-up").onclick = () => setBpm(bpm + 5);
for (const b of document.querySelectorAll("#nav button")) b.onclick = () => showTab(b.dataset.tab);
document.addEventListener("visibilitychange", () => document.hidden && stop());
