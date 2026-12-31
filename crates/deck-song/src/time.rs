//! Time in a song is counted in ticks, so that it follows the tempo.

pub const STEP: i64 = 240;
pub const STEPS: usize = 16;
pub const BEAT: i64 = STEP * 4;
pub const BAR: i64 = BEAT * 4;

/// The longest that one part of a song can be.
pub const MAX_BARS: u8 = 8;
