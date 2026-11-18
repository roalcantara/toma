//! Braille spinner frames for the asking indicator.

const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Return the spinner glyph for `tick`.
#[must_use]
pub const fn frame(tick: usize) -> &'static str {
    FRAMES[tick % FRAMES.len()]
}
