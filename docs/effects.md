# Effects that can be built

An effect is a **chain**: some boxes, and cables between them. The page shows it as a **row**: the sound goes through one
thing after another, from left to right. There is no page for the cables yet.

## The page

It is **Effects of this sound** on **Sounds**, for the chosen pad or the keys, and **Effects** in the **Mixer**, for the chosen layer or the
whole song.

- **Ready-made** puts one of the ready ones in the place of everything that is there. It is one thing in the row, with four
  sliders, however many boxes it has
- **+ Add effect** puts one more box at the end
- **Earlier** and **Later** move the chosen one. **Turn off** lets the sound go past it, and it keeps its settings. **Take out**
  takes it away
- The first four knobs turn the chosen one. A box with more settings goes on to the next four
- A new delay keeps time with the song: three quarters of a beat. Its time can be set in seconds too
- The page says how many of the 100 points all effects of the song use. What does not fit is not added, and it says so

A change on the page is for that one sound. If another sound, a recorded note or an effect uses the same chain, the sound gets
its own copy first. If there is no free place among the 8, nothing changes. A chain without anything in it is given back.

A recorded loop keeps the effect it was played with. When all notes of a layer have the same one, the page of that layer shows
it, and a change there is for the whole layer.

## The parts

```text
crates/score-cables   boxes, cables, loops, movers, limits. Only score-effects and Prime below it.
                     It knows no deck, no file and no names for the screen, so it can move to Score as it is
crates/deck-core     which sound goes to which chain, the ready ones, Hold, Undo
crates/deck-sim      saving
ui                   the page: `boxes.ts` (names, knobs), `chaining.svelte.ts` (what it does), `DeckEffects.svelte`
```

### Boxes

| Box | From | Its settings |
|---|---|---|
| Delay | `score-effects` | amount, time (free or in beats), repeats |
| Reverb | `score-effects` | amount, length, brightness, size, wait |
| Grains | `score-effects` | amount, time, size, density, pitch, chance, width, freeze |
| Resonator | `score-effects` | amount, pitch, structure, brightness, length, position, boost |
| Rotary | `score-effects` | amount, speed, depth |
| Chorus, flanger, phaser | `score-effects` | all of them |
| Distortion | `score-effects` | amount, drive, curve |
| Filter | Prime's `svf_step` | low, middle or high; pitch, ring |
| Volume and place | a multiplication | volume, place |

- Every box adds up all cables that come in, and any number of cables can go out. So mixing and splitting need no box of
  their own. Every cable has a volume
- The boxes come from the same version of Score as the sounds of the instrument
- Bass, middle and treble, compressor, gate, crusher, autopan and widener are not written here a second time. Each becomes
  a box when Score lets others use it

### Cables and loops

- A patch says in which order its boxes are worked out. A cable to a later box arrives in the same sample. A cable to an
  earlier box, or to the same one, closes a **loop** and arrives one sample later
- In a loop the echo has its own repeats at 0, and the cable back is the repeat. So a filter, a distortion or a change
  of pitch can be in it, and every repeat goes through them again
- Every cable that closes a loop has a guard: what is too low to be heard is taken out, then a limiter. It holds even
  if everything in the loop is at its loudest
- After 10 seconds without a new sound, the loops of a chain fade out in 5 seconds, and the own repeats of an echo with
  them. A loop that howls by itself ends too. A hall rings out by itself, which can take longer than a minute. While
  **Freeze** is held, that waits
- Every chain ends in a limiter of its own

### Movers

A mover moves one setting of one box, or how much goes through one cable, to another value and back. It is one of

- a slow wave: smooth, zigzag or jump, in beats or free
- chance: from one random place to the next, or in jumps, always the same for the same seed
- a hit: up, stay, down. The hit can come from whatever goes through this effect, from the kick, or from the keys or any
  pad, also if that sound does not go through the effect
- how loud the sound is that comes in

A layer can't be where a hit comes from yet. The notes in it count as hits of the keys or pad that they were played with.

A setting is turned whenever the time of the song, in samples, is a multiple of 16, and the effects glide in between. So it
does not matter how the sound was cut into blocks.

### Where a chain can be

```text
the keys, a pad, --- volume, place --+-- its share ----- one of the 8 effects --+
a layer, the hand                    |                                          |
                                     +-- the rest ------------------------------+-- echo and reverb of the song --+
                                                                                                                  |
                                          speakers -- the effect of the whole song, with its share ---------------+
```

- A song has up to 8 effects. The keys, a pad, a layer, a group and the whole song each say which one they go through, and
  how much of them. It is the same value, the same change and the same code for all of them
- Several sounds can go through one effect, each with a share of its own. They are added up first
- The effect of a layer goes before the ones its notes were recorded with. Without either, a sound goes through the one of its group. What
  is played by hand and a recording from the microphone go the same ways
- The effect comes after volume and place. So a softer sound is bent less, and everything in an effect that several sounds
  share stays where it was put
- What a sound sends to the echo and reverb of the mixer is taken before its effect
- The effect for the whole song is the last. A sound that asks for that same one is not sent through it twice

### Effects in a row

- Each effect can **go on into** another one, with an amount. That much of what comes out goes in there, and the rest is heard
  as it is. The next one can go on too, so all 8 can be in one row, and several can go on into the same one
