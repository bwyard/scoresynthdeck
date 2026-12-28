# What this builds on

Synth Deck stands on the work of many others. This page says what came from where, and how it is connected.
The licences themselves are in the app, under **Licences**.

**How something was used**
- **Code**: their code runs here, or was rewritten in Rust after theirs
- **Settings**: numbers were worked out from theirs, no code
- **Idea**: only how it works for the player. No code was read or copied

## Sounds
| Here | Builds on | Used as | Which itself builds on |
|---|---|---|---|
| 24 synths in `crates/deck-core` | [mi-plaits-dsp-rs](https://github.com/sourcebox/mi-plaits-dsp-rs) (MIT), as a copy with [two changes](../vendor/README.md) | Code | [Plaits](https://github.com/pichenettes/eurorack) by Mutable Instruments (MIT) |
| Drums, bass, FM and more instruments | [Score](https://github.com/bwyard/score-engine) (Apache-2.0) | Code | Prime, for the maths |
| Waves and slow movement | Prime | Code | Not written down here yet |
| The filter of Big mono in `crates/deck-synths` | [Analyzing the Moog VCF with Considerations for Digital Implementation](https://ccrma.stanford.edu/~stilti/papers/moogvcf.pdf) by Tim Stilson and Julius Smith, and the tanh in [Analysis of the Moog Transistor Ladder and Derivative Filters](https://www.timstinchcombe.co.uk/synth/Moog_ladder_tf.pdf) by T. E. Stinchcombe | The formulas, no code | Not looked into |
| The filter of Warm poly | The same formula, which holds for any four equal steps in a loop, and [how a chip with four of them works](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/) by Tom Wiltshire | The formula and how it works, no code | Not looked into |
| The chorus of Warm poly | [Measured times and speeds of a chorus from 1982](https://github.com/pendragon-andyh/Juno60/blob/master/Chorus/README.md), collected by Andy Harman (MIT) | Numbers, no code | Forum posts and measurements named there |
| Little mono | [What an SH-101 is made of, against other small synths](https://www.soundonsound.com/techniques/roland-sh101-arp-axxe-brass-synthesis) by Sound on Sound, and [its waves below the note](https://en.wikipedia.org/wiki/Roland_SH-101). The filter is that of Big mono, where the real one has [a chip](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/) | How it works, no code | Not looked into |
| Royal poly | [What a Jupiter-8 is made of](https://en.wikipedia.org/wiki/Roland_Jupiter-8), and [its filter for what is low](https://electricdruid.net/highpass-filters-in-synths/) by Tom Wiltshire. The filter is that of Warm poly. [The real one](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/) can be heard after two of its four steps, and ours always is | How it works, no code | Not looked into |
| Pocket chip | [Pan Docs](https://gbdev.io/pandocs/Audio.html), about the sound of an old game console (CC0). Its waves are drawn by us | How it works, no code | Not looked into |
| How loud our own synths are to an ear, in their tests | ITU-R BS.1770, with the numbers from [loudness.py](https://github.com/BrechtDeMan/loudness.py) by Brecht De Man (MIT) | Numbers, only in tests | |
| BeepBox FM | [BeepBox](https://github.com/johnnesky/beepbox) by John Nesky and others (MIT), a program to make songs with in a browser. `synth/synth.ts`, `synth/filtering.ts` and `editor/EditorConfig.ts` at commit `355e510` | Code, adapted, and the settings of its 91 FM sounds. [What is different](beepbox.md#what-is-different-here) | Not looked into |
| Seven other ready-made sounds | BeepBox | Settings, see [what was taken](beepbox.md) | |
| `crates/deck-models`: sitar, mandolin, whistle, bottle, saxophone, shakers | [Synthesis ToolKit](https://github.com/thestk/stk) by Perry R. Cook and Gary P. Scavone | Code, rewritten. Each file says what is different | Not looked into |

**What makes them different from each other**
- **Little mono**: the real one has a single wave where Big mono has three, with a square one or two octaves below it. And
  it has only one envelope, so the filter opens and closes together with the loudness. Ours does the same: one wave, one
  below, one envelope, and **Squelch** brings the filter near to whistling while it moves. That makes it small, quick and
  bouncy. What is not the same: the real one has another kind of filter, a chip with four steps, and ours is the ladder of
  Big mono for now. It has no slow wobble of its own, because **Move** does that for every sound
- **Royal poly**: the real one has two waves for every note, where Warm poly has one and a chorus. They can be apart, or
  an octave from each other, or one of them starts again with the other, which tears it. Its filter can take away 12
  decibels an octave in place of 24, and another one takes away what is low. Ours has all of that: **Apart**, the waves
  **Octave**, **Fifth**, **Tearing** and **Thin**, and only the first two steps of the filter, so that more of the top is
  left. That makes it shine where Warm poly is soft. What is not the same: the 24 decibels cannot be chosen, and one wave
  cannot bend the other (cross modulation), because that makes false tones

- **BeepBox FM**: four sine waves that are heard or bend each other, in 13 ways. The other FM synths here have two waves
  or six. It is the only one with waves that bend themselves in loops that can go from one to another, an offset in Hz,
  and filters after the waves that follow the note. It is made for its 91 sounds, so a new sound cannot be built with it:
  its sliders change the one you picked

The filters of Big mono, Little mono, Warm poly and Royal poly follow their formula for quiet sounds within 0.5 dB up to 3 kHz. Above that
they differ more, because of how samples work, and mostly take away too much: up to 0.9 dB at 4 kHz, 1.9 dB at 6 kHz,
3.3 dB at 8 kHz and 5.4 dB at 10 kHz. It is most where the filter already takes away much, and less at its cutoff.
Above 10 kHz it was not measured. The tests in `ladder.rs` and `chip.rs` hold these numbers.
Running the filters at twice the samples would bring them closer, and would make them cost about twice as much.

## Making songs
| Here | Builds on | Used as |
|---|---|---|
| Copy a part and go on with the copy | [EP-133](https://teenage.engineering/guides/ep-133/workflow), where "commit" copies a scene | Idea |
| The order points at parts, so changing the chorus once changes it everywhere | [Polyend Tracker](https://cdn.shopify.com/s/files/1/0527/2557/9960/files/Polyend_Tracker_v.1.6-2.pdf), [Dirtywave M8](https://cdn.shopify.com/s/files/1/0455/0485/6229/files/m8_operation_manual_v20230630.pdf), [LSDj](https://www.littlesounddj.com/lsd/latest/documentation/LSDj_9_2_6.pdf) | Idea |
| A copy never changes the first one | "Deep clone" in LSDj and the M8 | Idea |
| A song keeps itself | Polyend Tracker | Idea |
| The list of steps: 16 lines, each with its note and how loud it is | [Dirtywave M8](https://cdn.shopify.com/s/files/1/0455/0485/6229/files/m8_operation_manual_v20230630.pdf), "Phrase View" (pages 14 and 15 of the manual of 30 June 2023) | Idea |
| Notes on lines, in the order they play, from top to bottom | [Pattern editor of Renoise](http://tutorials.renoise.com/pattern-editor/) | Idea |
| Going to a note lets it be heard, without playing the song | "Preview" in the [Polyend Tracker](https://cdn.shopify.com/s/files/1/0527/2557/9960/files/Polyend_Tracker_v.1.6-2.pdf) (manual 1.6, "Pattern Variation Tools") | Idea |
| Going on by a number of steps after every key | "Step Jump" in the [Polyend Tracker](https://cdn.shopify.com/s/files/1/0527/2557/9960/files/Polyend_Tracker_v.1.6-2.pdf) (manual 1.6), "Edit Step" in the [pattern editor of Renoise](http://tutorials.renoise.com/pattern-editor/) | Idea |
| Filling lines with a note, every so many steps | "Fill", with "Each 1-32", in the [Polyend Tracker](https://cdn.shopify.com/s/files/1/0527/2557/9960/files/Polyend_Tracker_v.1.6-2.pdf) (manual 1.6) | Idea |
| Picking lines to copy, cut and make higher, and closing that after a copy | "Selection mode" of the [Dirtywave M8](https://cdn.shopify.com/s/files/1/0455/0485/6229/files/m8_operation_manual_v20230630.pdf) (manual of 30 June 2023) | Idea |

Left out on purpose: numbers in the place of names, and screens inside screens, which trackers have.

## How they are connected
```
Mutable Instruments Plaits -> mi-plaits-dsp-rs --+
Synthesis ToolKit (Cook, Scavone) -> deck-models +--> the sounds of Synth Deck
BeepBox (91 FM sounds, settings of 7 others) ----+
Prime (maths) -> Score (instruments) ------------+

LSDj -> Dirtywave M8 -+
Polyend Tracker ------+--> parts and their order
EP-133 ---------------+

Dirtywave M8 ---------+
Renoise --------------+--> the list of steps
Polyend Tracker ------+
```
That the M8 follows LSDj is general knowledge, and was not looked up.

## Keeping this up to date
Whoever adds a sound, an effect or a way to make songs adds a line here. Say how it was used, link the source
that was really read, and write "not looked into" where that is true. Papers and books go here, not in the code.
Only the filters of our own synths were made from papers.
