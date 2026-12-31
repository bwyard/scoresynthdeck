//! Who plays: the piano keys, or one of the pads.

pub const PADS: usize = 16;
/// The part the piano keys play. Pad `n`, from 0, is part `n + 1`.
pub const KEYS: u8 = 0;
pub const PARTS: usize = PADS + 1;
