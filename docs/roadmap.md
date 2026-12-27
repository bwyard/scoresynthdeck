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
| 4. Whole songs | Make several parts and put them in order (done, on **Build**), and change every note in a list (**Notes** on **Build**). The list can write what the keys play, play from any step, copy and change many lines at once, and show finer steps and triplets. Two groups of sounds with a fade between them, and one volume for everything (done). Still to come in the list: a sound and effects for each step, swing, and all layers beside each other. Then other ways to make the same song: a grid, a timeline, and playing through all of it. Every layer of a part, and its beat, has its own volume and can be off (done, **Layers** on **Build**). Every layer can be saved as a sound file of its own (done, in **Songs**). A part can be different in one of its places (done, **Only here** on **Build**). A layer can be shorter than its part and go round under it (done, **Length** in **Layers**) | |
| 5. Easier playing | Only notes that fit, chords from one button, strumming, arpeggios. A job for every knob, button and pedal of a MIDI keyboard, such as the volume or Play (done, in **Settings**). Next: knobs that turn without an end, and more jobs | |
| 6. Your own sounds | Open any WAV file or a recording of the app itself, play it on the keys, put another one on every pad, keep the pads as a drum kit, and cut a recording into pieces (done, **My samples** in **Sounds**; [how it works](sampler.md)). Next: record straight onto a pad, and loops that follow the speed of the song. Then real recorded instruments, SF2 and SFZ files, grains and scratching | MP3, FLAC and AIFF need another decoder first, so for now only WAV opens |
| 7. More synths | Bowed, blown and struck sounds, an FM synth you build yourself, singing through a synth | Score |
| 8. The real deck | The same app in a case, with a battery. Three designs are drawn, none is chosen | An audio board of our own, parts, and a test on a Pi 4 |

Steps 2, 5 and 6 wait for nobody, so they can go first when 3 or 4 has to wait. Every effect and synth is
measured on a Pi 4 before it goes in the real deck.
