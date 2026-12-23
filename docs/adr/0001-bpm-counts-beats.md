# BPM counts beats, not quarter notes

A lesson's tempo, and the best tempo stored in the learner's progress, count the beats of its meter: quarters in 2/4, 3/4 and 4/4, dotted quarters in 6/8. Sheet music marks 6/8 as ♩. = 60, so a number copied from it works as it is, at the price of a conversion wherever BPM becomes seconds. Changing this later would silently change the speed of every saved 6/8 lesson and the meaning of every stored pass.

## Considered Options

- **Quarter notes in every meter**: no conversion and less code, but ♩. = 60 would have to be entered as 90.
