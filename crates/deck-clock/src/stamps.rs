/// A message that seems to wait longer than this came with a time that says nothing.
const LONGEST_WAIT: f64 = 0.1;
/// Two clocks can differ by this much: a third of a millisecond in a second.
const DRIFT: f64 = 3e-4;
/// Two messages with the same time came this soon after each other, or the driver has no times.
const AT_ONCE: f64 = 0.005;

/// Finds out when messages came, from the times that a MIDI driver gives them.
///
/// Those count from any moment, and by another clock. A message can wait before a program gets it, and that is
/// where shaky times come from. The ones that waited least say how far the two clocks are apart. That takes two in a row, because
/// Linux now and then gives a time that is 4 ms wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stamps {
    last: Option<Last>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Last {
    now: f64,
    stamp: f64,
    apart: f64,
    at: f64,
}

impl Stamps {
    /// When a message came that a program gets `now`, with the time `stamp` from the driver. All in seconds.
    ///
    /// It is never later than `now`, and never before the message before it. When the times of the driver make no
    /// sense, it is `now`.
    #[must_use]
    pub fn heard(self, now: f64, stamp: f64) -> (Self, f64) {
        let new = now - stamp;
        let apart = self
            .last
            .filter(|last| stamp > last.stamp || stamp >= last.stamp && now - last.now < AT_ONCE)
            .map(|last| {
                let both = new.max(last.now - last.stamp);
                both.min(last.apart + (now - last.now).max(0.0) * DRIFT)
            })
            .filter(|apart| (new - apart).abs() <= LONGEST_WAIT)
            .unwrap_or(new);
        let earliest = self.last.map_or(now, |last| last.at.min(now));
        let at = (stamp + apart).clamp(earliest, now);
        let last = Some(Last {
            now,
            stamp,
            apart,
            at,
        });
        (Self { last }, at)
    }
}
