use crate::saved::Result;

pub(crate) const NO_ROOM: &str = "there is no room for it in the memory";

/// A wave has the sound at half its rate too, and at a quarter and so on.
pub(super) const BYTES_OF_A_FRAME: usize = 2 * size_of::<f32>();

/// What is left of the memory for the sounds of a song. As soon as one does not fit, there is none for the others.
pub(super) struct Room(pub(super) u64);

impl Room {
    pub(super) fn take(&mut self, bytes: u64) -> Result<()> {
        let left = self.0.checked_sub(bytes);
        self.0 = left.unwrap_or(0);
        left.map(|_| ()).ok_or_else(|| NO_ROOM.into())
    }
}
