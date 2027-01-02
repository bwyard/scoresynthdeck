/// Pitch or Mod of whatever moved it last. Some keyboards bend each note on a channel of its own, and leave it bent
/// when the note ends. So the last message counts, also when it is the middle, and older ones are forgotten.
#[derive(Debug, Default)]
pub(crate) struct Wheel {
    last: Option<(String, u8, f32)>,
    was: f32,
}

impl Wheel {
    pub fn turn(&mut self, device: &str, channel: u8, to: f32) {
        self.last = Some((device.to_owned(), channel, to));
    }

    /// Back to the middle, if this channel moved it last.
    pub fn let_go(&mut self, device: &str, channel: u8) {
        self.last
            .take_if(|(name, at, _)| (name.as_str(), *at) == (device, channel));
    }

    pub fn unplug(&mut self, device: &str) {
        self.last.take_if(|(name, ..)| name == device);
    }

    /// Where it is now, if that is new. It goes this far.
    pub fn news(&mut self, far: f32) -> Option<f32> {
        let now = self.last.as_ref().map_or(0.0, |(.., to)| to * far);
        let before = std::mem::replace(&mut self.was, now);
        (now.to_bits() != before.to_bits()).then_some(now)
    }
}
