# Testing

## What can hurt somebody

How likely and how bad go from 1 to 3. The highest product comes first. "Not covered" is a gap, not a plan.

| What goes wrong | Likely | Bad | Covered by | Not covered |
|---|---|---|---|---|
| A song is lost or damaged, or loses its samples | 2 | 3 | Every step of saving fails once, and the power goes off after every step: `app/faults.rs` with the disk of `crates/deck-files/src/pretend.rs`; files, recordings that can not be read, and numbers that a wrong clock gives twice: `crates/deck-files/src/tests`, `app.rs`; samples that moved, are gone or changed: `crates/deck-files/src/samples.rs`; a kept sound that is changed, thrown away or damaged: `sounds.rs`; whatever is played live, the files stay the same to the last byte, also after a crash: `app/stage.rs`, `real-app/live.test.ts`; a second copy of the app only says that it is open already: `only_one.rs`, `real-app/window.test.ts` | What a real card does when it wears out |
| A note hangs | 3 | 2 | Notes: `hold.rs`, `hands.rs`; a MIDI device that is pulled out: `midi.rs`; any order of MIDI messages: `rubbish.rs`; Panic lets go of everything: `next.rs` | A real keyboard, and a panel that is pulled out of a real deck |
| The sound is gone and nobody says so | 3 | 2 | No sound at the start: `app.rs`; a speaker that goes and comes back, a helper that breaks: `app/faults.rs`, `app-trouble.test.ts` | A real sound card that is pulled out |
| A sudden loud sound | 2 | 3 | Nothing goes above full: `playing.rs`, `effects.rs`, `volume.rs`, `rubbish.rs`; old keys do not sound on a new speaker, and settings survive a power cut: `app/faults.rs`; damaged settings begin softly, cost only what can not be read, and stay beside the next ones: `gear.rs`, `app.rs` | A real loudspeaker |
| It crackles | 2 | 2 | The sound thread asks for no memory and waits for no lock, whatever is played: `sound_thread.rs`, `clippy.toml`; clicks: `playing.rs`, `volume.rs`, `effects.rs`; how long it takes: `speed.rs` | A real sound card, and the time on a Pi |
| Wrong pitch or time | 2 | 2 | Every sound is as before: `every_sound.rs`; whole songs too: `known.rs`, `mixer.rs`; `sounds.rs`, `playing.rs`, `sections.rs`, the real app on Linux | For each sound: how hard its key is hit, and a long fade |
| The deck and another device are not in time | 2 | 2 | Every tick goes out when its beat is heard, shaky clocks, lost ticks, a clock that is gone, jumps, two decks for hours: `app/in_time.rs`, `beat/leading.rs`, `deck-clock`; real cables that only exist in Linux: `virtual_cables.rs`, `real-app/midi.test.ts` | A real drum machine or synth, MIDI in Windows, and how late a real sound card really is |
| The app freezes or stops | 1 | 3 | Rubbish in songs, settings, recordings and MIDI: `rubbish.rs`; files that are too large: `crates/deck-files/src/tests`; a stuck window, a broken helper: `app/faults.rs`; Stop and Panic while the window hangs: `app/stage.rs`, `real-app/live.test.ts`; lints that forbid a panic | A slow card: opening a song and beginning a new one wait for it in the window |
| The window shows something else than the deck does | 2 | 2 | The same cases for the real and the pretend deck: `contract.rs`, `contract.test.ts`; the types come from the Rust code; the real app on Linux | Sound cards and microphones, which only the real app has |
| The microphone listens without being asked | 1 | 3 | Only a button opens it: `app-recording.test.ts`, `app-record.test.ts`, `app-settings.test.ts`, `app.rs`. It closes when somebody leaves the page, also when it is not open yet | A real microphone. The Rust tests can't open one, and the only one that the test of the real app has hears the app itself |
| An update fails | 1 | 3 | Songs from every older version open: `crates/deck-files/src/tests/versions.rs` | There is no installer yet, so neither is a test for one |

### On the deck itself

The deck is a Raspberry Pi 5 with a small Linux that starts straight into this app. There is no keyboard and no
desktop to get out of a problem, so whatever goes wrong has to get better by itself or say what to do on its
own screen. Windows is only for developers: the code has to build there, and that is all.

