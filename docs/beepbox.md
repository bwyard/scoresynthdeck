# What was taken from BeepBox

[BeepBox](https://github.com/johnnesky/beepbox) (MIT) comes with 176 ready-made sounds. They were read from
`editor/EditorConfig.ts` at commit `355e510099d230d066d95074c16d748d59fe054c`. Of most
kinds only settings were used. The 91 FM sounds are played by **BeepBox FM**, a synth that was adapted from the code
of BeepBox.

| Kind | Sounds | What makes it |
|---|---|---|
| FM | 91 | Four operators, each a sine wave that is heard or that bends another |
| Harmonics | 25 | One wave, put together from 28 overtones |
| Spectrum | 21 | Noise, drawn in 30 bands |
| Chip | 17 | The simple waves of old games |
| Picked string | 12 | A loop that loses its high overtones first |
| Pulse width | 4 | A pulse that is wide or narrow |
| Supersaw | 3 | Seven saws beside each other |
| Noise | 2 | The noise of old games |
| Drumset | 1 | Twelve spectrum drums in one |

## Ready-made sounds
For the 82 sounds that are not FM, noise or a drumset it was worked out what the settings mean: the
first 24 overtones (or 24 bands for a spectrum) after the filters, for three notes, at 0.1, 0.45 and 0.95
seconds. The 24 synths made by Plaits were measured the same way over all their knobs, with the filter of Shape. The number is the
mean difference, in which loud overtones count for more. Up to about 3 dB is near.

| Here | From | Difference | What is not the same |
|---|---|---|---|
| Saw lead | sawtooth lead 1 | 1.3 dB | One voice, not two that are 0.04 semitones apart |
| Synth strings | strings synth 1 | 1.4 dB | One voice, not two. No chorus and no vibrato |
| Reedy lead | PWM overdrive | 1.6 dB | The pulse is not wider in the first tenth of a second |
| Triangle wave | triangle wave | 2.0 dB | |
| Ocarina | ocarina | 2.3 dB | |
| Synth voice | voice synth | 2.4 dB | No chorus and no vibrato |
| Soft voice | voice ooh | 3.1 dB | No vibrato |

Near, but left out:
- We have it: square wave and square lead (Full lead), whistle (Pure bass, played higher)
- Too little of its own: sawtooth lead 2 is Saw lead with the filter further open
- What makes it is missing: the seven saws of supersaw lead and pad, the pulse of mosquito that moves, the slow
  closing filter of polysynth pad, the vibrato of theremin

Not near, from 3.2 dB up:
- Everything that is plucked or has a filter that closes or opens during the note. The filter of Shape stands still
- Organs and choirs with overtones of their own choice. No synth here lets every overtone be set
- Every spectrum sound. They are 4 to 14 dB off: our noise has one peak, and theirs has bands

Not measured: the two noise sounds and the drumset.

## The FM sounds
**BeepBox FM** plays them. The settings are in `crates/deck-synths/src/beepbox/data.rs`, and the synth is in `mod.rs`
beside it. All 91 are ready-made sounds in the groups. Some have another name here, because theirs was taken, or did not
say what is heard: `names.rs` has the names in the order of BeepBox.

Another sound in the middle of a note does not click: the note fades out in 5 milliseconds, is silent for 6 while it
takes the new sound, and fades in in 5 (`between.rs`).

What is below 20 Hz is taken out. Waves of the same pitch that bend each other move the whole sound up and down some
times a second, which nobody hears, but it took more room than the sound itself. Where a filter rings right at the note,
the sound could still get far louder than on the other keys, so from there on it bends softly (`mod.rs`).

With the last three sliders in the middle, a sound is as in BeepBox:
- **Brightness**: how far the waves bend each other and themselves, and how far low-pass filters are open. Above the
  middle A it bends them less far, because that would only add wrong tones
- **Settles**: everything that moves in a note goes up to 5.7 times as fast or as slowly. Tremolo keeps its beat
- **Fades out**: from 0.02 seconds, over its own time, to 3 seconds

### What is different here
BeepBox itself was run for all 91, on two keys, and what it made was taken away from what this synth makes. Of
the 72 without a chorus, 71 cancel out to -16 dB or less, most to between -40 and -60 dB. The pitch of the synth kick
falls smoothly here and in steps there, so its wave is in another place.

| What | Sounds | Here |
|---|---|---|
| Reverb | 71 | Left out. The deck has its own |
| Chorus | 19 | Two copies on one side and the other, not three. It is the chorus of Warm poly, as wide |
| Chords that are strummed, played as an arpeggio, or have an interval of their own | 29 | Every key plays one note |
| Notes that slide into the next one | 2 | Tiny robot and Squeaky mouse begin again |
| Filter that follows how hard a key is hit | 1 | Orchestra hit gets louder, not brighter |
| Tremolo in time with the song | 9 | Always as at 150 beats in a minute, the speed BeepBox begins with |
| Volume that evens out the sounds and high notes | All | Measured for each sound and octave (`levels.rs`) |
| Waves above 0.4 of the sample rate | High notes | Fade out. There they come back as wrong tones |
| Attack of nothing | 42 | 2 milliseconds |

Some sounds have a wave that is 1.5 Hz too high or 1.3 Hz too low on purpose, so that it beats against the others. On low
notes that is a lot: 39 cents at the second C. They are as out of tune as in BeepBox.

### What the numbers do
| Number | What it does |
|---|---|
| `times`, `offset_hz` | Pitch in Hz = `times` × the note + `offset_hz`. With an offset the wave is also upside down |
| `level` | 0 to 15. Strength = `(16^(level / 15) - 1) / 15`, so 15 is all, 10 is 0.36 and 5 is 0.10 |
| Level of one that is heard | Its strength is its loudness |
| Level of one that bends | It moves the wave of the other one by up to 1.5 turns (9.42 radians) × strength |
| `APART` | The operators that are heard are 0, 4, -7.3 and 9.1 cents off. One that bends goes with the one it belongs to: the last heard one, or in `1←3 2←4` its own |
| `feedback` | 0 to 15, in a straight line. 15 bends by 0.3 turns (1.88 radians). It uses the last sample of the bare sine, whatever the level of that operator is |
| `envelopes` | Each multiplies one value over time. A level is first turned into its strength |
| `still`, `moving` | Second-order filters, one after another. `gain` is what is left right at `hz`: 0.71 is flat. An envelope on the filter multiplies `hz` |
| `fade_in` | Seconds, in a straight line |
| `fade_out` | Ticks after the note, 48 in a beat. Below 0 it fades in the last ticks of the note itself |

`chorus` is how loud its copies are, from 0 to 1.

### In Score's six-operator FM
Checked against `fm6` in Score Studio at `3984fee`. Strengths go over as they are, with `modIndex` 9.42. An
operator that is not needed gets level 0.

| Layout | `algorithm` | Operators 1, 2, 3, 4 become |
|---|---|---|
| `1←(2 3 4)` | 13 | 3, 6, 5, 4 |
| `1←(2 3←4)` | 16, or 17 for a loop on 2 | 1, 2, 3, 4, or 5 and 6 for `3←4` with a loop on 4 |
| `1←2←(3 4)` | 14 | 3, 4, 5, 6 |
| `1←(2 3)←4` | 16 | 1, 3, 5, and 4 twice: 4 and 6 |
| `1←2←3←4` | 1 | 3, 4, 5, 6 |
| `1←3 2←4` | 5 | 1, 3, 2, 4, or 5 and 6 for the pair with a loop |
| `1 2←(3 4)` | 26 | 1, 4, 5, 6 |
| `1 2←3←4` | 28 | 6, 3, 4, 5 |
| `(1 2)←3←4` | 3 | 1, 4, and both others twice: 2 and 5, 3 and 6 |
| `(1 2)←(3 4)` | None | It would take two that are heard, each bent by two |
| `1 2 3←4` | 31 | 1, 2, 5, 6 |
| `(1 2 3)←4` | 22 | 3, 4, 5, 6 |
| `1 2 3 4` | 32 | Any four, with 6 for the one with a loop |

| Envelope | As attack, decay, sustain, release |
|---|---|
| None | Sustain 1 |
| Decay | Close: it falls to 0, 60 dB in `10 / speed` seconds |
| Twang | Not the same: it falls fast and then ever slower, to a half after `1 / speed` seconds and a tenth after `9 / speed` |
| Swell | Attack, half way after `1 / speed` seconds. It never quite arrives |
| Flare | Attack of `0.25 / sqrt(speed)` seconds, then as twang |
| Punch | Level twice as high, decay 0.1 seconds, sustain 0.5 |
| Tremolo | Nothing: it needs a slow wave on the level of one operator, in time with the beat |
| Note size | `touch`, but that is one value for all that bend |

The loops: `feedback` in Score is in radians, so it is 0.126 × the number here. Score uses the mean of the last
two samples where BeepBox uses the last one, and the loop fades with the operator it comes from.

Six of the 91 need nothing that is missing there, apart from the slope of a twang: FM twang, FM bass, FM flute,
FM organ (its vibrato aside), contrabass and synth kick. The others need one or more of these:

| What Score's FM would need | Sounds that use it |
|---|---|
| An envelope of its own for the loop | 55 |
| A filter that follows an envelope, after the FM | 49 |
| An offset in Hz for an operator. Cents beat faster on higher notes, and this does not | 35 |
| More than one loop at a time | 33 |
| A loop on an operator that is heard, or on one in the middle of a stack | 24 |
| An envelope that starts at twice its level | 11 |
| A slow wave on the level of an operator | 9 |
| A layout where two that are heard are both bent by the same two | 7 |
| A loop from one operator to another, in a pair or a chain | 6 |

BeepBox FM has what is missing: free loops, where every operator can bend every other one sample later, and a list of
envelopes with a target.
