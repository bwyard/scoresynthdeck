/** One thing somebody can learn. A name in square brackets is what a button says. */
export type Guide = {
  readonly title: string;
  /** Under which heading it is in the list. */
  readonly kind?: 'tip' | 'more';
  readonly steps: readonly string[];
  /** Set for something to read, which has nothing to press along with. */
  readonly isReading?: true;
};

/** Short things that are good to know. They are true on the computer and on the deck. */
const TIPS: readonly Guide[] = [
  {
    title: 'Tips for beats',
    kind: 'tip',
    isReading: true,
    steps: [
      'Start small: a kick on 1, 5, 9 and 13, and a snare on 5 and 13. That is already a beat.',
      'Press Play first, and then add steps. You hear every change in time with the beat.',
      'Leave steps empty. A beat often gets better when you take something out.',
      'One row can play a tune. Play a key, add it to a step, play another key, add it to the next.',
      'A step plays one note for each row. For more at the same time, pick a chord sound or use another row.',
      'Just try things. Undo takes the last change back.',
    ],
  },
  {
    title: 'Tips for the list of steps',
    kind: 'tip',
    isReading: true,
    steps: [
      'Press [Build], then Notes. There is a line for every step, from top to bottom. Touch a line to choose it, then change its note, add one or take it out. The arrows beside the name go to another layer, and a touch on the name shows all of them.',
      'Every line says how loud its note is and how many steps it lasts. More has everything else: the next line or bar, and Show everything. That gives you thin lines, with the sound of every note.',
      'New layer, in More, gives you empty lines for a tune, a bass or anything else. Nothing has to be recorded for it.',
      'Play a key or a pad first. Add then puts that note on the line, with the sound it has now. For a chord, play another key and press Add again.',
      'Earlier and Later, in More, move a note by one step. A bit late means that a note comes after its step, and very late that it is nearly at the next one. Put on step puts it right on the nearest.',
      'Extras, in More, says how often a note plays, and can give it another sound. Close brings the note back.',
      'Your voice and the theremin have no notes, so they are not changed here.',
    ],
  },
  {
    title: 'Tips for writing a song in steps',
    kind: 'tip',
    isReading: true,
    steps: [
      'Press [Build], then Notes, then More.',
      'Keys write: every key or pad you press is written on the line, and then it goes on to the next. Go on by says how many steps. With 0 it stays, so you can add keys one by one. Keys you press together are a chord. In a beat, the keys play the sound of that beat. Undo takes the last key back and goes to its line.',
      'Play from here begins at the line you are at. When a song has more parts, This part says whether only this part plays or the whole song from here on. Only this layer leaves everything else out until you press it again or go to another page.',
      'Pick lines begins at your line. Go to the last line you want. Then copy or cut them, make all of them higher, lower, louder or softer, or fill them with the last key you played, every so many steps.',
      'Lowest and Loudest say what the lowest and the loudest of these notes is. The others go along, so a chord stays the same chord.',
      'Paste puts the notes in from your line on, and then goes on behind them. That can be in another layer, another part or another song. What is there already stays. A beat only takes notes where a step can be and none is yet, and plays all of them equally loud.',
      'In More, A step is says how long a step is, from Quarter to 64th. Three Triplet steps take the time of two. It only changes what you see: every note stays where it is. New notes are as long as one step.',
    ],
  },
  {
    title: 'Tips for finding a sound',
    kind: 'tip',
    isReading: true,
    steps: [
      'You can stay in the beat. The arrows beside the name of a sound go to the sound before and after it, and you hear each one.',
      'Try a sound low and high on the keys. Many are quite different there.',
      'Find a sound, in Sounds, looks for a word, like soft or bell.',
      'Make a sound a favorite when you like it. Then it is easy to find again. Recent has the last twelve you chose.',
      'Look around as long as you want. Back to, at the top of Sounds, brings back the sound you came with, just as it was.',
      'Turn one knob all the way to both ends, to hear what it does.',
    ],
  },
  {
    title: 'Tips for playing and recording',
    kind: 'tip',
    isReading: true,
    steps: [
      'Easier playing, in Settings, leaves out the notes that do not fit. Then you can press any key.',
      'Record a little at a time. Every recording is a layer of its own, and can be turned off and on.',
      'A slower tempo makes recording easier. The notes follow when you make the song faster again.',
      'Try things. A song you saved keeps every change by itself, and beginning another one never throws it away.',
    ],
  },
];

