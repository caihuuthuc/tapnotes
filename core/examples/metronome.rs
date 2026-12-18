//! Plays the metronome for a manual listening check: 100 BPM, then 140 BPM.

use std::thread::sleep;
use std::time::Duration;

use tapnotes_core::audio::Engine;

fn main() {
    let engine = Engine::start(100.0).expect("audio output");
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
}
