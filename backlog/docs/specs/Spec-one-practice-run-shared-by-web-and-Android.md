---
id: doc-1
title: 'Spec: one practice run shared by web and Android'
created_date: '2026-12-20T10:35:08Z'
labels:
  - spec
---
## Problem
The run rules (count-in, highlight, delay, scoring, run end, calibration) live twice: web/src/app.rs (Run) and ffi/src/session.rs (Take). They have drifted: with a calibrated delay, web shifts the lit note but Android does not.

## Design (agreed with the user)
- New core/src/run.rs holds two types: Run (one play-through of a lesson) and Calibration. See GLOSSARY.md. No Option<Lesson> meaning "calibrating".
- Adapters (web, ffi) pass seconds since the sound buffer started, by their own clocks. They pass the delay still to take off as an argument to Run's frame and finish. Only Run subtracts it. It is an argument because web's reported delay can change during a run.
  - web: the whole output delay (manual, else reported).
  - ffi: only the manual value; cpal already accounts for the reported delay.
- Run owns count-in, highlight, delay, scoring and the end of the run. The end is judged in heard time (after the delay) from the sound length plus the 0.5 s tail; Run reports that it is over.
- Calibration takes no delay (it measures it). It owns click progress, tap count, result and its own end (sound length plus tail).
- Web keeps ClockSync, converts tap stamps at the end, and feeds all taps to Run or Calibration just before the result.
- ffi exports the two calibration click counts (warm-up, tapped); Kotlin stops hardcoding 4 and 8.
- The Take tests move to core; new tests cover the highlight shift and the run end.

## Out of scope
Screens look as before. Android keeps click and tap progress, web its static text. Clearing results on tempo change stays as is. The only behaviour changes are the two drift fixes.
