# Roadmap

The goal: make whole songs, with effects, on a handheld of your own. The app comes first, and then the same
thing in a case.

**Two rules for all of it:**
- Pads, keys, knobs and buttons stay where they are and keep their names. Everything new happens on the screen,
  because the real deck cannot change its buttons
- The screen is the same on the computer and the deck. Around it, the computer may say more: sliders instead of
  knobs, the name of the sound on each pad, a few words under a button

| Step | Done | Still to come | Waits for |
|---|---|---|---|
| 1. Sounds | Pick from ready-made sounds in groups: first a few that are far apart, then families with the rest. Search all of them, keep favorites, see the last ones, and go back to the sound you had. Choose which kinds of synths show (**Which sounds show** in **Settings**). Keep a sound you changed under a name, and use it in every song (**My sounds** in **Sounds**) | | |
| 2. Shape a sound | Choose how any sound starts, fades and moves, and filter it | | |
| 3. Effects | Delay and reverb, for the whole song and for each sound (**Mixer**), and a limiter, so that nothing gets too loud | Chorus, dirt and others for each sound, and effects that are held down while playing | |
| 4. Whole songs | Several parts in an order, and every note in a list (**Notes**, in **More** on **Beat grid**): play from any step, change many lines at once, finer steps and triplets. Every second step can come a little late (**Swing**, in **More** on **Beat grid**), and the steps of a beat can be triplets or 32nds too. A note can play only sometimes, and have another sound than its layer (**Extras** in **Notes**). A part can be different in one of its places, in songs that have that already. A layer can be shorter than its part and go round under it (**Length** in **Layers**), play only now and then, and a part can end with a fill. Loops can be kept, heard first and put in another song (**Kept loops**). The song can turn a knob slowly, such as a filter before a drop: turned by hand while recording | Back on the screen in clearer words: a part that is different in one place, writing with the keys, and hearing how one part goes into the next. Effects for each step, all layers beside each other. Other ways to make the same song: a grid and a timeline | |
| 5. The mixer | A volume for each layer and beat, two groups of sounds with a crossfader between them (the pads and the beat, and all the rest), one volume for everything, a layer of its own for every sound in one (**Split by sound** on **Layers**), and a sound file for each layer (**Songs**). One page with every sound beside the others: volume, place from left to right, delay and reverb, off and solo, and room for the kick (**Mixer** under **Song effects** on **Main**; [how it works](mixer.md)) | A page to choose the group of a sound. Bass, middle and treble, loud and soft moments that come closer together, and effects to choose for each sound. Headphones that hear something before the others do | |
| 6. One long recording | One round of the loop from the microphone, as a layer | Record over the whole song in one go, such as singing. See below | The mixer |
| 7. Easier playing | Only notes that fit, chords from one button, strumming, arpeggios. Hold a pad or a key and it plays again by itself, for rolls (**Hold to repeat**). What was played early or late goes to the nearest step, while it is recorded or afterwards (**Quantize** on **Layers**) | | |
| 8. Any button, any job | A job for every knob, button and pedal of a MIDI keyboard, such as the volume or Play, and for five buttons of the deck (**Settings**). Pitch and Mod of a keyboard change what is played on the keys | A song that remembers Pitch and Mod. Knobs that turn without an end, more jobs, and the same choice for everything else on the deck | |
| 9. Your own sounds | Record from the microphone straight onto a pad or the keys, open any WAV, MP3, FLAC or AIFF file or a recording of the app itself, play it on the keys, put another one on every pad, keep the pads as a drum kit, and cut a recording into pieces (**My samples** in **Sounds**; [how it works](sampler.md)) | Record what the deck itself plays onto a pad, loops that follow the tempo of the song, real recorded instruments, SF2 and SFZ files, grains and scratching | |
| 10. More synths | Synths of our own: Big mono for basses and solos, Little mono for bouncy ones, Warm poly for soft chords, Royal poly for shining ones, Pocket chip for games, BeepBox FM with 91 sounds from BeepBox. 47 more sounds for dance music and bands: stabs, wobbling and acid basses, old drum machines, guitars, electric pianos and brass. And models of a sitar, a mandolin, a saxophone, a bottle, a whistle and 13 shakers (**Sounds**) | More that are built from the same parts, an FM synth you build yourself, singing through a synth | Score, for some |
| 11. See the sound | The waveform while it plays, and of every sample | Which tones are in it, how loud each sound is, and what a knob does to it, drawn while it turns | |
| 12. Playing live | Changing sounds, layers and parts while the song goes on. **Playing live** in **Settings**: nothing you change is saved until you say so, a lock against New, Open and throwing away, the next part at the next bar, and Panic for silence at once. **Songs for a show**: a list of songs, each ready before the one before it ends. **Tempo by hand**: tapped with a record, or nudged a little while a button is held. Stop and Panic work when the screen hangs. When the speaker goes away and comes back, the sound does too. Other MIDI devices can share the beat: the deck leads them or follows one (**Shared beat** in **MIDI knobs and pedals**) | One large page for the stage, and starting any loop with one touch, exactly in time. Playing the notes of a song on other devices | |
| 13. Testing | Every change is tested by itself, in the real app too: broken files, a full disk, a speaker that goes away, and rubbish from outside ([what is covered](../TESTING.md)) | Long tests on the real deck: hours of playing, heat, an empty battery | A deck to test on |
| 14. The real deck | Three designs are drawn, none is chosen | The same app in a case, with a Raspberry Pi 5 and a battery | An audio board of our own, and parts |

## One long recording over the whole song

For singing or playing over all parts at once. It comes after your own sounds and the mixer. This is what we know
until now:

- **Parts come back.** What you record now belongs to a part, and a part can be played in many places. A verse that
  you sing would be heard again in every other verse. So this recording belongs to the song and not to a part. You
  hear it once, over the places you sang it over
- **Places move.** When a part goes to another place, gets longer or is taken out, the recording has to say what
  happens to it. The plan is that every piece stays with the place it was sung over
- **It needs memory.** A voice takes about 11.5 MB for every minute. A recording is at most 8 bars now. Our proposal
  is at most 10 minutes for a song, which is about 115 MB. It has to be measured on the real deck first
- **Where it goes on the screen.** The proposal is one row on **Build**, under the parts: the name, over which
  places, how loud it is, on or off, and a button to record. The row **A change is** has that place now and has to
  stay, so the list of parts gets one row less, or the row opens only when you ask for it
- **What else has to know about it:** Undo, the saved song, the sound file, a sound file for every layer, and
  playing from the middle of the song. An older app has to say that it can't open such a song

Rows that wait for nobody can go first when another one has to wait. Every effect and synth is measured on a
Pi 5 before it goes in the real deck.
