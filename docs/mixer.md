# The mixer

Every sound of a song beside the others: how loud it is, where it is from left to right, and how much of it goes to
the delay and to the reverb. It is the button **Mixer** in the top row.

## What the player does

**Every sound**
1. The list has the piano keys, the 16 pads and every layer of the part that is open. A layer from the microphone is one of them
2. The buttons above it say what all sliders show: **Volume**, **Place**, **Delay** or **Reverb**
3. Touch a name to choose it. The four knobs turn that sound: its volume, place, delay and reverb
4. **On** or **Off** beside it lets it be heard or not. **Solo** lets only this one be heard, beside what you play by
   hand. Solo is never saved and ends when you leave the page

**Groups**
- Every sound is in **Group 1** or **Group 2**. Touch the other one beside its name to put it there. All 16 pads and the
  beat are in one group together. The sliders Group 1 and Group 2 of the deck make a group louder or softer
- **Crossfader**, on a knob, fades from one group to the other. It has no slider. When it makes a group softer or silent,
  as in some older songs, the Mixer says so. Turned to **Both**, both groups are heard again

**Whole song**
- **Make room for the kick**: whenever the kick is hit, everything else steps back for a moment. The page says which pad
  it takes for the kick, and **−** and **+** choose another one. **Room** says how far the rest steps back

Volume, and Off of a layer, are the same ones as in **Layers**. A song can also have one side for all pads and one for
the keys, left or right. A pad or the keys are on that side until they get a Place of their own, and a layer keeps the
side it was recorded on. The slider of Place is always where the sound is heard. Put in the middle, it is in the middle.

Two things are off the screen for now, until they have better words. The deck can do both, and songs keep them: to give
all pads or the keys a side (**Speakers**, in **Groups**), and to make a layer the same in every other part: on or off, volume, place,
delay and reverb (**Same in all parts**).

A pad or the keys that are off are not recorded either.

A layer has one side for all of its notes: the one that the pads or the keys have in the song, whichever is the first
sound of the recording. Once a sound
with a Place of its own is in the layer, each of its notes says where it is, and the layer itself is in the middle. So a
sound with a Place is recorded where it was heard.

## The way of a sound

```text
a note, a pad or a layer
  its sound, its filter and movement
  volume, place, group and Crossfader
  |-- how much goes to its delay, and to its reverb
  |
all sounds together               the kick apart, while there is room made for it
  delay and reverb of the whole song, for all of it, and the kick too
  what the sounds sent to their own delay and reverb
  steps back when the kick is hit, all but the kick itself
  the click
  the volume of the deck
  the limiter
```

- A sound's own delay and reverb come after its volume. So a sound that is turned down or off sends nothing, and what
  already echoes rings out
- The delay of a sound has the **Delay time** of the whole song, and its reverb has the same **Room size**. Every repeat is
  half as loud as the one before
- What a pad has goes on top of what its layer has. For delay and reverb, both can only add up to the end of
  a slider
- With nothing turned, a song goes the way it always went, and is the same to the last bit
- **A second pair of outputs**, such as headphones to listen to something before the others do, does not exist yet. It
  has a place: all that sounds is brought together in `Lanes` in `table.rs`. Another pair would get lanes of its own there,
  which never come to the table, and so not to the speakers or a recording

## What does it

| What | From where |
|---|---|
| Delay, reverb | `score-effects`, the same ones as for the whole song, a second time |
| Limiter | Ours. It was there before, and uses `Past` of `score-effects` |
| Make room for the kick | Ours. 4 thousandths of a second to step back, 30 to wait, and about 90 to return |

Chorus, flanger, phaser and distortion are in `score-effects` too, for the effects that each sound can choose later.
Bass, middle and treble, a compressor, a moving filter, a crusher and a tremolo are not.

## What is in a layer file

**Songs** can make a sound file for each layer. In it are its volume, place, and its own delay and reverb.
**Make room for the kick** is left out, because it listens to everything at once and can not be taken apart. Without it and with nothing so loud that the limiter works, all files
together are the song.

## What is saved

- A song remembers the mixer only when something in it was turned. Older songs open as before. An older app says that it can
  not open a song that uses the mixer
- A sound that is kept, a kept loop and a drum kit take what each sound has along. What is done to the whole song stays
  with the song
- **Undo** takes back what was done to a layer, and **Off**. Like the knobs, what a pad or the keys have and what is done to the
  whole song is not in **Undo**
- Nothing is saved while **Playing live** is on, as with everything else
- What a song does not say of the mixer changes nothing. So more can be done to each sound later, and the songs of now
  stay as they are

## What it can't do

- The theremin has no line while it is played by hand. Once it is recorded, its layer has one
- After the 32nd recording in the layers of one part, more of them get volume and place, and no delay or reverb of their own
- In a song with all pads on the left and the keys on the right, and no Place turned, one recording has one side for both.
  Give one of them a Place, or record them one after the other
- Place of a layer moves its notes from where they are. When they say it themselves, a note on the left is in the middle
  once the layer is all the way to the right, and not on the right
- The kick is one pad. A layer that was recorded from that pad counts too. A kick in a recording from the microphone does not

## How much it takes

As a share of one core, with 16 pads, four held keys and 8 layers at once (`cargo run --release -p deck-core --example mixer`):

| | On a PC | On a Pi 5, only a guess |
|---|---|---|
| All of it playing, with nothing in the mixer | 7.1% | 30 to 45% |
| With place, delay and reverb for every sound | 7.8% | 32 to 48% |
| With room for the kick too | 7.9% | 32 to 48% |

So the mixer itself takes less than one hundredth of a core on a PC. The guess for the Pi only says that one of its cores
is four to six times slower. Nobody has measured it.

## What could go wrong

| What | The test |
|---|---|
| An old song sounds different | Turned and turned back is the same to the last bit, and `known.rs` |
| It clicks when a slider moves, when something begins or when a pad goes off | The steepest step of the sound, for each slider and switch: `mixer.rs` |
| The sound thread asks for memory | `sound_thread.rs`, while everything is turned at random |
| A delay is cut off with its note, or never ends | Tails, and silence after them |
| Too loud | Every slider at its end, any song: never above full |
| Room for a kick that nobody hears | A kick that is off, at 0 or in a silent group moves nothing |
| Layer files are not the song | The sum of all files next to the song |
| **Off** or **Solo** forgets something, or Solo is saved | Hands, beat, layers and other parts; the song stays the same |
| Undo, kept loops, kits or a copy forget the mixer | One test for each |
| An older song or a broken file | Formats and rubbish: `crates/deck-files/src/tests`, `rubbish.rs` |
| It takes too long | `speed.rs`, and the table above |
