//! The MIDI devices that the deck can send its beat to.

use crate::midi::label;
use midir::{MidiOutput, MidiOutputConnection};

/// What the deck calls itself.
pub const NAME: &str = "synth deck";

/// On Linux what the deck opened itself is in the list of devices too.
pub fn is_own(name: &str) -> bool {
    name.strip_prefix(NAME)
        .is_some_and(|rest| rest.starts_with(':'))
}

/// Something that takes MIDI messages.
pub trait Cable: Send {
    /// Says whether it is still there.
    fn send(&mut self, message: &[u8]) -> bool;
}

impl Cable for MidiOutputConnection {
    fn send(&mut self, message: &[u8]) -> bool {
        Self::send(self, message).is_ok()
    }
}

/// A device that is plugged in.
pub struct Socket {
    /// It stays the same when the device is plugged in again.
    pub label: String,
    /// It does not.
    pub id: String,
}

/// Where cables can be plugged in. The tests have one of their own.
pub trait Sockets: Send + Sync {
    fn all(&self) -> Vec<Socket>;
    fn open(&self, id: &str) -> Option<Box<dyn Cable>>;
}

pub struct Real;

impl Sockets for Real {
    fn all(&self) -> Vec<Socket> {
        let Ok(output) = MidiOutput::new(NAME) else {
            return Vec::new();
        };
        let ports = output.ports().into_iter();
        let named = ports.filter_map(|port| Some((output.port_name(&port).ok()?, port.id())));
        named.filter(|(name, _)| !is_own(name)).fold(
            Vec::new(),
            |mut all: Vec<Socket>, (name, id)| {
                let taken: Vec<_> = all.iter().map(|one| one.label.as_str()).collect();
                let label = label(&name, &taken);
                all.push(Socket { label, id });
                all
            },
        )
    }

    fn open(&self, id: &str) -> Option<Box<dyn Cable>> {
        let output = MidiOutput::new(NAME).ok()?;
        let port = output.find_port_by_id(id)?;
        Some(Box::new(output.connect(&port, "beat").ok()?))
    }
}

#[cfg(test)]
pub mod pretend {
    use super::{Cable, Socket, Sockets};
    use crate::app::locked;
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    /// Nothing is plugged in, and no real device is ever opened.
    pub struct NoSockets;

    impl Sockets for NoSockets {
        fn all(&self) -> Vec<Socket> {
            Vec::new()
        }

        fn open(&self, _: &str) -> Option<Box<dyn Cable>> {
            None
        }
    }

    type Sent = Arc<Mutex<Vec<(Instant, Vec<u8>)>>>;

    /// Devices that only exist here, and what was sent to them.
    #[derive(Clone, Default)]
    pub struct Pretend {
        /// Their names. Each is also its number.
        pub there: Arc<Mutex<Vec<&'static str>>>,
        pub opened: Arc<Mutex<Vec<String>>>,
        pub sent: Sent,
    }

    struct Line {
        name: String,
        all: Pretend,
    }

    impl Cable for Line {
        fn send(&mut self, message: &[u8]) -> bool {
            let is_there = locked(&self.all.there).contains(&self.name.as_str());
            if is_there {
                locked(&self.all.sent).push((Instant::now(), message.to_vec()));
            }
            is_there
        }
    }

    impl Sockets for Pretend {
        fn all(&self) -> Vec<Socket> {
            let there = locked(&self.there);
            let socket = |name: &&str| Socket {
                label: (*name).to_owned(),
                id: (*name).to_owned(),
            };
            there.iter().map(socket).collect()
        }

        fn open(&self, id: &str) -> Option<Box<dyn Cable>> {
            locked(&self.opened).push(id.to_owned());
            Some(Box::new(Line {
                name: id.to_owned(),
                all: self.clone(),
            }))
        }
    }
}

#[cfg(test)]
#[cfg(target_os = "linux")]
mod virtual_cables;
