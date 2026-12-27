# Coding standards

Judgement calls for reviewing a change. What a test or `scripts/check.ps1` can check belongs there instead.

- **Rules live in `core`.** An app sends input to `core` and draws what `core` returns. Working a rule out in an app is a violation, for example finding out from a button's text whether a level is number-only: add it to what `core` returns.
- **A delayed action belongs to the question or screen that started it.** When that question or screen is gone, a timer, a sound's end or a callback changes nothing.
- **Names follow `GLOSSARY.md`**, in code, comments and on screen. A new concept gets its glossary entry in the same change.
- **A changed screen updates its row in `docs/design-system.md` and its drawing in `docs/design/*.figcraft`** in the same change. A screen changes when its layout, controls or fixed wording do; the lessons, Songs and numbers in a drawing are examples and may stay.
- **Words follow what they describe.** A change to a colour, a layout or what a screen ends with also changes the texts that tell of it: search `core` for what the learner reads, and `README.md`.