| What goes wrong | Likely | Bad | A test on the PC can show | Only the real deck can show |
|---|---|---|---|---|
| The power goes off at any moment | 3 | 3 | After a cut between any two steps of saving, the old song or the new one opens, whole. With a pretend disk that forgets what was not made safe | Whether the card keeps its word: pull the plug a hundred times while it saves |
| Somebody records and the power goes off right after | 3 | 2 | A recording is written down as soon as it ends, and not only every two seconds, without anybody waiting for the disk: inside `crates/deck-sim/src/app.rs` | |
| The card is full, worn out or can only be read | 2 | 3 | Every step of saving fails once: it is said, the last good song stays, and it is tried again | How a dying card behaves: slow, or wrong without an error |
| The app stops, or the sound does | 2 | 3 | A sound helper that dies gives silence and a message, no endless wait. After the app is killed the song is there again | That something starts the app again, within seconds, and that it does not go round for ever. That belongs to its Linux and not to this app, see [hardware](docs/hardware.md). Nothing does it yet |
| Nobody can get out of a problem | 2 | 3 | Every message about a problem says so on the screen, and everything can be reached with the buttons beside it | A person with only the deck in their hands |
| The Pico panel is not there at the start, or goes | 2 | 2 | It is looked for again every two seconds, and what was held is let go | The real USB plug, and the order in which things start |
| The screen is not there at the start | 1 | 3 | Nothing: it is a matter of Linux and the cable | All of it |
| The speaker or sound card is not there at the start, or goes | 2 | 3 | It is said. It is looked for every two seconds, and then the sound goes on as loud as it was, without old keys | The real sound card, and how long it takes to start |
| The Pi is slow or hot | 2 | 2 | How much time the sound takes next to a sum that is always the same, and that a slow window stops nothing | Real time on its own processor, also after an hour in a closed case |
| An update fails | 1 | 3 | Songs of every older version open | Going back to the version before, by itself. Neither updates nor that exist yet |

## All tests

`pnpm check` runs lint, types and these tests:

| What | Where |
|---|---|
| The window, with a pretend deck | `ui/src/App.test.ts` |
| The drawn deck the computer opens with: places and names from the design, sliders, pads, keys and knobs | `ui/src/desk.test.ts`, `ui/src/device/chosen.test.ts` |
| Trying layouts and sizes: every button and slider works in each layout, all of it fits in the case, Tab follows the layout, it has its true size on a very large screen too, and it keeps drawing in a large window while a song plays | `ui/src/trying.test.ts`, `ui/src/ruler.test.ts`, `ui/src/device/layouts.test.ts`, `real-app/layouts.test.ts` |
| Accessibility mistakes on every page, found by axe | `ui/src/a11y.test.ts` |
| The list of steps, and changing one note | `ui/src/app-steps.test.ts`, `ui/src/listing.test.ts`, `crates/deck-core/tests/notes.rs` |
| Writing with the keys, playing from a step, many lines at once, finer steps | `ui/src/app-steps-more.test.ts`, `crates/deck-core/tests/spans.rs` |
| How loud each layer and the beat are, and taking a layer out | `ui/src/layering.test.ts`, `crates/deck-core/tests/levels.rs` |
| Splitting a layer by sound: the song is heard as before to the last bit, also while it plays, with too few voices, pads that end each other and synths that play one note at a time. No note is lost, a part that is different in one place is split there too, and one Undo makes it one layer again | `crates/deck-core/tests/split.rs`, `ui/src/layering.test.ts`, inside `crates/deck-recorder/src/recorder/tests` and `crates/deck-files/src/tests` |
| A part that is different in one place: what is changed here stays here, the rest goes along, and the way back | `ui/src/only-here.test.ts`, `crates/deck-core/tests/only_here.rs`, inside `crates/deck-recorder/src/recorder/tests` |
| Layers of different length: a round sounds as if it were written out, nothing is lost and a voice does not click | `ui/src/rounds.test.ts`, `crates/deck-core/tests/rounds.rs` |
| Slow moves of a knob: a filter that opens over 16 bars gets brighter bar by bar in the sound file, without a jump, the same live, in a file and in the files of the layers. The hand wins, and old songs stay as they were | `crates/deck-core/tests/sweeps.rs`, inside `crates/deck-core/src/sweep.rs` and `crates/deck-recorder/src/recorder/tests`, `ui/src/sweeping.test.ts`, `real-app/build.test.ts` |
| A loop that is kept for other songs: its own sounds, its length, the tempo, hearing it first, throwing it away, a file that is damaged or gone | `ui/src/keeping.test.ts`, `crates/deck-core/tests/kept.rs`, inside `crates/deck-sim/src/loops.rs` |
| A sound that is kept for every song: the same sample by sample for every synth, its own copy in each song, names, undo, a full disk or a power cut at every step, a file that is damaged, newer or gone | inside `crates/deck-sim/src/sounds.rs`, `ui/src/app-mine.test.ts`, `real-app/sounds.test.ts` |
| Choosing sounds: every sound is in one family, as it was in the version before, and is found by touch, arrows and letters. Which kinds show, also after a damaged setting or when a version starts with fewer. Recent, favorites and the way back to the sound before | `crates/deck-core/tests/choosing.rs`, `ui/src/choosing.test.ts`, `ui/src/showing.test.ts`, `ui/src/returning.test.ts`, inside `crates/deck-sim/src/used.rs` |
| Save keeps the song in Songs and makes no sound file. Export keeps it too, and makes one, also when it is pressed twice | inside `crates/deck-sim/src/contract.rs` and `crates/deck-sim/src/app.rs`, `ui/src/app-recording.test.ts`, `real-app/window.test.ts` |
| A sound file for every layer: all equally long, nothing lost or twice, what is off is named, stopping | `ui/src/apart.test.ts`, `crates/deck-core/tests/stems.rs`, inside `crates/deck-sim/src/apart.rs` |
| The mixer: turned back it is the old song to the last bit, place, delay and reverb of one sound only, room for the kick, off and solo, no clicks, never too loud, and the files for each layer | `crates/deck-core/tests/mixer.rs`, inside `crates/deck-core/src/strip.rs`, `ui/src/mixer.test.ts`, `real-app/mixer.test.ts` |
| Buttons that are off the screen for now: they are on no page, no knob does them, and a song that uses them says so truthfully and can still be changed | `ui/src/off-screen.test.ts`, `ui/src/calm-pages.test.ts` |
| Note names, song changes, arrows and OK | `ui/src/pure.test.ts`, `ui/src/steer.test.ts` |
| An arrow or OK that is held, and the groups of a page | `ui/src/holding.test.ts`, `ui/src/jump.test.ts` |
| How long the loop is: the first recording says it, any length can be picked while it plays, the loop never jumps, nothing is lost, and a lock only lets it get longer | `ui/src/app-loop.test.ts`, `crates/deck-core/tests/lengths.rs`, inside `crates/deck-recorder/src/recorder/tests` and `app/loop_length.rs` |
| The arrows reach everything on every page, and go over no row | `real-app/arrows.test.ts` |
| Everything fits on the case, and words and buttons on the 8 inch screen are large enough | `ui/src/device/*.test.ts`, `ui/src/size.test.ts` |
| Drawing, easier playing, effects, Shape and Move | the test with that name in `ui/src` |
| The instrument: every sound is heard, notes start in time, nothing gets too loud | `crates/deck-core/tests` |
| Noise like wind and rain sounds the same whatever plays beside it, also on another thread. It is never far too loud. Every sound at every end of Shape. | `crates/deck-core/tests/own_noise.rs`, `crates/deck-core/tests/corners.rs` |
| Play from the start is the same as the sound file, sample by sample, for every sound, also when other notes, another song, delay or reverb were still ringing. Those end within a moment and without a click. A key that is held goes on. | `crates/deck-core/tests/again.rs` |
| Every key plays its own note, and the sliders do what their words say | `crates/deck-core/tests/sounds.rs` |
| Swing: any notes sound as if somebody had written them late, live and in every file and from any place. None is lost or comes twice while it is turned, and at 0 it is the old song | `crates/deck-core/tests/swing.rs`, `ui/src/swinging.test.ts`, inside `crates/deck-core/src/swing.rs` and `crates/deck-recorder/src/recorder/tests` |
| Robot voice, the next word with every key: from the chosen word on and round, one word for a chord, a new one for every note of an arpeggio or a repeat, as if a hand had turned the knob, and recorded word by word | `crates/deck-core/tests/words.rs`, `crates/deck-sim/src/app/rolls.rs`, `ui/src/talking.test.ts` |
| Hold to repeat: every hit is where the song has it, sample by sample, also with swing, on two pads at once and when the length changes. The last one ends, none is lost or doubled, and one Undo takes back what came from one hold | `crates/deck-core/tests/repeat.rs`, `ui/src/repeating.test.ts`, inside `crates/deck-recorder/src/recorder/tests` and `app/rolls.rs` |
| Quantize: a note goes to the nearest step, or as much of the way as somebody wants, and stays as long as it was. None is lost, not at the end of the loop either, and no two equal ones are on top of each other. An early hit is heard once, and then in the next round. One Undo brings a layer back. A voice and the theremin never move | `crates/deck-core/tests/pull.rs`, `ui/src/pulling.test.ts`, inside `crates/deck-recorder/src/recorder/tests` and `app/pulls.rs` |
| Triplets and 32nds in the beat: they sound as the same notes in a layer, in every bar and with swing. A beat without them is written and sounds as before. Whatever the page shows, no note is left out without a word | `crates/deck-core/tests/hits.rs`, `ui/src/hits.test.ts`, `ui/src/beating.test.ts` |
| The beat grid: every sound of a part has a row, a touch puts in or takes out exactly what the page says, notes between the steps are seen, and one Undo brings all of them back. A knob turns only itself, in every note of the chosen row, and the piano keeps its own sound. A row without notes waits with a sound of its own. The name, the knobs, More and the knobs of MIDI devices are always of the same row. A mouse can click the whole last step | `crates/deck-core/tests/notes.rs`, `crates/deck-sim/src/app.rs`, `ui/src/app-grid.test.ts`, `real-app/desk.test.ts` |
| A note that plays only sometimes: the same rounds every time, alone, with other layers and in every file, and from any place the song can begin. About as often as it says, and a chord is never torn apart. A note of the piano that gets the sound of a pad plays as if that pad was hit, and has its old pitch back with the piano. A song without them is written and sounds as before | `crates/deck-core/tests/chance.rs`, `ui/src/extras.test.ts`, inside `crates/deck-recorder/src/recorder/tests` and `files.rs` |
| Our own synths are in tune within 2 cents, without false tones, as loud on every octave, and hold for a minute at every end of their sliders | `crates/deck-synths/tests/proof.rs` |
| The filters of our own synths follow their formula: within 0.5 dB up to 3 kHz, and how much less exactly up to 10 kHz | inside `crates/deck-synths/src/ladder.rs` and `chip.rs` |
| The 91 sounds of BeepBox FM: overtones as BeepBox itself makes them, pitch, envelopes and loops as its formulas say, in tune, as loud as each other on every octave, no click, and heard at every end of their sliders | `crates/deck-synths/tests/beepbox.rs`, inside `crates/deck-synths/src/beepbox/mod.rs` |
| Our own synths are as loud as the others, and one that plays a note at a time slides and goes back to the key below | `crates/deck-core/tests/own.rs` |
| The sounds that came later: in tune within 2 cents, heard at both ends of every slider on low and high keys, within full level with twelve notes, and every slider does what its words say | `crates/deck-core/tests/more_sounds.rs`, inside `crates/deck-core/src/score.rs` and `model.rs` |
| How a part ends: silence, rise and fade | `crates/deck-core/tests/endings.rs`, `ui/src/ending.test.ts` |
| Fills: layers and beats in only the last bar, or in all others | `crates/deck-core/tests/fills.rs` |
| Hearing the change from one part to the next | `crates/deck-core/tests/around.rs`, `ui/src/app-build.test.ts` |
| The next part begins exactly at the next bar, also after 1000 presses at random, and can be taken back. Panic is silent within 20 thousandths of a second, without a click, and the beat goes on in time | `crates/deck-core/tests/next.rs` |
| Playing live: nothing is saved, both ways to end it, a crash, closing the app, the lock and what it stops, buttons and a pedal without the window | inside `crates/deck-sim/src/app/stage.rs`, `ui/src/app-live.test.ts`, `real-app/live.test.ts` |
| A show: the next song begins exactly where the old one ends, to the sample. The old one sounds the same until then, and the new one as if it was opened by itself. No click, no key that hangs, the delay rings out, and its memory is given back | `crates/deck-core/tests/shows.rs` |
| A show in the app: a song that is damaged or goes away, changes that are offered at the end, no file that changes, a new speaker, a recording that keeps its song, ending it in the moment of a change, and a list that survives a power cut | inside `crates/deck-sim/src/app/show_tests.rs` and `crates/deck-files/src/shows.rs`, `ui/src/app-show.test.ts`, `real-app/live.test.ts` |
| The tempo by hand: taps at random tempos, late ones and wrong ones, and a push that is never saved and ends by itself when the window hangs or the pedal is pulled out | inside `crates/deck-core/src/tapping.rs` and `crates/deck-sim/src/app/show_tests.rs`, `crates/deck-core/tests/shows.rs`, `ui/src/app-show.test.ts` |
| Files, recording, MIDI | inside the files in `crates` |
| Samples: pitch, false tones, clicks, who stops whom, the same song twice | `crates/deck-core/tests/sampler.rs`, inside `crates/deck-core/src/sample.rs` |
| Finding the hits in a recording | `crates/deck-core/tests/chop.rs` |
| WAV, MP3, FLAC and AIFF files of every kind, broken ones and rubbish. The tones in `crates/deck-files/src/tones` were made for these tests with FFmpeg | inside `crates/deck-files/src/wav.rs` and `sound_file.rs` |
| A song with all its sounds in one file: alone in an empty folder it sounds the same, a sound that is gone is named, a failure or power cut at any step, and files from strangers: cut off, damaged, rubbish, two pieces with one name or in one place, paths out of the folder, pieces that unpack to too much, a newer format. Saving loses no sound that could not be read, and replaces no other song | `crates/deck-files/src/song_file/tests.rs` |
| Saved songs as one file: saved, copied alone to an empty folder and opened by a new app, a song with every kind of sound is the same sample by sample, and each sound that was cut out is named. Songs of older versions become one file each, a failure or power cut at any step loses nothing, and an older version on the same folder takes nothing away | `crates/deck-sim/src/app/one_file.rs`, `crates/deck-files/src/tests/one_file.rs`, `crates/deck-sim/src/app/faults.rs` |
| Samples that moved, were renamed, are gone or changed, drum kits, a full disk | inside `crates/deck-files/src/samples.rs` and `kits.rs`, `crates/deck-sim/src/app/sampler.rs` |
| The pages for samples, kits and cutting | `ui/src/app-sampler.test.ts` |
| Recording onto a pad with a pretend microphone: where the sound begins, a full disk, a microphone that goes, leaving the page | `crates/deck-sim/src/trim.rs`, `crates/deck-sim/src/app/record.rs`, `ui/src/app-record.test.ts` |
| Everything in one song: a sample, two of our own synths, loops of different length, a fill and an ending. It is saved and opened again, loses its speaker, becomes files for each layer, and gives loops to another song, which stay there when they are thrown away. Also the largest samples, and how long they take (`--nocapture`) | `crates/deck-sim/src/app/together.rs` |
| The sound thread asks for no memory and waits for nobody | `crates/deck-sim/src/sound_thread.rs`, with the counter in `crates/deck-watch` |
| A speaker or microphone that complains and goes on, one that only stands still, and a song that the deck does not play any more | inside `crates/deck-sim/src/pulse.rs` and `app/record.rs`, `crates/deck-sim/src/app/faults.rs`, `ui/src/app-trouble.test.ts` |
| A full disk, a power cut, a lost speaker, a broken helper, a stuck window | `crates/deck-sim/src/app/faults.rs`, `ui/src/app-trouble.test.ts` |
| Damaged files and any MIDI message. `PROPTEST_CASES=100000` looks for longer | `crates/deck-sim/src/rubbish.rs` |
| The pretend deck answers as the real one | `crates/deck-sim/src/contract.rs` and `ui/src/contract.test.ts` compare with the same file |
| Every sound and the known songs are as before, and how long the sound takes | `crates/deck-core/tests/every_sound.rs`, `crates/deck-core/tests/known.rs`, `crates/deck-core/tests/speed.rs` |
| Sharing the beat with other MIDI devices: leading, following, start, stop and jumps, plugging in and out, rubbish, and that nothing at all is different when it is off. The clock stays with the song through a long push, after a tapped tempo and from one song of a show to the next, and no note is ever sent. `HOURS=2` lets two decks play together for so long | inside `crates/deck-sim/src/app/in_time.rs` and `in_time/shows.rs` (their first lines are a list of what could go wrong), `crates/deck-sim/src/beat`, `crates/deck-core/tests/led.rs`, `ui/src/app-sharing.test.ts` |
| The maths of a MIDI clock | `crates/deck-clock/tests` |
| Effects made of boxes and cables: loops never run away and end by themselves, no clicks, any patch and any jump in the song | `crates/score-cables/tests` |
| Jobs for MIDI knobs and pedals, with made-up messages. One test goes over the whole list of actions, and one over all jobs from a settings file to the deck | inside `crates/deck-controls/src`, `crates/deck-sim/src/midi/touches.rs` and `app.rs`, `ui/src/app-midi.test.ts`. The names are the same as on the screen: `ui/src/names.test.ts` |
| A small MIDI keyboard with 25 keys: its Pitch, Mod and Sustain buttons are heard, in the numbers that a real one sent, and the piano on the screen goes along with its octave buttons, which send nothing themselves | inside `crates/deck-sim/src/midi.rs`, `ui/src/session.test.ts`, `ui/src/pure.test.ts` |
| Pitch and Mod of a keyboard, for every sound: they come back exactly, nothing clicks, what was recorded stays, and what sets them back. The messages are made up | `crates/deck-core/tests/wheels.rs`, inside `crates/deck-core/src/wheels.rs`, `crates/deck-controls/src/jobs`, `crates/deck-sim/src/midi/touches.rs` and `midi.rs`, `ui/src/app-midi.test.ts` |
| Click notes: only while they are on, and never a name that somebody made up, on every page | `ui/src/clicks.test.ts`, `ui/src/click-names.test.ts`, `crates/deck-sim/src/clicks.rs` |