const SETTINGS_GUIDES: readonly Guide[] = [
  {
    title: 'Choose a speaker or microphone',
    steps: [
      'Press [Settings], then Speaker and microphone.',
      'Pick a speaker, and press Play a note to hear where the sound comes from. Automatic follows the computer.',
      'Pick a microphone, press Try it and say something. When the bar moves, it hears you. Nothing is recorded.',
      'A MIDI keyboard works by itself when you plug it in. Its name is on the same page.',
    ],
  },
  {
    title: 'Change what a pad plays',
    steps: [
      'Press [Settings], then Pads, and pick a pad.',
      'Pick another sound opens the list of sounds for this pad. The buttons − and + give it another note. Steps that are already in the beat keep theirs.',
      'Pads it stops is for pads that end when this one is hit, such as an open hi-hat at the closed one.',
      'Every pad keeps its own sound, note and knobs, also when you go to another pad.',
    ],
  },
  {
    title: 'Give a MIDI knob or pedal a job',
    steps: [
      'Plug the device in. Then press [Settings], and MIDI knobs and pedals.',
      'Press Learn beside a job, such as Volume. Now move the knob or slider that should do it.',
      'For Play, Record and the others at the end of the list, press a button, a key or a pedal.',
      'Nothing gets loud at once. A knob starts to work when it passes the place where the slider on the screen is.',
      'A sustain pedal holds your notes without any learning. If it works the wrong way, learn Sustain and press Other way round.',
      'A key or pad with a job plays no sound any more. Remove gives it back.',
      'This computer or deck remembers it, also when you pull the device out. It is not in the song.',
    ],
  },
  {
    title: 'Bend notes on a keyboard',
    steps: [
      'Plug in a MIDI keyboard that has Pitch and Mod, as two buttons, wheels or a stick. They work at once, for all that you hold and play on the keys.',
      'Pitch bends the notes up or down, and they come back exactly when you let go. It goes two half steps far. To change that, press [Settings], then MIDI knobs and pedals, and Pitch bend.',
      'Mod makes a sound that moves move more. Another sound gets brighter, and one that is bright already begins to wobble.',
      'Noise, such as a hi-hat, has no pitch, so there you hear only little of it.',
      'When you pick another sound or pad, open or begin another song, or press Panic, both are set back. Let go of Pitch before you bend again, and move Mod a little.',
      'Both are only for playing. A song does not remember them yet, so what you record sounds without them.',
      'You can also give Mod a job, as a knob. Then it does that instead.',
    ],
  },
  {
    title: 'Play in time with other devices',
    steps: [
      'Connect a drum machine, a synth or another deck by MIDI. Then press [Settings], and MIDI knobs and pedals. Shared beat is at the top.',
      'This deck leads: pick the device that follows. It gets the tempo, also a tapped or nudged one, and it starts and stops with you. With each new song of a show it starts again. In that device, turn on that it follows a MIDI clock.',
      'This deck follows: the other device says how fast the song goes, and it can play and stop it. The screen says whom the deck follows, or that it waits for a clock.',
      'If you press Play yourself while the other device plays, the song begins at its next bar.',
      'When the clock is lost, the song goes on at the same tempo. After Stop it has its own tempo again. The tempo you saved never changes.',
      'Off, and everybody keeps their own time. This computer or deck remembers what you picked. It is not in the song.',
    ],
  },
  {
    title: 'Play for others',
    steps: [
      'Press [Settings], then Playing live.',
      'Press Play live before you begin. From then on you hear everything you change, and nothing of it is saved. If the power goes, the song is there as it was before.',
      'Press Stop playing live when it is over. Keep the changes saves them, and Back to the saved song leaves them out. When you close the app instead, the saved song stays, and what you changed is beside it in Songs.',
      'Press Lock, and nothing can be lost by accident: New song, opening a song, recording and throwing away do nothing, and the screen says why. Playing always works. Unlock asks once more, at another place.',
      'Next part goes on to the next part of the song at the next bar. The screen says what waits. Press it again and it does not come.',
      'Panic ends every note, delay and held key at once, and the beat goes on. On a computer that is also the key F2.',
      'Give both of them a button of the deck in Buttons, or a pedal in MIDI knobs and pedals. Stop and Panic from there work even when the screen hangs.',
      'The lock stays on when the deck is switched off and on again. Playing live does not. The first page says in small words whether they are on.',
    ],
  },
  {
    title: 'Play several songs, one after the other',
    steps: [
      'Press [Settings], then Songs for a show. Add songs, and touch them in the order you play them. Earlier, Later and Take out are for the song you touched last.',
      'A song with something wrong says so here, before the show. One that can not be opened is left out when its turn comes, and the screen says which.',
      'Press Start with this song, and then Play. From then on you play live: nothing you change is saved.',
      'While one song plays, the next one is made ready. With Go on by itself it begins exactly where the whole song ends. A single part goes round until you press Next song.',
      'Next song lets it begin at the next bar. Press it again and it does not come. Touch another song in the list, and that one is next.',
      'What rings of the old song rings out over the new one. Keys that were down are let go. Every song has its own tempo, swing and effects.',
      'Press End the show when it is over. All songs are as they were saved, and those that you changed can go beside them in Songs.',
      'A button of the deck or a pedal can do Next song too. You give it that in Buttons, or in MIDI knobs and pedals.',
    ],
  },
  {
    title: 'Play along with a record',
    steps: [
      'Press [Settings], then Tempo by hand. Press Tap tempo with the beat of the record, four times or more. More taps make it more exact.',
      'Nudge faster or Nudge slower, while you hold it, moves the song a little until its beat falls on that of the record. Let go and the tempo goes back.',
      'A nudge is never saved, and the tapped tempo not while you play live. While this deck follows another device, that device says the tempo and a nudge does nothing.',
      'A pedal or a pad of a MIDI device can do all three. You give it that in MIDI knobs and pedals.',
    ],
  },
  {
    title: 'Choose which sounds show',
    steps: [
      'Press [Settings], then Which sounds show. Every line is one kind of synth. Touch it to turn it on or off.',
      'Off only hides those sounds in Sounds, so that there is less to look through. Songs, pads and Favorites keep them and play them.',
      'Find a sound finds them too. There they say switched off, and you can use them.',
      'A group says how many of its sounds are switched off. The button beside it brings you here.',
      'While the deck is locked, in Playing live, this stays as it is.',
    ],
  },
  {
    title: 'Change the colours',
    steps: [
      'Press [Settings], then Screen and colours. Pick a colour for the lights and one for the background.',
      'On a computer, the page More controls can also be made larger or smaller.',
    ],
  },
  {
    title: 'Write down which buttons you use',
    steps: [
      'This is only for trying the deck out together, to find what is hard to use. It is off until you turn it on.',
      'Press [Settings], then Click notes, and turn it on. A dot at the top right of the screen says that it is on, and where there is room also words.',
      'The deck now writes down when you press which button, on which page, and whether anything happened. It never writes sounds, songs, names, files or what you type.',
      'It is all in one file on this computer or deck, and is never sent anywhere. Show where the file is says where. Throw the notes away asks first.',
      'It stops when you turn it off, when you close the app, or when the file is full.',
    ],
  },
];

/** Own samples. The same on the computer and on the deck. */
const SAMPLE_GUIDES: readonly Guide[] = [
  {
    title: 'Play a sound of your own',
    steps: [
      'Hit the pad that gets it, or a piano key. Then press [Sounds], the group My samples, and Open a sample.',
      'Pick a place on the left, and touch a WAV, MP3, FLAC or AIFF file to hear it. Your own recordings are there too. Use it keeps it.',
      'Drag Start and End to where it begins and ends. The sliders or knobs do the same.',
      'Plays once goes on to the end. While held ends when you let go. Goes round repeats while you hold it. Round until hit again does that without holding.',
      'Pitch makes a pad higher or lower, and Fine does it a little. For the piano, Its key says which key plays it as it was recorded.',
      'More has its name, and Always begin like this, for the next time you pick it.',
      'The deck keeps a copy, so the first file may move or go. A song says so when it misses a sample. Open the same file again, and it is back.',
    ],
  },
  {
    title: 'Record a sound onto a pad',
    steps: [
      'Hit the pad that gets it, or a piano key. Then press [Sounds], the group My samples, and Record a sample.',
      'Press Start recording, and clap, sing or knock on something. The page shows what the microphone hears.',
      'Press End recording. The pad plays it at once. The silence before it and after it is left out, and you can move Start and End with the first two sliders or knobs.',
      'Give it a name says what it is called in My samples. Record again keeps this one there, and gives the pad the new one.',
      'When you go to another page, the recording ends and is kept.',
      'It is the same microphone as in [Settings], Speaker and microphone.',
    ],
  },
  {
    title: 'Make a drum kit',
    steps: [
      'Give every pad you want a sound: press [Sounds], and hit the next pad each time.',
      'An open hi-hat ends when you hit the closed one: choose the closed one, press Change this sample, then Pads it stops, and touch the pad of the open one.',
      'Press Drum kits in the group My samples, and Keep these pads as a kit. All 16 pads are in it.',
      'Touch a kit to open it. [Undo] brings back the pads you had. What you recorded keeps its own sounds.',
    ],
  },
  {
    title: 'Cut up a sample',
    steps: [
      'Pick one in My samples, press Change this sample and then Cut it up.',
      'At its hits finds where something begins. With + it finds more of them, and with − fewer. Equal parts is good for a loop.',
      'By hand: touch the waveform where a piece begins. The + beside it shows it larger. You can always drag a line, or take it out.',
      'Touch a piece to hear it. Undo line takes back the last cut.',
      'Put on the pads gives every pad one piece, sixteen at a time. The recording itself never changes, and [Undo] brings the old pads back.',
    ],
  },
];

