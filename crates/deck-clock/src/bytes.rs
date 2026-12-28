/// The furthest place a song position can name, in sixteenth notes: 14 bits.
pub const LAST_POSITION: u16 = 0x3FFF;

const POSITION: u8 = 0xF2;
const TICK: u8 = 0xF8;
const START: u8 = 0xFA;
const CONTINUE: u8 = 0xFB;
const STOP: u8 = 0xFC;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Tick,
    /// Go to the beginning. The next tick is place 0.
    Start,
    /// The next tick goes on from where the song is.
    Continue,
    Stop,
    /// Where to go on from, in sixteenth notes from the beginning. At most [`LAST_POSITION`].
    Position(u16),
}

/// One message as it is sent: one or three bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bytes {
    all: [u8; 3],
    is_long: bool,
}

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        let [first, ..] = &self.all;
        if self.is_long {
            &self.all
        } else {
            std::slice::from_ref(first)
        }
    }
}

/// A position that is too far becomes [`LAST_POSITION`].
pub fn to_bytes(message: Message) -> Bytes {
    let short = |status| Bytes {
        all: [status, 0, 0],
        is_long: false,
    };
    match message {
        Message::Tick => short(TICK),
        Message::Start => short(START),
        Message::Continue => short(CONTINUE),
        Message::Stop => short(STOP),
        Message::Position(steps) => {
            let steps = steps.min(LAST_POSITION);
            Bytes {
                all: [POSITION, (steps & 0x7F) as u8, (steps >> 7) as u8],
                is_long: true,
            }
        }
    }
}

/// What was heard of a message that is not complete yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reader {
    #[default]
    Nothing,
    Position,
    PositionLow(u8),
}

/// Reads one byte. Bytes that are not about the clock give no message.
///
/// A byte from 0xF8 up can come in the middle of any message, and leaves that message as it was.
pub fn read(reader: Reader, byte: u8) -> (Reader, Option<Message>) {
    match (byte, reader) {
        (TICK, _) => (reader, Some(Message::Tick)),
        (START, _) => (reader, Some(Message::Start)),
        (CONTINUE, _) => (reader, Some(Message::Continue)),
        (STOP, _) => (reader, Some(Message::Stop)),
        (0xF8.., _) => (reader, None),
        (POSITION, _) => (Reader::Position, None),
        (0x80.., _) | (_, Reader::Nothing) => (Reader::Nothing, None),
        (low, Reader::Position) => (Reader::PositionLow(low), None),
        (high, Reader::PositionLow(low)) => {
            let steps = u16::from(high) << 7 | u16::from(low);
            (Reader::Nothing, Some(Message::Position(steps)))
        }
    }
}