`pnpm test` also measures how much of `ui/src` the tests use, and fails when that gets less than the numbers
in `ui/vite.config.ts`. Axe does not look at colours.

`pnpm test:app` builds the real app and presses its buttons, both in the window and with only the deck's
screen. It listens to what is played:

- what Crossfader, Group 1, Group 2 and Volume do when the mouse moves them on the drawn deck
- whether the theremin is in tune, also when it is recorded or drawn
- which notes a scale, a chord and an arpeggio play
- whether a pad that is held repeats and ends, and whether every hit of a roll is in the file of the song
- whether what a hand plays while Quantize is on is right on its steps in that file
- whether the volume of everything makes it softer and silent, and stays when a new song begins
- whether a note that is changed follows the group of its layer and the volume
- whether an effect made of boxes is heard after a pad and in the sound file, sounds as before when a box, a cable, a movement or the effect behind it is put in and taken out again, and comes back with its song and with a kept loop
- whether delay and reverb are heard and end, and whether Move moves the pitch
- whether a note in the list of steps is heard when it is added, changed or gone to
- whether a sample is in tune on the keys, is cut at its hits, comes back with its song, and is named when it is missing
- whether a changed sound that is kept plays on a pad of a new song, and stays there when it is thrown away
- whether Panic and Stop from the buttons are heard at once while the window hangs for six seconds, and a press of Play in that time does not begin anything later
- whether a pad is silent when it is off in the mixer, whether Solo ends with its page, and whether a sound that is put to the right is only there in the sound file
- whether another device gets the beat from the first tick to Stop, and can play and stop the deck
- whether a sound that is recorded onto a pad is played by that pad, at the same pitch