/** Sounds that somebody kept. The same on the computer and on the deck. */
const KEEP_A_SOUND: Guide = {
  title: 'Keep a sound you changed',
  steps: [
    'Hit the pad that has the sound, or a piano key. Then press [Sounds], the group My sounds, and Keep this sound.',
    'Give it a name. All four knobs, Shape, Move and how loud it is are kept. A pad keeps its note too.',
    'It is there in every song. Hit any pad or a piano key, open My sounds and touch the sound. [Undo] brings the old one back.',
    'Find a sound finds it too, and ☆ Favorite works as for every other sound.',
    'Each song has its own copy. When you change, rename or throw away a kept sound, your songs stay as they are.',
    'After you turned a knob, Keep this sound makes a new one. The old one stays, and the same name twice gets a number.',
    'Throw away asks first. A sound that can not be used says why.',
  ],
};

/** For the window on a PC. A test presses along, so a name that no button has is an error. */
export const GUIDES: readonly Guide[] = [
  {
    title: 'Make your first song',
    steps: [
      'Hit [Pad 1], [Pad 3] and [Pad 5]. They are drums. The number keys 1 to 8 hit the first eight pads.',
      'Press [Beat]. Every sound has a row of 16 steps. In the row of pad 1, click the steps under 1 and 9.',
      'Press [Play]. The kick goes round and round.',
      'In the row of pad 3, click the steps under 5 and 13. Now there is a beat.',
      'Press [Main], so that the keys play the piano. Press [Record] and play a few keys. What you play goes round too.',
      'The same button now says Finish. Press it to stop recording. The music keeps playing.',
      'Press [Save]. Your song is now a sound file in the folder Music, Synth Deck.',
    ],
  },
  {
    title: 'Play the piano and the pads',
    steps: [
      'Press a piano key with the mouse, or slide over the keys. The letters on the keys work on your keyboard.',
      '[Octave down] and [Octave up] move the piano lower and higher. So do Z and X.',
      'With a MIDI keyboard the piano on the screen goes along when you play a key that it does not show.',
      'Hit [Pad 9]. It lasts as long as you hold it. Drums end by themselves.',
      'The screen shows which notes you play, and the name of the chord if it knows it.',
    ],
  },
  {
    title: 'Change a sound',
    steps: [
      'First hit the pad you want to change, or a piano key. An orange line shows the chosen pad.',
      'Press [Sounds]. Pick a group on the left, such as Keys or Drums, and then a sound. You hear it at once.',
      'A group begins with a few sounds that are far apart. Under More are the others in families, such as Pianos. Press one to open it.',
      'Back to, at the top, brings back the sound you came with, with everything you had changed about it. It is there until you leave Sounds.',
      'Group and Sound, the first two sliders under the screen, do the same.',
      'Looking for one? Press Find a sound, above the groups. Tap a few letters, or type them.',
      'Press ☆ Favorite to keep the sound you hear. The group Favorites has all of them. Recent has the last ones you chose.',
      'Press [Sounds] again to close the list.',
      '[Previous sound] and [Next sound] go through the sounds one by one.',
      'With the list closed, the sliders under the screen change the sound. You can also type a number.',
      'Make your own, the last group, has the synths that all the sounds are made with.',
      'One of them is BeepBox FM. Its first slider picks one of 91 sounds. They are in the other groups too.',
      'This sound, the last slider, makes only this pad or the piano louder. For everything there is Volume, above the pads.',
    ],
  },
  KEEP_A_SOUND,
  {
    title: 'Make everything louder or softer',
    steps: [
      '[Volume] is above the pads. It is for all you hear: the beat, every layer, what you play, the delay and the click.',
      'All the way to the left you hear nothing. All the way to the right, everything is as loud as you made it.',
      'It belongs to this computer and not to the song. It stays where it is when you open another one.',
      'The sound file from [Save] never gets softer by it, and [Undo] does not move it.',
      'To change only one sound, hit its pad or a piano key. Then move This sound, the last slider under the screen.',
    ],
  },
  {
    title: 'Shape a sound',
    steps: [
      'Press [Shape] on the screen. The sliders under it now shape the sound of the chosen pad or the piano.',
      'Attack: all the way to Slow, the sound comes up in two seconds.',
      'Release: to Long, it goes on after you let go. To Short, it is cut off. In the middle it is as it was.',
      'Cutoff: to Dark takes the bright part away. Resonance makes what is left sing.',
      'Press [Shape] twice more to get the other sliders back. Picking a sound takes all shaping away.',
    ],
  },
  {
    title: 'Let a sound move by itself',
    steps: [
      'Press [Shape] on the screen twice, until it says Move. This is for the chosen pad or the piano.',
      'Moves: pick what goes up and down. Pitch wobbles, Filter goes wah, Loudness pulses. The rest are sliders of the sound itself.',
      'How much: a little is a gentle wobble. All the way, the pitch goes five notes up and down.',
      'How fast: the names from 2 bars to 16th keep time with the song. The others start with every note.',
      'How: Smooth and Zigzag go up and down, Jump switches, and Drift wanders, different for every note.',
      'All the way to Off takes it away. So does picking another sound.',
    ],
  },
  {
    title: 'See all settings of a sound',
    steps: [
      'Hit a pad or a piano key, press [Sounds], then All settings. Hit another pad, and the page is for that one.',
      'The first card has the knobs that only this sound has. Filter and Envelope have those of Shape, and Movement those of Move.',
      'Drag a knob up or down. Or touch a card, and the sliders under the screen turn its knobs.',
      '[Undo] puts back one knob after another, until you leave the page. While you record, it takes back what you recorded.',
      'Its effects and Keep this sound are at the top. The name beside them goes back to all sounds.',
    ],
  },
  {
    title: 'Add delay and reverb',
    steps: [
      'Press [Effects] on the screen. The sliders under it now change the whole song, and what you play along.',
      'Delay: the sound comes back a few times. Delay time says how soon, from 16th to Half, so it stays in time.',
      'Reverb: it sounds like playing in a room. Room size goes from a small room to a hall.',
      'All the way to Off takes them away. Press [Effects] again to get the other sliders back.',
      'They are saved with the song, and are in the sound file too. The click gets none.',
    ],
  },
  {
    title: 'Give a sound its own effects',
    steps: [
      'Hit a pad or a piano key, press [Sounds], then Its effects. The page is for that sound. Hit another pad, and it is for that one.',
      'Press + Add effect and pick one. The sound goes through all of them, from left to right.',
      'Or press Ready-made ▾ and pick one that is made already. It takes the place of what is there.',
      'Touch an effect to see its knobs. Drag a knob up or down, or use the sliders under the screen for the lighter ones.',
      'Earlier and Later change the order. Turn off lets you hear the sound without it. Take out takes it away.',
      'A layer and the whole song can have effects too: open the Mixer, choose a layer or Whole song, then press Its effects.',
      'What you recorded before keeps the effect it had. Change it for its layer.',
    ],
  },
  {
    title: 'Mix all the sounds',
    steps: [
      'Press [Effects] on the screen, then Mixer beside the message. It has the piano, all 16 pads and the layers of this part.',
      'The row on top says what the sliders are for: Volume, Place from left to right, Delay or Reverb.',
      'Touch the name of a sound, and the sliders under the screen turn it. They are its volume, place, delay and reverb.',
      'On and Off let you hear it or not. Solo lets you hear only this one, until you leave the page.',
      'Same in all parts makes the chosen layer in every other part the same: on or off, volume and all sliders.',
      'Whole song has Make room for the kick: everything else steps back when the kick is hit. Pick its pad with − and +, and Room says how far.',
    ],
  },
  {
    title: 'Make a beat',
    steps: [
      'Press [Beat]. The screen shows a row for every sound. A row has 16 steps, from left to right.',
      'Click a step to add the sound there. It gets the color of the sound. Click it again to take it out.',
      'The pads are still your sounds. Hit [Pad 3] to hear it and to go to its row.',
      'Want another sound? The arrows beside the name try one after another. The lists under the screen have all of them.',
      'Now play the piano keys. They play the sound of the row you are in. Found a note you like? Click a step to add it.',
      'Want triplets, or shorter steps? − and + above the rows change how long a step is. With Eighth Triplet, three steps take one beat. It only changes what you see. A small +1 on a step says that one more note comes before the next step.',
      'The piano has a row too, at the top. Show one sound makes one row large, and Show all sounds goes back.',
      'Press [Play]. The white line shows where the beat is. The name of a sound lights up when it plays.',
      'Two pads with the same sound have their note behind the name, like Cool chord C3 and Cool chord F3.',
      'Press [Main] when you are done. Then the keys play the piano again.',
    ],
  },
  {
    title: 'Play the theremin',
    steps: [
      'Press [Theremin] on the screen. Then press and slide in the green field.',
      'Right is higher, and up is louder. Let go to stop. The lines show every C.',
      'It plays along with the song. While [Record] is on, it is recorded too.',
      'Press [Main] to go back.',
    ],
  },
  {
    title: 'Draw for the theremin',
    steps: [
      'Press [Theremin] on the screen, then [Draw]. The field is now the whole loop, from left to right.',
      'Draw a line with a pen, a finger or the mouse. Up is higher. You hear it while you draw.',
      'Press [Play], and the line goes round with the song. A new line takes the place of what was there.',
      'Press harder with a drawing pen to make it louder.',
      '[To notes] pulls your line towards real notes. [Erase] rubs out, and so does the back of a pen.',
      '[Undo] takes the last line away. [Clear] takes all of them.',
    ],
  },
  {
    title: 'Make the keys easier to play',
    steps: [
      'Press [Settings], then Easier playing on the screen. All but Hold to repeat and Robot voice is only for the piano keys.',
      'Pick a Scale, such as Easy happy. Now every key plays a note that fits, so nothing sounds wrong.',
      'Home is the note where a tune feels finished.',
      'With a Chord, one key plays three or four notes. Strum plays them one after another, as on a guitar.',
      'With an Arpeggio, what you hold is played note by note, in time with the song. Strum does nothing then.',
      'The screen says what is on, after Keys. Record keeps what you hear. Turn all off ends it.',
      'In music books, Easy happy and Easy sad are the major and minor pentatonic, Happy and Sad are major and minor, Island is Ryukyu and Balinese, Blues is the major and minor blues scale, Folk is Dorian, Dreamy is Lydian, Desert is Phrygian dominant, and Spooky is harmonic minor.',
    ],
  },
  {
    title: 'Record what you play',
    steps: [
      'Press [Record]. You hear four clicks, and then it records.',
      'Play the piano or the pads. The first recording says how long the loop is: press [Record] again when you are done, and it goes round.',
      'After that, record again. When the loop is over it starts again, and you hear what you played.',
      'A wrong note? [Undo] takes away the last one. Press it again for the one before.',
      'Want another sound first? Press Pause on the screen. Try anything, nothing is recorded. Then press Go on.',
      'A knob you turn while the song plays is recorded too. See Turn a knob slowly before a drop.',
      'Keep playing to add more, or press the same button again to finish.',
      'All of it is now one layer on the screen. Record again to add another.',
      'If you do not like it, press [Undo].',
    ],
  },
  {
    title: 'Record your voice',
    steps: [
      'Put on headphones. Otherwise the microphone hears the music too.',
      'Press [Microphone]. You hear four clicks, and then it records.',
      'Sing, clap or hit something. It stops by itself after one round of the loop.',
      'It is now a layer on the screen. Press [Undo] if you want to try again.',
      'Your voice follows the tempo of the song. A faster song makes it higher.',
    ],
  },
  {
    title: 'Turn layers off and on',
    steps: [
      'A layer is one recording. All layers play together, such as a bass, a piano and a voice.',
      'Every layer is a button at the bottom of the screen, with a number and its sounds.',
      'Press one while the song plays. It goes silent, and its name is crossed out.',
      'Press it again to hear it.',
      'Want to make one softer or louder? Press Layers. There is the beat too, and each has its own volume. 100 is as loud as it was made.',
      'That is for the part that is open. As loud in all parts makes it the same everywhere, also when it is off.',
      'Notes keep the sound you played them with. Their keys only light up while that sound is chosen.',
    ],
  },
  {
    title: 'Change only one sound of a layer',
    steps: [
      'Did you play many sounds into one layer? Then each of them can get a layer of its own.',
      'Press Layers on [Main], or More and Layers on [Build], and pick the layer. Split by sound is there when it has more than one sound.',
      'Every sound is a layer now, with its own name. The song still sounds the same. [Undo] makes it one layer again.',
      'Now turn one off, make it softer or louder, give it another length, or take it out.',
      'The same sound on two pads makes two layers. A sound whose sliders you moved while you played stays one.',
      'What the microphone recorded and what the theremin plays can not be split.',
    ],
  },
  {
    title: 'Let a short layer go round under a long one',
    steps: [
      'One bar of bass can go round under four bars of piano. First give the part the bars of the longest layer, with [Loop].',
      'Press Layers on [Main] and pick the short layer. Loop says after how long it begins again. It is the same button as on [Beat].',
      'A layer always begins again together with its part. Three bars in a part of four bars play once, and then their first bar.',
      'What is after the end of its length is silent and not gone. Make it longer to hear it again. That is so for your voice too.',
      'The beat always goes round every bar.',
    ],
  },
  {
    title: 'Make a fill before the next part',
    steps: [
      'A fill is something else in the last bar, such as a run on the drums. It says that a new part comes.',
      'Record the fill as a layer in the last bar of the part. Then press More and Layers on [Build], pick it, and turn Heard to Last bar only.',
      'Turn Heard to Not last bar for what has to make room, such as the beat. It is silent in the last bar then.',
      'When a part plays more than once, its last bar is that of the last time. So the fill comes only before the next part.',
      'Is the fill one bar long? Press Loop on the page Layers and touch 1. Then you can play it in any bar.',
      'With This part, every round ends with the fill.',
    ],
  },
  {
    title: 'Turn a knob slowly before a drop',
    steps: [
      'A filter that opens slowly tells everybody that something big comes. The song can turn a knob like that by itself.',
      'Press [Build] and touch the part before the drop. Press More and Layers, pick a layer with the sound that should change, or the beat, and press Slow move. Every layer of this part with that sound changes too.',
      'What moves says which knob. Choose From, To, and Over how many bars. Then press Make it, and [Play].',
      'It gets there right at the end of the part, and Over counts back from there. For 16 bars in a part of 8, first press More on [Build], then More often, so that the part plays two times. With only one loop, press Copy before that.',
      'You can turn it by hand too. Press [Record], and turn a knob while the song plays. The knobs of the sound, Shape and Effects all work, also from a MIDI knob.',
      'Only a sound that plays in this part already can be turned that way. Nothing is recorded before the four clicks are over, on Pause, or without [Record]. So you can always try a knob.',
      'Every knob of a sound gets a layer of its own, such as Cutoff move. Turn it off or take it out under Layers. To change it, make it again with Slow move, or turn the same knob again while you record.',
      'Take hold of a knob while a move plays, and your hand wins. The move goes on when it begins again.',
      'A filter changes most on a bright sound. Delay time goes from one length to the next. A list to pick from under Sounds and the slider This sound can not be recorded.',
    ],
  },
  {
    title: 'Hear how one part goes into the next',
    steps: [
      'Press [Build] and touch the first of the two parts. Press More, pick The change and press [Play].',
      'You hear its last two bars and the first two of the next part, round and round. After the last part comes one empty bar.',
      'Go on working while it plays: change its ending, make a fill, or turn a layer off. You hear it the next time round.',
      'Touch another part to hear the change after that one.',
    ],
  },
  {
    title: 'Use a loop again in another song',
    steps: [
      'Press More on [Build], then Layers, and pick a layer or the beat. Then press Kept loops, and Keep. Your song stays as it is.',
      'Open another song or begin a new one. Go to Kept loops again, pick the loop and press Put. It is one more layer of the open part, with its own sounds.',
      'It follows the tempo of the song it is in. What you recorded with the microphone gets higher when that is faster, and lower when it is slower, as on a tape.',
      'A loop that is shorter than the part goes round under it. A longer one ends with the part. All of it is still there when you make the part longer.',
      'Delay and reverb belong to a song, so the loop gets those of the song it is in.',
      'You can change it there. The kept one and your other songs stay as they were.',
      'Press Hear it to listen to a loop first. It plays by itself, at the tempo of this song, until you press Hear it again.',
      'Throw away takes a loop out of the list, after a question. Songs that have it keep it. A loop that can not be used says why.',
    ],
  },
  {
    title: 'Fade between two groups',
    steps: [
      'Everything you hear is in Group 1 or Group 2. The pads and the beat begin in Group 1, all the rest in Group 2.',
      'Press [Groups] on the screen. Pick a group for the pads, the piano, the theremin and every layer. You can do that while it plays.',
      'The sliders under the screen are for whole groups now. Group 1 and Group 2 make everything in that group louder or softer.',
      'Crossfader goes from one group to the other. In the middle you hear both. All the way to one side, only that group is left.',
      'Press Speakers to let a sound come from the left or the right.',
      'A new layer gets the group of what you play it with. All of it is saved with the song.',
      'Press [Main] to go back.',
    ],
  },
  {
    title: 'Make a whole song',
    steps: [
      'First make one loop you like. Then press [Build].',
      'Press Copy. Now you work in the copy, and the first part stays as it was.',
      'Change the copy: press [Beat] for its drums, or [Record] to add to it. Everything you do is for the part that is open.',
      'Touch the name at the top to call the part Verse, Chorus or something else. More moves a part, or lets it play more often.',
      'Touch a part to open it. Earlier and Later move it. More often plays it more times before the next one begins.',
      'Play it again later puts the same part in once more. When you change it, it changes in every place.',
      'Take out is for one place. A part that is in no other place is gone then, and [Undo] brings it back.',
      'Pick Whole song and press [Play]. It plays everything once and stops. With This part, only the open part goes round.',
    ],
  },
  {
    title: 'End a part with a silence, a rise or a fade',
    steps: [
      'Press [Build] and touch the part. Then turn Ending. It is heard at the end of that place, just before the next part begins.',
      'Silence is a short stop, and then everything begins again at once. Rise is noise that gets higher and louder.',
      'Fade out makes everything softer until it is silent. Give it to the last part to end the whole song that way.',
      'A part that plays more than once ends that way the last time only. An ending is never longer than its part.',
      'Press More, pick The change and press [Play] to hear it. With This part, the part goes round without its ending.',
      'Delay and reverb die away by themselves, so they still sound in a silence.',
    ],
  },
  {
    title: 'Change a part in only one place',
    steps: [
      'A part that is played more than once is the same in every place. A layer can be silent the second time, or a note can be another one.',
      'Press [Build] and touch the place that has to be different. Then press More, and Only here.',
      'Now change it: turn a layer off under Layers, change its notes, or record something. All other places stay as they are. Every page says Only here while you do that.',
      'Press Everywhere to change the part in all its places again. What you did change only here stays as it is.',
      'As elsewhere again makes the place the same as the others. [Undo] brings the difference back.',
      'One place always stays the usual one, so Only here can not be pressed for the last of them.',
    ],
  },
  {
    title: 'Tempo, loop and click',
    steps: [
      'Move [Tempo] to make the song slower or faster. The number is how many beats fit in a minute.',
      '[Loop] is how long the open part is before it starts again, from 1 to 8 bars. A bar is 16 steps.',
      'You can change it while it plays. Notes after the end of a shorter loop are silent and not gone. [Undo] brings them back, and so does a longer loop.',
      '[Click] turns the ticking that keeps time on and off. It is never in the saved song.',
    ],
  },
  {
    title: 'Make a beat swing',
    steps: [
      'Press [Beat], then More, and move Swing. Every second step comes a little late. In the window, press Show one sound first.',
      'At 0 % the song is straight. At 100 % the first of two steps is twice as long as the second.',
      'It is for all notes in the whole song. They stay where they are in Notes and Beat, and only sound later. At 0 % it is the old song again.',
      'The click, what the microphone heard and what the theremin plays do not move.',
      'You can record while it swings. A note comes back when you played it.',
      '[Undo] takes it back. A new song begins without it.',
    ],
  },
  {
    title: 'Let a note play only sometimes',
    steps: [
      'Press [Build], then Notes, and go to a note. Then press More and Extras.',
      'Chance says how often the note plays. With 50% it plays in about half of the rounds, and with 100% always. The list says it behind the note, and in [Beat] the step has a dashed edge.',
      'It is not a different song each time. When the song begins again, the same rounds have the note, and its sound file has them too.',
      'Notes of one chord play together when they have the same chance and the same sound.',
      'In a beat, try it on a few soft extra hits. Leave the first step at 100%, so the beat keeps its hold.',
      'It works for a note of a layer and for a step of a beat. [Undo] takes it back.',
    ],
  },
  {
    title: 'Give one note another sound',
    steps: [
      'Press [Build], then Notes, and go to a note of a layer. Then press More and Extras.',
      'Pick a pad or the piano at Sound. This note now has the sound that it has, and the rest of the layer stays as it is.',
      'A note of the piano then plays the note of the pad, as when you hit it. You can still change it with Higher note and Lower note. Pick the piano again, and the old note is back. A tune that you played on a pad keeps its notes.',
      'Is the sound you want on no pad? Put it on one first, in [Sounds].',
      'When you change the pad later, the note keeps the sound it got. Then its name is first in the list.',
      'The steps of a beat have the sound of their pad. [Undo] takes it back.',
    ],
  },
  {
    title: 'Hold a pad for a roll',
    steps: [
      'Press [Settings], then Easier playing. Hold to repeat is above the last line. Pick Quarter, Eighth, 16th or 32nd. Triplet puts three where there were two.',
      'Now hold a pad or a key. It plays again and again until you let go, as hard as you hit it. A roll on a hi-hat is often 16th or 32nd.',
      'The first hit comes when you press, so it never feels late. While the song plays, all others are on its beat, and they swing with it.',
      'You can pick another length while you hold. The next hit has it. Several pads and keys can repeat at once.',
      '[Record] writes every hit as a note of its own. One [Undo] takes back all that came from one hold.',
      'With an Arpeggio, the piano keys go on with that, and only the pads repeat. The theremin and the microphone do not repeat.',
      'To turn it on and off with one button, give a button the job Hold to repeat, in [Settings], Buttons, or MIDI knobs and pedals.',
      'It is off when you start the app, and it is not in the song.',
    ],
  },
  {
    title: 'Let a robot count or spell',
    steps: [
      'Press [Sounds] and pick Robot voice, or Counting robot. On Main, Says picks a list, such as Numbers or Letters, and Word picks a word of it.',
      'Every key and pad says that one word, high or low, so you can play a tune with it.',
      'Press [Settings], then Easier playing. Robot voice is there when the keys or a pad have a robot. Pick The next word. Now every key and pad says the next word of the list, and after the last one it begins again. The list Vowels has no words, so it stays the same.',
      'It begins with the word that you picked. It goes back to that one when you press [Play] or [Record], or pick The chosen word.',
      'A chord says one word. An Arpeggio and Hold to repeat say a new word with every note.',
      '[Record] keeps the word of every note. The song says them again the same way, also when this is off.',
      'It is off when you start the app, and it is not in the song.',
    ],
  },
  {
    title: 'Pull what you played into time',
    steps: [
      'Press [Build], then More and Layers, then Pull into time. It is for notes that you played a little early or late.',
      'To the nearest says where the notes go: the nearest Quarter, Eighth, 16th or 32nd. Triplet is for three where there were two. Most songs need 16th.',
      'Choose a layer with − and +, and How far the notes go. 100% puts them right on the step. 50% goes half of the way, so it still sounds like you. Then press Pull this layer, and all of it moves at once. [Undo] brings it back.',
      'While you record does the same to every note as you play it. You hear your own hit, and the song has it in time from the next round on.',
      'Only the start of a note moves. It stays as long as you held it. A note just before the end of the loop goes to its beginning. Two equal notes on one step become one, as loud as the louder one.',
      'A beat that swings still swings. The notes go to the steps, and Swing plays every second one late.',
      'A roll from Hold to repeat is in time already, so only its first hit is pulled while you record.',
      'Your voice and the theremin are never pulled. It is off when you start the app.',
    ],
  },
  {
    title: 'Undo and start again',
    steps: [
      '[Undo] takes back the last change to the song. Press it more often to go back further.',
      '[New] begins another song. The old one stays in Songs.',
      'Undo does not change the tempo back.',
    ],
  },
  {
    title: 'Save and open songs',
    steps: [
      '[Save] makes a sound file you can send to anyone. One loop is in it four times. A song you made on Build is in it once, from beginning to end.',
      'You find it in the folder Music, Synth Deck.',
      'Press [Songs] to see your songs, with the newest first. Pick one to go on with it.',
      'A saved song keeps later changes by itself. The sound file does not, so press Save again for a new one.',
      'Open another song or begin a new one when you like. The one you were making stays in Songs.',
      'If you close the app without saving, the song is still there next time.',
    ],
  },
  {
    title: 'Save every layer apart',
    steps: [
      'This is for going on in another music program, or for sending somebody only your voice.',
      'Press [Songs], then Save its layers apart. You see which layers get a sound file. The beat gets one too.',
      'A layer that is off gets none. Turn it on first if you want it.',
      'Press Make. A long song can take some minutes, and you can go on playing. Stop keeps nothing.',
      'They are in a folder of their own in Music, Synth Deck. All of them begin together and are equally long.',
      'Pick the open part if you do not need the whole song. It is in its files four times, as with Save.',
      'Played together they sound almost like your song. Only very loud moments can be a little different.',
    ],
  },
  ...SAMPLE_GUIDES,
  ...SETTINGS_GUIDES,
  ...TIPS,
  {
    title: 'Use a MIDI keyboard',
    kind: 'more',
    isReading: true,
    steps: [
      'Plug it in. Its name appears at the bottom of the window within a few seconds.',
      'Its keys play the piano, or the row you are in while Beat is open. Pads that send on MIDI channel 10 play the pads.',
      'The harder you hit, the louder it sounds. A sustain pedal holds the notes.',
      'Its knobs, sliders and buttons can do things too. Look at Give a MIDI knob or pedal a job.',
    ],
  },
  {
    title: 'When something is wrong',
    kind: 'more',
    isReading: true,
    steps: [
      'No sound at all: look at Volume, above the pads. If that is up, press [Settings], then Speaker and microphone. Pick a speaker there and press Play a note.',
      'One sound is silent: choose it and turn up This sound, the last slider. Some sounds are also silent with a slider all the way down.',
      'The letters play nothing: click somewhere on the deck first, away from a number or a list.',
      'A pad changed instead of the piano: play the piano first. The top left of the screen says what is chosen.',
      'No microphone: pick one on the same page and press Try it. The computer also has to let apps use it.',
    ],
  },
];

