# deck-clock

The maths of a MIDI clock: play together with another device, as the one that leads or the one that follows.
The app uses it for **Shared beat**, on the page MIDI knobs and pedals in Settings.

It only calculates. It opens no MIDI port, starts no thread and never asks what time it is: you pass the time in.
The same input always gives the same result, and nothing takes memory while it runs.

## Lead
`Lead` gives every message that falls in a stretch of time, with its exact time. Times are in samples, or in
seconds with a rate of 1.

```rust
use deck_clock::{Lead, Message, to_bytes};

let lead = Lead::new(120.0, 48_000.0, 0.0, 0.0).unwrap();
let block: Vec<_> = lead.messages(0.0, 1024.0).collect();
assert_eq!(block[0].message, Message::Start);
assert_eq!((block[1].message, block[1].at), (Message::Tick, 0.0));
assert_eq!((block[2].message, block[2].at), (Message::Tick, 1000.0));
assert_eq!(to_bytes(block[1].message).as_ref(), [0xF8]);

// Faster from sample 1024 on. Keep the new one.
let lead = lead.with_bpm(140.0, 1024.0).unwrap();
let place = lead.beats_at(2048.0);

// To stop, send this and ask for no more messages. To go on later, make a new Lead at that place.
assert_eq!(to_bytes(Message::Stop).as_ref(), [0xFC]);
let lead = Lead::new(140.0, 48_000.0, 90_000.0, place);
```

Ask for stretches that follow each other: the end of one is the beginning of the next.

## Follow
`Follow` takes bytes with the time they came, in seconds, and says what the other device plays.

```rust
use deck_clock::{Follow, State};
use std::num::NonZeroU32;

let four = NonZeroU32::new(4).unwrap();
let follow = Follow::new(four).hear(0.999, &[0xFA]);
let follow = (0..=120).fold(follow, |it, tick| it.hear(1.0 + f64::from(tick) / 48.0, &[0xF8]));
let place = follow.look(3.5);
assert_eq!((place.state, place.bar, place.beat), (State::Running, 1.0, 1.0));
assert!((place.bpm.unwrap() - 120.0).abs() < 1e-9);
assert_eq!(follow.look(4.1).state, State::Lost);
```

- The speed is that of the last two beats. After a change it moves towards the new speed without going past
  it, and has reached it after two beats
- If each tick comes up to 2 ms early or late, the time between ticks is at most 0.123 ms wrong. At 120 beats
  per minute that is at most 0.8 beats per minute, and usually far less. This is after two beats
- The first speed comes after half a beat, and is less exact until there were two beats
- `beats_at` says where the song will be at a time, from a line through the ticks of the last two beats. So a
  shaky clock moves it less than its last tick would
- `begun` counts how often the other device began to play, so nobody has to remember the last state
- A tick that is lost on the way is counted as soon as the next one comes in the old time. Until then the speed
  stays as it was. It finds up to 3 in a row
- After 0.5 seconds without a tick the clock is lost (`LOST_AFTER`). The next tick makes it run again

## Stamps
Many drivers say when a message came, and that is more exact than the moment a program hears of it. `Stamps` puts
those times on your own clock: the message that waited least is taken as one that did not wait. A stamp that can not
be right is left out, and then it is the moment you heard it.

## The rules
- Speed is in beats per minute, and a beat is a quarter note of 24 ticks
- Bars count from 0, and so do the beats in a bar. Beats per bar is a whole number
- Every number is an `f64`, and nothing is rounded unless the name says so

What the messages mean, from a
[description of the MIDI specification](http://midi.teragonaudio.com/tech/midispec/seq.htm) and the
[summary by the MIDI Association](https://midi.org/summary-of-midi-1-0-messages):

- [Start](http://midi.teragonaudio.com/tech/midispec/start.htm) goes to place 0, which is the first tick after it
- [Continue](http://midi.teragonaudio.com/tech/midispec/continue.htm) goes on from where the song stopped, or
  from the last song position, with the first tick after it
- A [song position](http://midi.teragonaudio.com/tech/midispec/ssp.htm) counts sixteenth notes of 6 ticks. It
  should only be sent while the song is stopped
- Ticks after a stop still tell the speed, but do not move the song
- Tick, start, continue and stop can come
  [in the middle of another message](http://midi.teragonaudio.com/tech/midispec/run.htm)

## Limits
- MIDI clock does not say how many beats a bar has. Both sides have to be set to the same number
- A song position reaches 4095.75 beats. `Lead` cannot begin further than that, but can play on past it
- If more than 3 ticks in a row were lost, or so many that the clock was lost too, `Follow` cannot know how many.
  It is behind until the next start or song position. The app then takes the tick nearest to its own beat
- After a stop without a song position, `Follow` goes on with the tick after the last one it heard. Some devices
  go back to the sixteenth note before it. `Lead` always sends the position
- `Lead` gives a start the same time as its first tick. Some devices want about a millisecond between them. For
  those, send the start earlier
- `Lead` gives no ticks while the song is stopped
