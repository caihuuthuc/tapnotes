//! A lesson as files to look at and listen to: its staves as SVG, its sound as WAV.

use tapnotes_core::lesson::Lesson;
use tapnotes_core::render::render;
use tapnotes_core::sheet::sheet;
use tapnotes_core::view::Shape;

/// The width of a phone held sideways, as Thị tấu has it.
const WIDTH: f64 = 724.0;
const SAMPLE_RATE: u32 = 44_100;

/// Both hands with the names of the notes, one line of music under the other.
pub fn svg(lesson: &Lesson) -> String {
    let (mut lines, mut width, mut y) = (String::new(), WIDTH, 0.0);
    for drawing in sheet(lesson, None, true, WIDTH).into_iter().map(|s| s.drawing) {
        let shapes: String = drawing.shapes.iter().map(element).collect();
        lines += &format!("<g transform='translate(0,{y})'>{shapes}</g>\n");
        width = drawing.width;
        y += drawing.height;
    }
    format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{y}' viewBox='0 0 {width} {y}' fill='#111' \
         stroke-linecap='round' stroke-linejoin='round'>\n<rect width='100%' height='100%' fill='#fff'/>\n{lines}</svg>\n"
    )
}

fn element(shape: &Shape) -> String {
    match shape {
        Shape::Fill { d, x, y } => format!("<path d='{d}' transform='translate({x},{y})'/>"),
        Shape::Stroke { d, x, y, width } => {
            format!("<path d='{d}' transform='translate({x},{y})' fill='none' stroke='#111' stroke-width='{width}'/>")
        }
        Shape::Line { x1, y1, x2, y2, width } => {
            format!("<path d='M{x1},{y1}L{x2},{y2}' stroke='#111' stroke-width='{width}' stroke-linecap='butt'/>")
        }
        Shape::StaffLine { x1, x2, y, width } => {
            format!("<path d='M{x1},{y}H{x2}' stroke='#8a8f94' stroke-width='{width}'/>")
        }
        Shape::Rect { x, y, w, h } => format!("<rect x='{x}' y='{y}' width='{w}' height='{h}'/>"),
        Shape::Dot { cx, cy, r } => format!("<circle cx='{cx}' cy='{cy}' r='{r}'/>"),
        Shape::Text { x, y, size, text } => {
            format!("<text x='{x}' y='{y}' font-size='{size}' font-family='Roboto,Segoe UI,Arial' text-anchor='middle'>{text}</text>")
        }
        Shape::PianoKey { .. } | Shape::Fret { .. } | Shape::Mark { .. } => unreachable!("no instrument on a sheet"),
    }
}

/// The lesson at its own BPM, with the count-in and the clicks: mono, 16 bits.
pub fn wav(lesson: &Lesson) -> Vec<u8> {
    let samples = render(lesson, lesson.tempo as f64, SAMPLE_RATE, false);
    let peak = samples.iter().fold(1.0f32, |peak, s| peak.max(s.abs()));
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1u16, 1].map(u16::to_le_bytes).concat()); // PCM, one channel
    out.extend([SAMPLE_RATE, SAMPLE_RATE * 2].map(u32::to_le_bytes).concat());
    out.extend([2u16, 16].map(u16::to_le_bytes).concat()); // bytes and bits of a sample
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| ((s / peak * i16::MAX as f32) as i16).to_le_bytes()));
    out
}