- Their numbers don't matter. Each block, an effect is worked out before the one that it goes on into
- A row can't be a circle. A change that would make one is refused. In a broken file the way that would close it is left out
- The effect for the whole song goes on into none. What goes on into it is not sent through it twice
- A hit goes along the row, so what follows a note in the second effect hears the notes of the first
- When an effect is replaced by another ready one, the row stays. When it is taken away, what went on into it is heard as it is

### Hold

- **Throw**: while it is held, everything that comes in goes on at full level. For one note or one beat
- **Freeze**: while it is held, nothing new comes in, grains play on from what they heard, and echo loops go around without
  getting softer. Both are plain on and off, and only live for now: a song does not record them
- **Panic** empties all of them

### Ready ones

Each has four main sliders, and each slider turns one to four settings together.

| Name | How it is made |
|---|---|
| Dub echo | echo, filter and warm distortion in a loop |
| Clean echo | echo |
| Wide ping-pong | two echoes that feed each other, left and right |
| Dark tape | echo, chorus and filter in a loop |
| Tape wobble | chorus alone, moved by chance |
| Small room, Big hall | reverb |
| Short bright room | reverb, short and bright |
| Metal room | resonator and reverb |
| Shimmer hall | reverb and grains an octave up in a loop |
| Falling hall | the same, an octave down |
| Slow swell | reverb, and a volume that a hit starts from 0 |
| Gated snare room | reverb, and a volume that closes after a note |
| Frozen pad | grains with much chance, reverb |
| Cloud | grains, a fifth and an octave side by side |
| Bell body | resonator |
| Organ speaker | distortion, rotary |
| Slow swirl | phaser, moved in 8 beats |
| Jet | flanger, echo |
| Pumping room | reverb that steps back for the kick |
| Broken radio | filter, distortion, volume moved in jumps |

Plate, spring and reverse are names for the real thing. They come when Score has it.

## Limits

| What | At most |
|---|---|
| Boxes in a chain | 12 |
| Cables in a chain | 24, of which 4 close loops |
| Movers in a chain | 8 |
| Chains in a song | 8 |
| Echoes, reverbs and grains in a song | 12, 8 and 4, because they take memory: about 30 MB, taken at the start. The song before rings out with its own, so it is twice that |
| Resonators in a song | 4 |
| Echo time | 4 seconds |
| Work of all chains together | 100 points. A box takes as many as was measured for it. 100 points are no more than 10% of a PC core, measured on one PC |

- The page always shows how full it is, and says when a box doesn't fit
- A chain that hears nothing and gives nothing sleeps and takes no work. It still counts in the points, so a song that fits
  can always play
- What gives way first on a small computer: modes of the resonator, then grains at once, then the number of points. A song
  made on a PC keeps its boxes there, and the page says that it is too full. A Pi 5 is guessed to be four to six times
  slower than a PC core, so 100 points may be half a core of it. Nobody has measured that

## Changes while it plays

- A cable never appears at once: it fades in and out over 20 ms. A box that is taken out goes silent first
- If a change turns the order of two boxes around, the chain goes down for 10 ms and comes back
- Where an effect goes on changes in 20 ms: the old way goes silent first, then the new one comes
- All memory is taken at the start. A change is a small fixed value that is copied, so the sound thread never asks for any
- Movement goes by the time of the song. The same song gives the same bits, and so does every layer file

## Saving

- A song with chains has format 8, or 9 when a layer waits with a sound. With single boxes in a row, or with something that is off, it has format 10, because an older app would play that without sound. What nothing goes through is not written, and a song without chains opens and sounds as before, to the last bit
- The row is saved with the chain. A file without one has all its boxes as one thing in the row
- All boxes, cables and movers are saved, and not only the name of a ready one. So a ready one can get better later without
  changing old songs
- The effect of a sound goes along with kept sounds, kits and kept loops, with all that it goes on into, to free places in the
  other song. Effects that nothing goes through make room first, and if there is still too little, the sound comes without any
  of them. Kits and kept sounds with a chain have format 3, and with single boxes in a row format 4
- A layer file has the layer through its effect. An effect that bends or loops sounds different for the sum than for each alone,
  so then the files together are close to the song, but not the same. The page where they are made has to say so
- **Undo** takes back every change to an effect and to what goes through it. One turn of a slider is one step. The lock refuses to
  take out a box, a cable or a movement, and to put another ready effect in the place of one. While **Playing live** is on, chains can be turned but nothing is saved

## What could go wrong

| What | The test |
|---|---|
| A loop blows up or never ends | Every ready one and the worst loops at their loudest for 60 seconds: never above the limiter, silent afterward |
| A strange patch breaks it | 40 random patches that change while they play, with fixed seeds: only numbers, never above the limiter, silent afterward |
| It clicks | The steepest step while cables, boxes, sliders and holds change |
| Effects in a row go in a circle | Refused as a change. From a broken file it sounds, and never above the limiter |
| The sound thread takes memory | Counted, while everything changes at random |
| It jumps in loudness | Each ready one on a pad, drums and a lead: within 3 dB of the sound without it |
| Old songs change | Fingerprints of old songs before and after, to the last bit |
| The same song sounds different | Two renders to the last bit, and one that begins later |
| A file that is broken or too full | Rubbish and patches above every limit: refused or cut to what fits, never a crash |
| Undo, copies, kits, layer files or the lock forget it | One test for each |
| Too slow | The cost of each box, and of 16 pads, 4 keys and 8 layers with all 100 points |

Cables are hard to use with a finger and four arrows. That is why the page has a row.
