## Fix 1 · 2026-10-06

**Cause.** The toggle drew its options edge to edge inside a faint outline and marked the chosen one with a slightly lighter grey.

**Change.**
- `crates/gui/src/theme.rs`, `segmented`: a stronger outline (BORDER2) with a 2-point inner margin, 4 points between options, the chosen option filled with the accent colour and bold dark text, the others light text with an outline on hover. Every toggle uses it (battle counts, RNG, run filters, stat and stage choices, and the new if/if not).

**Verified.** Build, tests, clippy clean. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
