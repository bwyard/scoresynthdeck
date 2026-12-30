# deck-controls

What each button, knob, pad and pedal does, wherever it is.

It has no screen, no MIDI port and no sound. Whoever uses it says what was touched, and asks what that was for.

## The list

Every action that has a name is in `src/action.rs`, and nowhere else. There are two kinds:

- **Something that turns or is held**, such as Volume, Echo or Hold notes
- **A command**, such as Play or Sounds. The window does it. The screen, the computer keys and the buttons of the deck use
  the same commands: the type `Command` in `ui/src/types` is made from this list, so a name that is missing in the
  window, or is there too much, is found by the type check. Notes, and what is changed in a song by hand, are no actions

What has a name as a job can be given to a knob, button or pedal of a MIDI device. The rest is only for the screen, the
computer keys and the buttons of the deck for now.

The `id` of an action is in the settings of somebody. It never changes.

## Jobs

Knows who has which job, and lets something learn one.

```rust
use deck_controls::{Command, Handle, HandleKind, Jobs, Touch};

let pedal = Handle { device: "Pedal".into(), kind: HandleKind::Control, channel: 0, number: 20 };
let to = |place| Touch { handle: pedal.clone(), place, usual: None };

let mut jobs = Jobs::default();
jobs.learn(Some("play"));
// What teaches it does nothing else yet.
assert!(jobs.touched(to(1.0)));
assert!(jobs.touched(to(0.0)));
assert!(jobs.touched(to(1.0)));
assert_eq!(jobs.presses(), [Command::Play]);
```

- A knob only takes hold once it passes the place where the thing is now, so nothing jumps
- `touched` says no when nothing has that job. Then it can be played
- The sustain pedal and Mod have a use without a job. Whoever reads the device says so with `Usual`

| File in `src` | What is in it |
|---|---|
| `action.rs` | the list of all actions |
| `handle.rs` | one thing on a device, and what was touched |
| `jobs.rs` | who has which job, and what was asked for |
| `grip.rs` | when a knob takes hold |
| `wheel.rs` | Pitch and Mod of a keyboard |
| `shown.rs` | what the window shows of it |
