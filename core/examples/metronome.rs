//! Manual listening check: the metronome at 100 then 140 BPM, then built-in lesson 5 once at 90 BPM.

use std::thread::sleep;
use std::time::Duration;

use tapnotes_core::audio::Engine;
use tapnotes_core::builtins;
use tapnotes_core::schedule::Score;

fn main() {
    let engine = Engine::start(Score::metronome(4), 100.0, 0.2).expect("audio output");
    for bpm in [100.0, 140.0] {
        engine.set_bpm(bpm);
        for _ in 0..8 {
            sleep(Duration::from_millis(500));
            println!(
                "bpm {bpm:>5}  tick {:>7.2}  latency {:?}  failed {}",
                engine.now_tick(),
                engine.output_latency(),
                engine.failed()
            );
        }
    }
    drop(engine);

    let lesson = &builtins::all()[4];
    println!("playing: {}", lesson.name);
    let engine = Engine::start(Score::from_lesson(lesson, true), 90.0, 0.2).expect("audio output");
    while !engine.finished() {
        sleep(Duration::from_millis(250));
        println!("tick {:>7.2}  failed {}", engine.now_tick(), engine.failed());
    }
    println!("finished");
}
