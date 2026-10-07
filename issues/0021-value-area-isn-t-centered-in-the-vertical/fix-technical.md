## Fix 1 · 2026-10-06

**Cause.** The number field was asked to be 24 points tall but the app's standard control height is 28, so it spilled out of its slot downward and sat lower than the − and + beside it.

**Change.**
- `crates/gui/src/theme.rs`, `stepper`: inside the stepper the control height is set to 24, so the −, the number and the + are all exactly that tall; a 2-point inner margin keeps the outline clear. Rectangles exposed through `stepper_parts` for the test.

**Verified.** New test `theme::tests::stepper_number_is_centred_between_its_buttons` lays out the stepper in a grid row (as on 3 Run) without a window and checks the number's height and vertical centre match the buttons'. Not checked in the running app: I don't drive the UI on this PC, so how it looks is unverified.
