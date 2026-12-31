# The sampler

A sample is a recording that plays like any other sound: over the keys, on the pads, in layers, in the beat, in
**Notes**, with Shape and Move. It can also be cut into pieces.

## What the player does

**A sample as a sound**
1. **Sounds**, the group **My samples**, **Open a sample**. It shows the folders of this computer or deck, the WAV,
   MP3, FLAC and AIFF files in them, and the recordings the app made itself
2. Touch a file to hear it. **Use it** puts it on the keys or the pad that is chosen, and in **My samples**
3. **Change this sample** shows its waveform. Drag **Start** and **End**, choose **Plays once**, **While held**,
   **Goes round** or **Round until hit again**, and say which key plays it as it was recorded

**Recording straight onto a pad**
1. Hit the pad, or a piano key. **Sounds**, **My samples**, **Record a sample**, **Start recording**
2. Make the sound. The page shows what the microphone hears. **End recording**, and the pad plays it at once
3. It begins where the sound begins. **Start** and **End** can be moved, and **Give it a name** renames it in **My samples**

**Samples on the pads**
1. Hit a pad and pick a sample for it, as for any other sound. Its volume is the last knob, its note is its pitch
2. **Pads it stops**, on the page of the sample and in **Settings**, **Pads**: which pads this one ends, such as the open hat when the closed one is hit
3. **Drum kits** keeps the 16 pads under a name, and brings them back. The kit you had is one **Undo** away

**Chopping**
1. **Cut it up** on the page of the sample: **At its hits**, **Equal parts**, or touch the waveform
2. Touch a piece to hear it. Drag a line to move it, and **Take line out** to remove it
3. **Put on the pads**. The pieces are places in the same recording, which never changes

## Where samples live

- A file that is used is **copied, byte for byte**, to `samples` in the folder of the songs. The file it came from can
  then be moved, renamed or on a stick that is pulled out
- An MP3 stays an MP3, and is as small as it was. It is read again whenever a song with it is opened
- The name is `Kick 0a1b2c3d4e5f67.wav`: what it is called, and a number that is worked out from everything in the file.
  The same file twice is one copy
- `samples/samples.json` has the names and settings of **My samples**. When it is gone or damaged, the list is made again
  from the files. The damaged one is kept beside it
- Trying a file copies nothing
- **Nothing is ever deleted.** **Take off the list** only hides a sample, and songs that use it go on. Its file stays

## Files that can be opened

