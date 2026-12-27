# Roadmap

The goal: make whole songs, with effects, on a handheld of your own. The app comes first, and then the same
thing in a case.

**Two rules for all of it:**
- Pads, keys, knobs and buttons stay where they are and keep their names. Everything new happens on the screen,
  because the real deck cannot change its buttons
- The screen is the same on the computer and the deck. Around it, the computer may say more: sliders instead of
  knobs, the name of the sound on each pad, a few words under a button

| Step | What you can do when it is done | Waits for |
|---|---|---|
| 1. Sounds | Pick from ready-made sounds in groups, search them and keep favourites | |
| 2. Shape a sound | Choose how any sound starts, fades and moves, and filter it | |
| 3. Effects | Echo, reverb, chorus and dirt, also held down while playing | Score's echo and reverb |
| 4. Whole songs | Make several parts and put them in order (done, on **Build**), and change every note in a list (**Notes** on **Build**). The list can write what the keys play, play from any step, copy and change many lines at once, and show finer steps and triplets. Two groups of sounds with a fade between them, and one volume for everything (done). Still to come in the list: a sound and effects for each step, swing, and all layers beside each other. Then other ways to make the same song: a grid, a timeline, and playing through all of it. Every layer of a part, and its beat, has its own volume and can be off (done, **Layers** on **Build**). Every layer can be saved as a sound file of its own (done, in **Songs**). A part can be different in one of its places (done, **Only here** on **Build**). A layer can be shorter than its part and go round under it (done, **Length** in **Layers**). A loop can be kept for other songs (done, **Kept loops**). Later: one long recording over the whole song, see below | |
| 5. Easier playing | Only notes that fit, chords from one button, strumming, arpeggios. A job for every knob, button and pedal of a MIDI keyboard, such as the volume or Play (done, in **Settings**). Next: knobs that turn without an end, and more jobs | |
| 6. Your own sounds | Record or open any sound, play it on the keys and cut it up on the pads. Real recorded instruments | |
| 7. More synths | Synths of our own: Big mono for basses and solos, Little mono for bouncy ones, Warm poly for soft chords, Royal poly for shining ones, Pocket chip for games (done, in **Sounds**). Then more that are built from the same parts. Bowed, blown and struck sounds, an FM synth you build yourself, singing through a synth | Score |
| 8. The real deck | The same app in a case, with a battery. Three designs are drawn, none is chosen | An audio board of our own, parts, and a test on a Pi 4 |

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

Steps 2, 5 and 6 wait for nobody, so they can go first when 3 or 4 has to wait. Every effect and synth is
measured on a Pi 4 before it goes in the real deck.