It makes a whole song from empty to sound file with only the page **Notes**, and another one with **Build**. That one
has a layer that goes round every bar and is silent in one place only, a silence, a rise, a fade and a fill. It listens to both files, and to those of
every layer, and puts a loop of it in a song with another tempo. A song with two of our own synths, one in a loop
of one bar, is saved and opened again, and its sound file must stay the same to the last byte. It lets a beat swing and
looks in the file when the late step begins. It saves
a song without a sound file, exports one, and opens the song again. It checks that all text fits on the 8 inch screen. It uses a screen and a sound card that are not real, and its only microphone hears what the app plays. It
only runs on Linux, and needs
`tauri-driver` and the packages that `.github/workflows/ci.yml` installs. After a change in `real-app` only,
`pnpm vitest run --root real-app` is enough.

Two tests need MIDI devices that only exist in Linux: `virtual_cables.rs` and `real-app/midi.test.ts`. **The checks on GitHub
leave them out**, because the Linux there has no MIDI (`snd-seq`). Run them on a computer with a normal Linux after a change
in `crates/deck-sim/src/beat`. They only run with
`VIRTUAL_MIDI=1`, after `sudo modprobe snd-seq`, `sudo modprobe snd-virmidi midi_devs=2` and
`sudo chmod a+rw /dev/snd/*`. The app connects to every MIDI device it finds, so pull out your own ones first.
With `--nocapture` the first one says how many milliseconds the ticks and the sound are apart.