| Kind | What | Read by |
|---|---|---|
| WAV | 8 to 32 bits, or numbers with a point | hound |
| MP3 | Every speed and quality. The silence that making an MP3 adds before and after a sound is taken off, when the file says how much there is | [Symphonia](https://github.com/pdeljanov/Symphonia) |
| FLAC | 16 or 24 bits | Symphonia |
| AIFF | 8 to 32 bits, or numbers with a point | Symphonia |

- What is in a file counts, not how its name ends
- One or two channels, from 4,000 to 384,000 Hz. At most 14.4 million moments, which is 5 minutes at 48 kHz, and 131 MB
- A file that was cut off plays as far as it goes. A hole in a FLAC is silent, and the rest stays in time. In an MP3 a
  hole can close up, so that what comes after it is a moment early
- OGG, M4A, WMA and OPUS are counted on the page, so that nobody looks for them in vain
- Symphonia has the Mozilla Public License 2.0. It is used unchanged, only for these three kinds, and only for files

## Recording from the microphone

- It is the microphone that is chosen in **Settings**, and it does one thing at a time: a layer, a sample, or being tried
- **All of it is kept**, as a WAV file like any other sample. Only where it begins and ends is worked out, and that is
  what the first two knobs say. So nothing is cut away for good
- The start is 10 ms before the first moment that is louder than the room. How loud the room is, is heard in the softest
  tenth of the recording. The end is 50 ms after the sound has faded. The last 80 ms are the finger on the button, and
  do not count
- A soft recording is made louder, up to 8 times. A room without a sound in it is not kept, and a message says so
- It ends by itself after 14.4 million moments, which is 5 minutes at 48 kHz, when the microphone is pulled out, and
  when somebody goes to another page or closes the app. What was heard until then is kept
- When it can't be written, such as on a full disk, it stays in memory, and **Try to keep it again** is there
- When the song has no room for it, it is in **My samples** all the same, and a message says so

## Drum kits

A kit is a small file in `kits`, with what each of the 16 pads plays: its sound or sample, note, volume, shape and
which pads it stops. **First kit** is that of a new song and is always there. A kit that is replaced or taken off the
list stays in the folder under another name.

## How a song finds them again

A part and every recorded note say which sample they play, from where to where, and how. The song has a list of its
samples with number and name. A saved song has the sounds themselves [in its file](../crates/deck-files/README.md#the-song-file)
too, byte for byte. That one is used first, then the copy in `samples`.

| What happened | What the player gets |
|---|---|
| The original moved or was renamed | Nothing changes, the copy is used |
| The copy was renamed by hand | It is found by its number, or by reading the sound files in `samples` |
| The song's file goes to another computer | It has all its sounds. They get a copy in `samples` there too, which is not in **My samples**. In a show that waits until the show is over |
| The copy is gone, and it is not in the song's file | The song opens. A message names the sample. Its notes stay, without sound. Open the same file again anywhere in the app, and every song that needs it has it back, because the number is the same |
| The copy was changed by another program | A saved song plays as it was. One that is not saved plays it as it is now, and a message says so |
| The song is opened, saved or played meanwhile | What is missing stays in the song, so nothing is lost by saving. **Save** says what its file still lacks |

## The format of a song

A song with a sample, or with a pad that stops another, gets format **5**. Any other song is written as before, to the
last letter, and keeps its number. An app from before the sampler refuses format 5 with "it was made with a newer version
of Synth Deck", and leaves the file as it was. Versions from before there were numbers find a sound they don't have and
say that the file is damaged. They leave it whole too.

A song with a slow move of a knob gets format **8**, and is refused in the same way. Without one, it is written as before.

A loop that is kept for other songs brings its samples along in the same way. If the song has no room for them, or a file
is gone, nothing is put in and the message says why.

## Memory

Sound is kept as 32-bit numbers for one channel, with softened copies at half, a quarter and so on of its rate for high
keys. That is 8 bytes for each moment.

| | At most | In memory |
|---|---|---|
| One sample | 14.4 million moments: 5 minutes at 48 kHz | 115 MB |
| All samples of a song | Twice that | 230 MB, on a Pi with 4 GB |

A file that is longer is refused, with its length and the most there is. Two channels become one for now, as every voice
of the deck has one. The copy keeps both, so later versions can use them.

With the two largest samples there can be, 5 minutes in stereo each, measured on a PC:

| | Seconds |
|---|---|
| Hear a file before it is used | 0.8 |
| Use it on a pad | 1.0 |
| Find its hits | 0.1 |
| Draw its waveform | less than 0.1 |
| Open a song with both | 1.8 |

The deck without its window then takes less than 600 MB, with the song open twice. A Pi is slower, so this has to be
measured again there. All of it happens beside the sound, which goes on. While a kept loop with a sample is heard before
it is used, the song and the loop are both in memory.

## How it sounds

- **Pitch**: a window of 32 samples around each moment, longer when it plays higher, so that what is too high to hear is
  taken out first and does not come back as a false tone. From one octave up, the softened copies are used
- **Goes round**: the last 10 ms before the end go over into what comes before the start, so there is no step
- **Start and end** fade in over 1 ms and out over 3 ms, so a cut in the middle of a tone is no click
- **One stops another**: gone within 5 ms
- The same song gives the same samples, always. There is no chance in it

Files are read and worked out on another thread. The song that goes to the sound thread has everything ready, and
whoever sent it keeps it until the sound thread has let go.

## The screen

Nothing beside the screen moves or changes. **My samples** is one more group in **Sounds**, and what it opens are inner
pages, as **Layers** is for **Build**. The knobs under the screen are Start, End, Comes back to and
Fades out while a sample plays, as they are for every other sound.

## What can go wrong, and its test

| Risk | Test |
|---|---|
| A song loses its samples, or saving it does | `samples.rs`: moved, renamed, gone, changed; saved and opened again |
| An old song sounds different or gets another file | `crates/deck-files/src/tests`: the text of old songs; the known sounds |
| A broken or strange file stops the app or eats its memory | `wav.rs` and `sound_file.rs`: every kind of file, cut off in many places, random rubbish |
| Silence without a word | `samples.rs`, `app-sampler.test.ts`: the message, and which pads |
| The sound thread waits or asks for memory | `sound_thread.rs`: samples played, changed, stopped and replaced |
| False tones, clicks, wrong pitch | `deck-core/tests/sampler.rs`, with a limit for each |
| A note that never ends | `deck-core/tests/sampler.rs`: every way to play, Stop, the end of the song |
| A cut in the wrong place | `deck-core/tests/chop.rs`: made-up beats, silence, noise, one long tone |
| Undo does not bring back what was there | `crates/deck-recorder`, `app-sampler.test.ts` |
| A full disk | `samples.rs` and `app/record.rs` with the pretend disk |
| A recording begins too early or too late, or loses its first hit | `trim.rs`: loud and soft sounds in a silent and a noisy room |
| A recording gets lost, or the microphone stays open | `app/record.rs`, `app-record.test.ts` |

## Left room for

- Loops that follow the tempo without changing pitch: a part says how a sample is played, so this is one more way
- SF2 and SFZ, and recorded instruments: a part names one sample now, and would name a list with keys for each
- Grains, scratching: other ways to read the same sound
- Recording the deck's own sound onto a pad: it ends in the same place as recording from the microphone
- Samples from a USB stick already work, as the page shows what is plugged in
