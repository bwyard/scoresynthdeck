# Testing

## What can hurt somebody

How likely and how bad go from 1 to 3. The highest product comes first. "Not covered" is a gap, not a plan.

| What goes wrong | Likely | Bad | Covered by | Not covered |
|---|---|---|---|---|
| A song is lost or damaged, or loses its samples | 2 | 3 | Files: `files.rs`, `app.rs`, `samples.rs` | Full disk, no permission, a file that another program holds, a power cut between two steps, and whether anybody is told |
| A note hangs | 3 | 2 | Notes: `hold.rs`, `hands.rs`; the end of every sound: `playing.rs` | A keyboard that is pulled out while a key is down |
| The sound is gone and nobody says so | 3 | 2 | No sound at the start: `app.rs`, the window tests | A speaker that is pulled out while it plays |
| A sudden loud sound | 2 | 3 | Nothing goes above full: `playing.rs`, `effects.rs`, `volume.rs` | Damaged settings that lose the volume, old keys that all sound when a speaker comes back |
| It crackles | 2 | 2 | Clicks and jumps: `playing.rs`, `volume.rs`, `effects.rs`; two cores give the same: `second_core.rs` | Whether the sound thread makes memory or waits, how fast it is, a real sound card |
| Wrong pitch or time | 2 | 2 | `sounds.rs`, `playing.rs`, `sections.rs`, the real app on Linux | Whether a whole song still sounds as before |
| The app freezes or stops | 1 | 3 | Lints that forbid a panic | Rubbish in a song, in the settings or from a MIDI device, a sound helper that dies |
| The window shows something else than the deck does | 2 | 2 | The types come from the Rust code; the real app on Linux | Whether the pretend deck of the window tests does what the real one does |
| The microphone listens without being asked | 1 | 3 | Only a button opens it: `app-recording.test.ts`, `app-settings.test.ts`, `app.rs` | A real microphone: the test of the real app never opens one |
| An update fails | 1 | 3 | Songs from every older version open: `files.rs` | There is no installer yet, so neither is a test for one |

### On the deck itself

The deck is a Raspberry Pi 5 with a small Linux that starts straight into this app. There is no keyboard and no
desktop to get out of a problem, so whatever goes wrong has to get better by itself or say what to do on its
own screen. Windows is only for developers: the code has to build there, and that is all.

| What goes wrong | Likely | Bad | A test on the PC can show | Only the real deck can show |
|---|---|---|---|---|
| The power goes off at any moment | 3 | 3 | After a cut between any two steps of saving, the old song or the new one opens, whole. With a pretend disk that forgets what was not made safe | Whether the card keeps its word: pull the plug a hundred times while it saves |
| The card is full, worn out or can only be read | 2 | 3 | Every step of saving fails once: it is said, the last good song stays, and it is tried again | How a dying card behaves: slow, or wrong without an error |
| The app stops, or the sound does | 2 | 3 | A sound helper that dies gives silence and a message, no endless wait. After the app is killed the song is there again | That something starts the app again, within seconds, and that it does not go round for ever. Nothing does that yet |
| Nobody can get out of a problem | 2 | 3 | Every message about a problem says so on the screen, and everything can be reached with the buttons beside it | A person with only the deck in their hands |
| The Pico panel is not there at the start, or goes | 2 | 2 | It is looked for again every two seconds, and what was held is let go | The real USB plug, and the order in which things start |
| The screen is not there at the start | 1 | 3 | Nothing: it is a matter of Linux and the cable | All of it |
| The speaker or sound card is not there at the start, or goes | 2 | 3 | It is said, and nothing old sounds when it comes back | The real sound card, and how long it takes to start |
| The Pi is slow or hot | 2 | 2 | How much time the sound takes next to a sum that is always the same, and that a slow window stops nothing | Real time on its own processor, also after an hour in a closed case |
| An update fails | 1 | 3 | Songs of every older version open | Going back to the version before, by itself. Neither updates nor that exist yet |

## All tests

`pnpm check` runs lint, types and these tests:

| What | Where |
|---|---|
| The window, with a pretend deck | `ui/src/App.test.ts` |
| Accessibility mistakes on every page, found by axe | `ui/src/a11y.test.ts` |
| The list of steps, and changing one note | `ui/src/app-steps.test.ts`, `ui/src/listing.test.ts`, `crates/deck-core/tests/notes.rs` |
| Writing with the keys, playing from a step, many lines at once, finer steps | `ui/src/app-steps-more.test.ts`, `crates/deck-core/tests/spans.rs` |
| How loud each layer and the beat are, and taking a layer out | `ui/src/layering.test.ts`, `crates/deck-core/tests/levels.rs` |
| A part that is different in one place: what is changed here stays here, the rest goes along, and the way back | `ui/src/only-here.test.ts`, `crates/deck-core/tests/only_here.rs`, inside `crates/deck-sim/src/recorder.rs` |
| Layers of different length: a round sounds as if it were written out, nothing is lost and a voice does not click | `ui/src/rounds.test.ts`, `crates/deck-core/tests/rounds.rs` |
| A loop that is kept for other songs: its own sounds, its length, the speed, a file that is damaged or gone | `ui/src/keeping.test.ts`, `crates/deck-core/tests/kept.rs`, inside `crates/deck-sim/src/loops.rs` |
| A sound file for every layer: all equally long, nothing lost or twice, what is off is named, stopping | `ui/src/apart.test.ts`, `crates/deck-core/tests/stems.rs`, inside `crates/deck-sim/src/apart.rs` |
| Note names, song changes, arrows and OK | `ui/src/pure.test.ts`, `ui/src/steer.test.ts` |
| Everything fits on the handheld, with each of the three screens | `ui/src/device/*.test.ts` |
| Drawing, easier playing, effects, Shape and Move | the test with that name in `ui/src` |
| The instrument: every sound is heard, notes start in time, nothing gets too loud | `crates/deck-core/tests` |
| Every key plays its own note, and the sliders do what their words say | `crates/deck-core/tests/sounds.rs` |
| Our own synths are in tune within 2 cents, without false tones, as loud on every octave, and hold for a minute at every end of their sliders | `crates/deck-synths/tests/proof.rs` |
| Our own synths are as loud as the others, and one that plays a note at a time slides and goes back to the key below | `crates/deck-core/tests/own.rs` |
| How a part ends: silence, rise and fade | `crates/deck-core/tests/endings.rs`, `ui/src/ending.test.ts` |
| Fills: layers and beats in only the last bar, or in all others | `crates/deck-core/tests/fills.rs` |
| Hearing the change from one part to the next | `crates/deck-core/tests/around.rs`, `ui/src/app-build.test.ts` |
| Files, recording, MIDI | inside the files in `crates` |
| Samples: pitch, false tones, clicks, who stops whom, the same song twice | `crates/deck-core/tests/sampler.rs`, inside `crates/deck-core/src/sample.rs` |
| Finding the hits in a recording | `crates/deck-core/tests/chop.rs` |
| WAV files of every kind, broken ones and rubbish | inside `crates/deck-sim/src/wav.rs` |
| Samples that moved, were renamed, are gone or changed, drum kits, a full disk | inside `crates/deck-sim/src/samples.rs`, `kits.rs` and `app/sampler.rs` |
| The pages for samples, kits and cutting | `ui/src/app-sampler.test.ts` |
| Jobs for MIDI knobs and pedals, with made-up messages | `crates/deck-sim/src/jobs.rs`, `ui/src/app-midi.test.ts` |

`pnpm test` also measures how much of `ui/src` the tests use, and fails when that gets less than the numbers
in `ui/vite.config.ts`. Axe does not look at colours.

`pnpm test:app` builds the real app and presses its buttons, both in the window and with only the deck's
screen. It listens to what is played:

- whether the theremin is in tune, also when it is recorded or drawn
- which notes a scale, a chord and an arpeggio play
- whether the volume of everything makes it softer and silent, and stays when a new song begins
- whether a note that is changed follows the group of its layer and the volume
- whether echo and reverb are heard and end, and whether Move moves the pitch
- whether a note in the list of steps is heard when it is added, changed or gone to
- whether a sample is in tune on the keys, is cut at its hits, comes back with its song, and is named when it is missing

It makes a whole song from empty to sound file with only the page **Notes**, and another one with **Build**. That one
has a layer that goes round every bar and is silent in one place only, a silence, a rise, a fade and a fill. It listens to both files, and to those of
every layer, and puts a loop of it in a song with another speed. A song with two of our own synths, one in a loop
of one bar, is saved and opened again, and its sound file must stay the same to the last byte. It saves
and opens a song, and checks that all text fits, with each of the three screens too. It uses a screen and a sound card that are not real, and never a microphone. It
only runs on Linux, and needs
`tauri-driver` and the packages that `.github/workflows/ci.yml` installs. After a change in `real-app` only,
`pnpm vitest run --root real-app` is enough.

The Rust tests also write the types in `ui/src/types`. Change those in the Rust code.

- The firmware builds with `cargo build --release` in `firmware/panel` (needs
  `rustup target add thumbv6m-none-eabi`). Its test on a simulated Pico is started by hand:
  see `firmware/panel/simulate`
- `cargo run --release --example speed -p deck-core` measures how much time the sound takes, for one note and for twelve
- `cargo run --release --example samples -p deck-core -- <folder>` writes a few sound files that are played with samples

Not tested: samples on a real Pi, with its speed and memory, recordings with real voices and instruments, a real sound card on Linux, a MIDI keyboard or any other MIDI device, a real Pi, Pico or screen.