The Rust tests also write the types in `ui/src/types`. Change those in the Rust code.

Some tests compare with what was before. Look at what changed before you keep it:

- `CONTRACT_ANSWERS=write cargo test --release -p deck-sim contract` keeps how the real deck answers from now on,
  in `ui/src/test/contract-answers.json`. Then `contract.test.ts` says where the pretend deck has to follow
- `KNOWN_SOUNDS=write cargo test --release -p deck-core --test known` keeps how the known songs sound from now on.
  Listen to them first
- `KNOWN_SOUNDS=write cargo test --release -p deck-core --test every_sound` does the same for every sound by itself, and
  for every choice in its lists. A new sound needs its lines there too. The top of `every_sound.rs` says what is left out
- `speed.rs` compares with a sum, and only for a normal release build. A debug build leaves it out, and with other
  release settings it fails and says why

On GitHub the Rust tests run in two parts and the app's tests in two, side by side. **Rust and the app** is green when
all four are.

`gh workflow run ci.yml --ref <branch> -f again=true` runs only the tests with threads, chance and time in them, five
more times. It stands apart from the check of a pull request and does not count for it. Without `again` there is no need
to start one by hand: a push to a pull request does that.

- The firmware builds with `cargo build --release` in `firmware/panel` (needs
  `rustup target add thumbv6m-none-eabi`). Its test on a simulated Pico is started by hand:
  see `firmware/panel/simulate`
