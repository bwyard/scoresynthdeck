# Crates: which part lives where

A plan. Today most of the code is in two big crates, `deck-core` and `deck-sim`. This says into which crates they are
split, so that each one has one job, a clear name and a small way in, like the packages of a monorepo.

## Rules

- **Apps are thin.** An app joins crates together and holds nothing that another app could use
- **One job for each crate**, and the name says which. There is no crate called common, helpers or utils
- **Crates depend in one direction only.** What is lower never knows what is higher
- **Math comes from Prime.** What any music program could use belongs in Score, not here
- **A crate shows little.** Only what others use is public
- A split changes nothing that is heard or seen. The fingerprints of old songs stay the same, to the last bit

## Hardware on both sides

The app is meant to be played with hardware, and to play other hardware. So neither is a special case:

- **In:** the screen, the keyboard of a PC, a MIDI keyboard, a pedal and the panel of the deck all end in the same few
  orders: a note, a button, a knob, how hard. The engine never knows where one came from
- **Out:** notes, knob turns, the clock and the lights of buttons leave the same way, whatever listens: the screen, other
  gear, the panel
- What is connected can come and go while it plays. Without any of it the app works as before
- The crates from `deck-song` to `deck-engine` know no window, no disk, no MIDI and no operating system. So the same
  ones run on the PC and on the computer in the deck
- Each kind of hardware has one crate, with a pretend one for the tests

## Today

- 44 of the files in `deck-core` need each other in one circle. So they can't be cut apart as they are
- In `deck-sim` 14 files do
- The jobs need no other file of `deck-sim`

## The crates

From low to high. Each may use the ones above it in the list.

| Crate | Its job | From |
|---|---|---|
| `score-cables` | boxes, cables and movers | is there |
| `deck-sounds` | what a sound says about itself: its name, what it is, and what its knobs do. It makes no sound | is there |
| `deck-synths`, `deck-models` | our synths and modeled instruments | are there |
| `deck-clock` | the beat that is shared with other gear | is there |
| `deck-panel` | the keys, pads, knobs and buttons of the real deck as messages. The firmware uses it too | is there |
| `deck-song` | the song as data and what can be changed in it. It makes no sound | is there for everything that names no sound. Still in `deck-core`: `song`, `sections`, `notes`, `span`, `split`, `sweep`, `rig` |
| `deck-voices` | a note becomes sound: every synth, the sampler, presets, envelope, movement | `sounds`, `family`, `score`, `sampler`, `presets`, `shape`, `movement` |
| `deck-effects` | the sound goes through effects, in rows, and the limiter | `racks`, `row`, `ready`, `effects`, `limiter` |
| `deck-hands` | what somebody plays: chords, arpeggios, repeats, tapping, words | `hands`, `repeats`, `tapping`, `words` |
| `deck-engine` | joins all of it and plays the song | `deck`, `player`, `table`, `ringing` |
| `deck-controls` | what each button, knob, pad and pedal does, wherever it is, and which lights are on | parts of `deck-sim` and of the window |
| `deck-recorder` | what is played goes into the song, with Undo | is there |
| `deck-files` | songs, kits, samples, shows and sound files on the disk | is there |
| `deck-midi` | notes, knobs and the clock from and to other gear | `midi`, `beat`, `pulse` |
| `deck-audio` | speakers, microphone and the sound thread | `audio`, `mic`, `sound_thread` |

The apps move to `apps/`: the PC app (now `deck-sim`), and later the one for the deck itself. The window stays in `ui`.

## Order

1. `deck-recorder` and `deck-files` (done): little depended on them, so they showed whether this works well. Then
   `deck-sounds` (done): our synths and the models had the same description each for themselves. `deck-core` has its own
   list with what plays each sound, until `deck-voices` is there
2. `deck-song`: opens the big circle. The settings of a sound are data and go here, what makes the sound goes to
   `deck-voices`. It is the hardest step, so it goes in parts:
   - What names no sound (done): time, the keys and pads, help for the keys, the mixer, the settings of sounds and
     effects, and when a note plays. `deck-core` gives all of it on under the same names
   - What every sound says about itself, as data below what plays it. A `Part` asks the list of sounds where its knobs
     are at first, and today that list also says what plays each of them
   - `Part`, `Note`, `Layer` and `Song`, and all that changes them
   - `rig`: its boxes and cables are a `Patch` of `score-cables`, which also plays it. What it says has to come apart
     from what plays it first
3. `deck-voices`, `deck-effects`, `deck-hands`. What is left of `deck-core` is `deck-engine`
4. `deck-midi`, `deck-audio` and `deck-controls`, and the app moves to `apps/`

One crate is one pull request, with nothing else in it.