/** For the screen of the deck itself. */
export const DECK_GUIDES: readonly Guide[] = [
  {
    title: 'Find your way',
    steps: [
      'The buttons beside the screen do what they say. The arrows move the white frame over the screen, and OK presses what is in it.',
      'Up and down go to the next row, left and right stay in it. On a slider or a choice, left and right change it, and up and down go on.',
      'Hold up or down to jump to the next group on the page, or out of a long list. Hold OK to go back to the bar at the top.',
      'The round knob beside the arrows does the same: turn it for up and down, press it for OK.',
      'On Main, the names beside ◀ and ▶ are the sounds before and after this one. Go to one and press OK, again and again.',
      'You can also touch the screen. A list that is cut off goes on: drag it, or go down with the arrows.',
      'In Help, ▶ moves on in a long text, and ◀ goes back.',
      'The words at the bottom of the screen say what the knobs do now.',
    ],
  },
  {
    title: 'Make a beat',
    steps: [
      'Press [Beat] and hit a pad. Its name is on the screen, with the 16 steps of its beat.',
      'Touch the steps where you want to hear it. Touch one again to take it out.',
      'The arrows beside the name try other sounds. Knobs 1 to 3 pick the row, the group and the sound.',
      'Play the piano keys: they play this sound now. Touch a step to add the last note you heard.',
      'Want triplets, or shorter steps? In More, − and + change how long a step is. With Eighth Triplet, three steps take one beat. When there are many, ▲ and ▼ go to the other beats.',
      'It only changes what you see. A small +1 on a step says that one more note comes before the next step, and the line above the steps says which steps show all notes.',
      'Hit another pad and give it steps too. More says which sounds play too, and can show them as dots on the steps.',
      'Press [Play]. The white line shows where the beat is, and the names of the sounds light up as they play.',
    ],
  },
  {
    title: 'Change a sound',
    steps: [
      'Hit a pad or a key, so that the deck knows what to change.',
      'Press [Sounds]. Knob 1 goes through the groups, and knob 2 through the sounds. You can also touch them.',
      'A group begins with a few sounds that are far apart. Under More are the others in families, such as Pianos. Touch one to open it. Knob 2 goes on into them by itself.',
      'Back to, at the top, brings back the sound you came with, with everything you had changed about it. It is there until you leave Sounds.',
      'Press [Sounds] again. Now the knobs change the sound.',
    ],
  },
  {
    title: 'Make it louder or softer',
    steps: [
      'The slider [Volume] is for all you hear: the beat, every layer, what you play, the delay and the click.',
      'It is not a part of the song, so it stays where it is when you open another one.',
      'This sound, at the bottom of the screen, is only for the pad or the piano you played last. The last knob turns it.',
      'Does the last knob do something else now? Press [Groups] on [Main] first.',
    ],
  },
  {
    title: 'Shape a sound',
    steps: [
      'Press [Main], then [Shape] on the screen. Now the first four knobs shape the sound.',
      'Attack and Release say how it comes and goes. Cutoff makes it darker, and Resonance sharper.',
      'Press [Shape] twice more to get the other knobs back. Picking a sound takes all shaping away.',
    ],
  },
  {
    title: 'Let a sound move by itself',
    steps: [
      'Press [Main], then [Shape] on the screen twice, until it says Move.',
      'The first knob picks what moves, such as the pitch or the loudness. The second says how much.',
      'The third says how fast. From 2 bars to 16th it keeps time with the song.',
      'The fourth picks how: smooth, zigzag, jump, or a drift that is different for every note.',
      'Turn How much down to stop it.',
    ],
  },
  {
    title: 'See all settings of a sound',
    steps: [
      'Hit a pad or a key, press [Sounds], then All settings. The first card has the knobs that only this sound has.',
      'Touch a card, and the first four knobs turn it. Or drag a knob on the screen up or down.',
      '[Undo] puts back one knob after another, until you leave the page.',
      'Its effects and Keep this sound are at the top. The name beside them goes back to all sounds.',
    ],
  },
  {
    title: 'Add delay and reverb',
    steps: [
      'Press [Main], then [Effects] on the screen. Now the first four knobs change the whole song.',
      'Delay time goes with the beat. Room size goes from a small room to a hall.',
      'Turn Delay and Reverb down to take them away. Press [Effects] again to get the other knobs back.',
    ],
  },
  {
    title: 'Give a sound its own effects',
    steps: [
      'Hit a pad or a key, press [Sounds], then Its effects. + Add effect puts one more at the end.',
      'The sound goes through them from left to right. Earlier and Later change the order.',
      'Touch an effect, and the first four knobs turn it. When it has more, Knobs 1 to 4 goes to the next ones.',
      'Ready-made ▾ has effects that are made already. For a layer or the whole song, press Its effects in the Mixer.',
    ],
  },
  {
    title: 'Mix all the sounds',
    steps: [
      'Press [Main], then [Effects], then Mixer. Every sound has a slider, and the row on top says what for.',
      'Touch a name, and the first four knobs turn that sound. On and Off let you hear it or not.',
      'Solo lets you hear only one, until you leave the page. It is never saved.',
      'Whole song has Make room for the kick: everything else steps back when the kick is hit.',
    ],
  },
  {
    title: 'Find it again',
    steps: [
      'Press [Sounds], then ☆ Favorite, to keep the sound you hear. The group Favorites has all of them. Recent has the last ones you chose.',
      'Looking for one? Press Find a sound, above the groups, and tap a few letters.',
    ],
  },
  KEEP_A_SOUND,
  {
    title: 'Play the theremin',
    steps: [
      'Press [Main], then [Theremin]. Slide a finger in the green field.',
      'Right is higher, and up is louder. [Record] keeps it.',
    ],
  },
  {
    title: 'Draw for the theremin',
    steps: [
      'Press [Theremin], then [Draw]. From left to right is the loop, and up is higher.',
      'Draw a line, and press [Play] to hear it go round.',
      '[Undo] takes the last line away. [Erase] rubs out a part.',
    ],
  },
  {
    title: 'Make the keys easier to play',
    steps: [
      'Press [Settings], then Easier playing. Knobs 1 to 4 pick a scale, its home note, a chord and an arpeggio.',
      'With a scale, every key plays a note that fits. With a chord, one key plays three or four.',
      'Strum plays a chord one note after another. An arpeggio does it again and again, in time with the song.',
      'Main says what is on, after Keys. Turn all off ends it.',
      'In music books, Easy happy and Easy sad are the major and minor pentatonic, Happy and Sad are major and minor, Island is Ryukyu and Balinese, Blues is the major and minor blues scale, Folk is Dorian, Dreamy is Lydian, Desert is Phrygian dominant, and Spooky is harmonic minor.',
    ],
  },
  {
    title: 'Record what you play',
    steps: [
      'Press [Record]. After four clicks it records what you play.',
      'The first recording says how long the loop is. Every box on the screen is one bar. Press [Record] again, and it goes round.',
      'Then − and + make the loop shorter or longer. They leave when you go on.',
      '[Undo] takes away the last note. Pause on [Main] lets you try things first, and Go on records again.',
      'Press [Record] again to finish. Then [Undo] takes all of it away.',
      'What you recorded is on [Main]. Touch it there to turn it off and on.',
    ],
  },
  {
    title: 'Make a loop longer or shorter',
    steps: [
      'Press [Beat] or [Build]. The button with the boxes says how long the loop is. Every box is one bar.',
      'Touch it, and pick from 1 to 8. You hear it at once, also while it plays.',
      'Notes after the end of a shorter loop are silent and not gone. [Undo] brings them back, and so does a longer loop.',
    ],
  },
  {
    title: 'Save every layer apart',
    steps: [
      'Press [Songs], then Save its layers apart. Every layer and the beat get a sound file. A layer that is off gets none.',
      'All of them begin together and are equally long, so another music program can go on with them.',
    ],
  },
  {
    title: 'Use a loop again in another song',
    steps: [
      'Press [Build], then More and Layers, and pick a layer or the beat. Press Kept loops, and then Keep.',
      'In another song, go to Kept loops, pick one with knob 1 and press Put. It is one more layer, with its own sounds. Hear it plays it first.',
      'It follows the tempo of that song. A recorded voice gets higher when that is faster, and lower when it is slower.',
    ],
  },
  {
    title: 'Make a layer softer or louder',
    steps: [
      'Press [Build], then More and Layers. The beat is the first one in the list.',
      'Knob 1 picks a layer, knob 2 says how loud it is, and knob 4 turns it off or on. 100 is as loud as it was made.',
      'It is for the part that is open. As loud in all parts makes it the same everywhere, also when it is off.',
      'Length, on knob 3, says after how many bars a layer begins again. So one bar of bass can go round under four bars of piano.',
      'For a fill, turn knob 4 to Last bar only. Not last bar makes room for it, also for the beat.',
    ],
  },
  {
    title: 'Fade between two groups',
    steps: [
      'The pads and the beat begin in Group 1, and all the rest in Group 2.',
      'Press [Main], then [Groups] on the screen. Touch the group you want for each sound.',
      'The sliders [Crossfader], [Group 1] and [Group 2] work on every page. In the middle of Crossfader you hear both groups.',
      'Speakers lets a sound come from the left or the right.',
    ],
  },
  {
    title: 'Make a whole song',
    steps: [
      'Make one loop. Then press [Build], and Copy. Change the copy as you like. Add gives you an empty part instead, right after the one that is open.',
      'Touch the name at the top to call it Verse or Chorus, or touch Own name and type one. Or turn knob 1 while the names are there.',
      '[Beat], [Main] and Notes are for the part that is open.',
      'Knob 1 picks a part, knob 2 moves it, and knob 3 says how often it plays. Or touch the buttons.',
      'Knob 4 is Ending: a short silence, noise that rises, or a fade out. It is heard before the next part begins.',
      'More, at the top right, has the rest. The change plays only the end of a part and the begin of the next one, round and round.',
      'Play it again later puts the same part in once more. A change is heard in every place.',
      'Pick Whole song and press [Play] to hear all of it once.',
    ],
  },
  {
    title: 'Turn a knob slowly before a drop',
    steps: [
      'Press [Build], then More and Layers. Pick a layer or the beat with knob 1, and press Slow move. Every layer of this part with the same sound changes too.',
      'Knob 1 says what moves, knobs 2 and 3 from where to where, and knob 4 over how many bars. Then press Make it.',
      'It gets there right at the end of the part, and knob 4 counts back from there. For 16 bars in a part of 8, first press More on [Build], then More often. With only one loop, press Copy before that.',
      'By hand: press [Record], and turn a knob of a sound that plays already, or one of Shape or Effects.',
      'It is a layer of its own. Turn it off or take it out under Layers. To change it, make it again, or turn the same knob again while you record.',
      'Take hold of a knob while a move plays, and your hand wins until the move begins again.',
    ],
  },
  {
    title: 'Change a part in only one place',
    steps: [
      'A part that is played more than once is the same in every place. Press [Build] and touch the place that has to be different.',
      'Press More, and then Only here. Now turn a layer off, or change its notes or its beat. The other places stay as they are.',
      'Press Everywhere to change all places again. As elsewhere again takes the difference away.',
    ],
  },
  {
    title: 'Record your voice',
    steps: [
      'Put on headphones. Otherwise the microphone hears the music too.',
      'Press [Main], then [Microphone] on the screen. After four clicks it records.',
      'It stops by itself after one round of the loop. [Undo] takes it away.',
    ],
  },
  {
    title: 'Save and open songs',
    steps: ['Press [Songs]. There you can save this song, open another or make a new one.'],
  },
  {
    title: 'Change the buttons',
    steps: [
      'Press [Settings], then Buttons. Pick a button, and then what it does.',
      'There are more jobs than buttons, so you can also give one to the microphone.',
    ],
  },
  ...SAMPLE_GUIDES,
  ...SETTINGS_GUIDES,
  ...TIPS,
];