- `cargo run --release --example speed -p deck-core` measures how much time the sound takes, for one note and for twelve
- `cargo run --release --example mixer -p deck-core` does the same for the mixer with everything in it turned
- `cargo run --release --example samples -p deck-core -- <folder>` writes a few sound files that are played with samples
- `cargo run --release --example effects -p deck-core -- <folder>` plays a pad, drums and a lead through each ready effect
  made of boxes. It tells how much louder and how much slower that is, and writes sound files if there is a folder

Not tested: samples on a real Pi, with its speed and memory, recordings with real voices and instruments, a real sound card on Linux, a drum machine or any other MIDI device than the keyboard below, a real Pi, Pico or screen.
Tried by hand: a Korg nanoKEY2 in Windows. Its keys play. What its keys, Pitch, Mod and Sustain send was written down and is in a
test. Whether Pitch, Mod and Sustain are heard with the real one was not tried yet with a version that has them.

## Trying the deck out with somebody

Click notes, in Settings, writes down which buttons somebody presses while it is on. It is off until you turn it on, and
again after the app was closed. Everything stays in one file on that computer, and the page says where. The file has no
sounds, songs, names, files or typed text in it, only names of controls from `ui/src/click-names.ts`. A control that is
not in that list is only written as the list that it is in, or as "Something else".

`pnpm clicks <file>` (needs Bun) makes a short report of it:

- how many arrows it took to reach each thing
- pages that somebody opened and left again within 15 seconds
- presses where nothing happened
- what was taken back with Undo within 5 seconds
- controls that nobody used, and pages that nobody opened

Notes and volume from a MIDI keyboard are not in the file. While a song plays, a press that only changes a number on the
screen can count as one where nothing happened.
