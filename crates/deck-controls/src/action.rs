//! The one list of all actions that have a name.

use deck_core::{EffectDial, MixDial, ShapeDial};

/// Makes the type, the list of all of them and their names from the same lines, so that none can be forgotten.
macro_rules! commands {
    ($($name:ident => $id:literal,)+) => {
        /// What the window does when it is asked by this name. The screen, the computer keys, the buttons of the deck
        /// and MIDI devices all use these.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[cfg_attr(feature = "types", derive(ts_rs::TS), ts(export))]
        pub enum Command {
            $(#[cfg_attr(feature = "types", ts(rename = $id))] $name,)+
        }

        impl Command {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$name,)+];

            /// It is in the settings of somebody, so it never changes.
            pub const fn id(self) -> &'static str {
                match self {
                    $(Self::$name => $id,)+
                }
            }
        }
    };
}

commands! {
    Play => "play",
    Record => "record",
    Pause => "pause",
    Microphone => "microphone",
    Click => "click",
    Undo => "undo",
    Sounds => "sounds",
    Beat => "beat",
    Songs => "songs",
    Build => "build",
    Settings => "settings",
    Help => "help",
    Back => "back",
    Theremin => "theremin",
    Easy => "easy",
    Repeat => "repeat",
    PreviousSound => "previousSound",
    NextSound => "nextSound",
    Slower => "slower",
    Faster => "faster",
    OctaveDown => "octaveDown",
    OctaveUp => "octaveUp",
    Save => "save",
    NextPart => "nextPart",
    NextSong => "nextSong",
    Panic => "panic",
}

impl Command {
    pub fn of(id: &str) -> Option<Self> {
        ACTIONS.iter().find_map(|action| match action.does {
            Does::Command(command) if command.id() == id => Some(command),
            _ => None,
        })
    }
}

/// What an action does. The first ones are for something that turns, and those from `Hold` on for something that is
/// pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Volume,
    Level(MixDial),
    ThisSound,
    Knob(usize),
    /// How this sound starts and fades, and its filter.
    Shape(ShapeDial),
    /// One of the effects over everything.
    Effect(EffectDial),
    Speed,
    Hold,
    /// One beat of the speed.
    Tap,
    /// While it is down, the song goes a little faster, or slower below zero.
    Push(f32),
    Command(Command),
}

#[derive(Debug)]
pub(crate) struct Action {
    /// It is in the settings of somebody, so it never changes.
    pub id: &'static str,
    /// Its name among the jobs for a MIDI device. Without one it can not be given to those yet.
    pub job: Option<&'static str>,
    pub does: Does,
}

const fn job(id: &'static str, name: &'static str, does: Does) -> Action {
    Action {
        id,
        job: Some(name),
        does,
    }
}

const fn command(name: &'static str, command: Command) -> Action {
    job(command.id(), name, Does::Command(command))
}

/// Only for the screen, the computer keys and the buttons of the deck.
const fn no_job(command: Command) -> Action {
    Action {
        id: command.id(),
        job: None,
        does: Does::Command(command),
    }
}

/// All of them. A new action is one line here, and one above if it is a command.
pub(crate) const ACTIONS: [Action; 48] = [
    job("volume", "Volume", Does::Volume),
    job("one", "Group 1", Does::Level(MixDial::One)),
    job("two", "Group 2", Does::Level(MixDial::Two)),
    job("fade", "Fade", Does::Level(MixDial::Fade)),
    job("thisSound", "This sound", Does::ThisSound),
    job("knob1", "Sound knob 1", Does::Knob(0)),
    job("knob2", "Sound knob 2", Does::Knob(1)),
    job("knob3", "Sound knob 3", Does::Knob(2)),
    job("knob4", "Sound knob 4", Does::Knob(3)),
    job("start", "Sound start", Does::Shape(ShapeDial::Attack)),
    job("soundFade", "Sound fade", Does::Shape(ShapeDial::Release)),
    job("filter", "Sound filter", Does::Shape(ShapeDial::Cutoff)),
    job("edge", "Sound edge", Does::Shape(ShapeDial::Resonance)),
    job("echo", "Echo", Does::Effect(EffectDial::Echo)),
    job("echoTime", "Echo time", Does::Effect(EffectDial::EchoTime)),
    job("reverb", "Reverb", Does::Effect(EffectDial::Reverb)),
    job("room", "Room size", Does::Effect(EffectDial::Room)),
    job("speed", "Speed", Does::Speed),
    job("hold", "Hold notes", Does::Hold),
    command("Play", Command::Play),
    command("Record", Command::Record),
    command("Undo", Command::Undo),
    command("Hold to repeat", Command::Repeat),
    command("Next sound", Command::NextSound),
    command("Previous sound", Command::PreviousSound),
    command("Next part", Command::NextPart),
    command("Next song", Command::NextSong),
    job("tap", "Tap the speed", Does::Tap),
    job("push", "Faster while held", Does::Push(1.0)),
    job("pull", "Slower while held", Does::Push(-1.0)),
    command("Panic", Command::Panic),
    no_job(Command::Pause),
    no_job(Command::Microphone),
    no_job(Command::Click),
    no_job(Command::Sounds),
    no_job(Command::Beat),
    no_job(Command::Songs),
    no_job(Command::Build),
    no_job(Command::Settings),
    no_job(Command::Help),
    no_job(Command::Back),
    no_job(Command::Theremin),
    no_job(Command::Easy),
    no_job(Command::Slower),
    no_job(Command::Faster),
    no_job(Command::OctaveDown),
    no_job(Command::OctaveUp),
    no_job(Command::Save),
];

impl Action {
    pub fn is_press(&self) -> bool {
        matches!(
            self.does,
            Does::Hold | Does::Tap | Does::Push(_) | Does::Command(_)
        )
    }
}

/// What can be given to a MIDI device under this name.
pub(crate) fn job_of(id: &str) -> Option<&'static Action> {
    ACTIONS
        .iter()
        .find(|action| action.id == id && action.job.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_name_of_its_own() {
        for (at, action) in ACTIONS.iter().enumerate() {
            let others = || ACTIONS.iter().skip(at + 1);
            assert!(others().all(|it| it.id != action.id), "{}", action.id);
            let is_free = action.job.is_none() || others().all(|it| it.job != action.job);
            assert!(is_free, "{}", action.id);
        }
    }

    #[test]
    fn every_command_is_in_the_list_and_is_found_by_its_name() {
        for command in Command::ALL {
            assert_eq!(Command::of(command.id()), Some(*command));
        }
        assert_eq!(Command::of("volume"), None);
        assert_eq!(Command::of("makeCoffee"), None);
    }
}