export type Piece = { readonly text: string; readonly isButton: boolean };

/** A step in pieces, so that the names of buttons can look like buttons. */
export const piecesOf = (step: string): readonly Piece[] =>
  step
    .split(/[[\]]/)
    .map((text, at) => ({ text, isButton: at % 2 === 1 }))
    .filter(({ text }) => text !== '');

export const buttonsIn = (step: string): readonly string[] =>
  piecesOf(step)
    .filter(({ isButton }) => isButton)
    .map(({ text }) => text);

/** What is on a button beside its name: a computer key, and a few words about it. */
const EXTRA = ['KBD', 'SMALL'];
export const nameOf = (element: Element) => {
  const label = element.getAttribute('aria-label');
  if (label !== null) return label;
  const words = [...element.childNodes].filter((node) => !EXTRA.includes(node.nodeName));
  return words
    .map((node) => node.textContent ?? '')
    .join('')
    .trim();
};

/** Finds what a guide points at. `Pad 1` is also found as `Pad 1, Kick`. */
export const findButton = (page: ParentNode, name: string) => {
  const all = [...page.querySelectorAll<HTMLElement>('button, select, input')];
  const exact = all.filter((element) => nameOf(element) === name);
  const found = exact.length
    ? exact
    : all.filter((element) => nameOf(element).startsWith(`${name},`));
  // The screen has some of the same names. The button beside it is the one that is meant.
  return found.find((element) => !element.closest('.device')) ?? found[0];
};
