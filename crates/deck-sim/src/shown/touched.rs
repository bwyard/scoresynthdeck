use deck_panel::{Button, Control};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename = "Control")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Touched {
    Turn {
        knob: u8,
        by: i8,
    },
    Lowest {
        note: u8,
    },
    Press {
        button: &'static str,
    },
    /// A button was let go, so that holding it can mean something else.
    Release {
        button: &'static str,
    },
    /// Something on another device that has this as its job.
    Do {
        command: &'static str,
    },
}

/// The same with the time, because the window can hang and hear of it much later.
#[derive(Clone, Debug, Serialize)]
pub struct Touch {
    #[serde(flatten)]
    touched: Touched,
    /// In milliseconds, as the window counts them.
    at: u64,
}

impl Touch {
    pub fn now(touched: Touched) -> Self {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let at = since.map_or(0, |since| since.as_millis() as u64);
        Self { touched, at }
    }
}

fn button_name(button: Button) -> &'static str {
    match button {
        Button::Play => "play",
        Button::Record => "record",
        Button::Click => "click",
        Button::Undo => "undo",
        Button::Sounds => "sounds",
        Button::OctaveDown => "octaveDown",
        Button::OctaveUp => "octaveUp",
        Button::Up => "up",
        Button::Left => "left",
        Button::Ok => "ok",
        Button::Right => "right",
        Button::Down => "down",
    }
}

impl From<Control> for Touched {
    fn from(control: Control) -> Self {
        match control {
            Control::Turn { knob, by } => Self::Turn { knob, by },
            Control::Lowest(note) => Self::Lowest { note },
            Control::Press(button) => Self::Press {
                button: button_name(button),
            },
            Control::Release(button) => Self::Release {
                button: button_name(button),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json, to_value};

    #[test]
    fn the_window_is_told_what_was_touched() -> Result<(), serde_json::Error> {
        let shown = |control| to_value(Touched::from(control));
        let expected: [(Control, Value); 4] = [
            (
                Control::Turn { knob: 2, by: -1 },
                json!({ "kind": "turn", "knob": 2, "by": -1 }),
            ),
            (Control::Lowest(36), json!({ "kind": "lowest", "note": 36 })),
            (
                Control::Press(Button::OctaveUp),
                json!({ "kind": "press", "button": "octaveUp" }),
            ),
            (
                Control::Release(Button::Ok),
                json!({ "kind": "release", "button": "ok" }),
            ),
        ];
        for (control, wanted) in expected {
            assert_eq!(shown(control)?, wanted);
        }
        Ok(())
    }
}
