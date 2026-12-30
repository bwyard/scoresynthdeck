use crate::dial::Dial;

/// How many knobs a sound has. It can use fewer, and then the rest does nothing.
pub const KNOBS: usize = 4;
/// Where they are, from 0 to 1 each.
pub type Knobs = [f32; KNOBS];

/// What a sound says about itself, whatever makes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub name: &'static str,
    /// What it is, and what is good to know about it.
    pub about: &'static str,
    /// What the knobs do, from the first. There can be fewer than there are knobs.
    pub dials: &'static [Dial],
    /// Where the knobs are at first.
    pub knobs: Knobs,
    /// It fades by itself. The others last as long as the key is held.
    pub fades: bool,
}
