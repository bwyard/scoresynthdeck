import { KICK, TO_NOTES, TO_STEPS } from './app';
import { waitFor } from '@testing-library/svelte';
import { savedAt } from '../song';
import { PIANO } from '../parts';
import type { Session } from '../session.svelte';
import { type FakeDeck, SAVED } from './fake-deck';

export const SCREEN_PAGES = [
  'Main',
  'Sounds',
  'Beat grid',
  'Build',
  'Sampler',
  'Mixer',
  'Menu',
] as const;
const SETTINGS = ['Menu', 'Settings'] as const;
const MINE = ['Sounds', 'My sounds'] as const;
const CHANGE = ['Sounds', 'My samples', 'Door', 'Sampler', 'Change this sample'] as const;
const SHOW = [...SETTINGS, 'Songs for a show'] as const;
const ADDING = [...SHOW, 'Add songs'] as const;
const PLAYING = [...ADDING, savedAt(SAVED), 'That is all', 'Start with this song'] as const;
/** The row for how long the loop is comes after the first recording, and goes with the next page. */
const AFTER_FIRST = 'Main right after the first recording';
/** What is one or more buttons further than Main, and the name of what is there then. */
export const FURTHER = [
  { page: AFTER_FIRST, way: [], label: /^Loop / },
  { page: 'Shape', way: ['Shape'], there: 'Attack' },
  { page: 'Move', way: ['Shape', 'Shape'], there: 'How much' },
  { page: 'Effects', way: ['Effects'], there: 'Reverb' },
  { page: 'Mixer', way: ['Mixer'], label: 'What the sliders show' },
  { page: 'Mixer of the whole song', way: ['Mixer', 'Whole song'], there: 'Room' },
  { page: 'Groups', way: ['Mixer', 'Groups'], label: 'What is in each group' },
  { page: 'Speakers of the groups', way: ['Mixer', 'Groups', 'Speakers'], there: 'Crossfader' },
  { page: 'Songs', way: ['Menu', 'Songs'], label: 'This song' },
  { page: 'Settings', way: SETTINGS, label: 'All settings' },
  { page: 'Help', way: ['Menu', 'Help'], label: 'Help' },
  { page: 'Find a sound', way: ['Sounds', 'Find a sound'], there: 'Group' },
  { page: 'My samples', way: ['Sounds', 'My samples'], label: 'Sounds' },
  { page: 'My sounds', way: MINE, label: 'My sounds' },
  { page: 'Name of a sound', way: [...MINE, 'Keep this sound'], label: 'Letters' },
  { page: 'Open a sample', way: ['Sampler', 'Open a sample'], label: 'Places' },
  {
    page: 'Record a sample',
    way: ['Sampler', 'Record a sample'],
    label: 'What the microphone hears',
  },
  { page: 'Drum kits', way: ['Sampler', 'Drum kits'], label: 'Kits' },
  { page: 'Change this sample', way: CHANGE, label: 'How it plays' },
  { page: 'Name of a sample', way: [...CHANGE, 'More', 'Give it a name'], label: 'Letters' },
  { page: 'Cut it up', way: [...CHANGE, 'Cut it up'], label: 'Piece' },
  { page: 'Pads it stops', way: [...SETTINGS, 'Pads', 'Pads it stops'], label: 'Pads it stops' },
  { page: 'Easier playing', way: [...SETTINGS, 'Easier playing'], there: 'Scale' },
  {
    page: 'Speaker and microphone',
    way: [...SETTINGS, 'Speaker and microphone'],
    label: 'Speaker to use',
  },
  { page: 'Screen and colours', way: [...SETTINGS, 'Screen and colours'], label: 'Background' },
  { page: 'Pads', way: [...SETTINGS, 'Pads'], label: 'Which pad' },
  {
    page: 'Which sounds show',
    way: [...SETTINGS, 'Which sounds show'],
    label: 'Which sounds show',
  },
  { page: 'Buttons', way: [...SETTINGS, 'Buttons'], label: 'What it does' },
  { page: "What's new", way: [...SETTINGS, "What's new"], label: 'Versions' },
  { page: 'Licences', way: [...SETTINGS, 'Licences'], label: 'All licences' },
  { page: 'Length of the loop', way: ['Build', /^Loop /], label: 'Loop' },
  { page: 'More of Beat grid', way: ['Beat grid', 'More'], label: 'Swing' },
  { page: 'Steps of one sound', way: TO_STEPS, there: 'Row' },
  { page: 'More of its steps', way: [...TO_STEPS, 'More'], label: 'A step is' },
  { page: 'More of Build', way: ['Build', 'Copy', 'More'], label: 'Place' },
  { page: 'Name of a part', way: ['Build', /^Name of this part/], label: 'Name of this part' },
  {
    page: 'Own name of a part',
    way: ['Build', /^Name of this part/, 'Own name'],
    label: 'Letters',
  },
  { page: 'Notes', way: ['Build', ...TO_NOTES], label: 'Steps' },
  { page: 'More of Notes', way: ['Build', ...TO_NOTES, 'More'], label: 'Lines' },
  { page: 'What to show', way: ['Build', ...TO_NOTES, /^What to show/], label: 'What to show' },
  { page: 'Extras', way: ['Build', ...TO_NOTES, 'Add C4', 'More', 'Extras'], label: 'Chance' },
  { page: 'Picked lines', way: ['Build', ...TO_NOTES, 'More', 'Pick lines'], label: 'Loudest' },
  {
    page: 'Every column of Notes',
    way: ['Build', ...TO_NOTES, 'More', 'Show everything', 'Close'],
    label: 'Go to another line',
  },
  {
    page: 'Layers apart',
    way: ['Menu', 'Songs', 'Save its layers apart'],
    label: 'Files of this song',
  },
  { page: 'Layers', way: ['Build', 'More', 'Layers'], label: 'Beat' },
  { page: 'Slow move', way: ['Build', 'More', 'Layers', 'Slow move'], there: 'What moves' },
  { page: 'Kept loops', way: ['Build', 'More', 'Layers', 'Kept loops'], there: 'Kept loop' },
  {
    page: 'Quantize',
    way: ['Build', 'More', 'Layers', 'Quantize', 'Next layer'],
    label: 'To the nearest',
  },
  { page: 'MIDI', way: [...SETTINGS, 'MIDI knobs and pedals'], label: 'Jobs' },
  {
    page: 'Shared beat',
    way: [...SETTINGS, 'MIDI knobs and pedals', 'This deck leads'],
    label: 'Device that follows',
  },
  { page: 'Click notes', way: [...SETTINGS, 'Click notes'], label: 'Click notes' },
  { page: 'Playing live', way: [...SETTINGS, 'Playing live'], label: 'Lock' },
  { page: 'Songs for a show', way: SHOW, label: 'Songs of the show' },
  { page: 'Songs to put in a show', way: ADDING, label: 'All songs' },
  { page: 'A show that goes on', way: PLAYING, label: 'The show' },
  { page: 'Tempo by hand', way: [...SETTINGS, 'Tempo by hand'], label: 'Nudge the tempo' },
  { page: 'Theremin', way: ['Theremin'], label: 'Play the theremin here' },
  { page: 'Draw', way: ['Theremin', 'Draw'], label: 'Draw for the theremin here' },
] as const;

const OFF: readonly string[] = ['Speakers of the groups', 'Slow move'];
export const NOW = FURTHER.filter(({ page }) => !OFF.includes(page));
const MORE = [
  AFTER_FIRST,
  'Mixer',
  'Mixer of the whole song',
  'More of its steps',
  'More of Build',
  'More of Notes',
  'Picked lines',
  'Layers',
];
export const WITH_MORE = FURTHER.filter(({ page }) => [...OFF, ...MORE].includes(page));

/** Something is recorded by now. For the page that needs it, that was the first recording, just now. */
export const recordFor = async (page: string, deck: FakeDeck, session: Session) => {
  const { tape, looping, commands } = session;
  if (page !== AFTER_FIRST) {
    deck.addLayer();
    deck.tell('song', await deck.edit(KICK));
    if (page === 'Quantize') {
      const how = { kind: 'add', layer: 0, at: 230, length: 100, part: PIANO, note: 60 } as const;
      deck.tell('song', await deck.edit({ kind: 'note', how }));
    }
    return;
  }
  commands.record();
  await waitFor(() => {
    if (!tape.recording || !tape.song.grows) throw new Error('it does not record');
  });
  deck.addLayer();
  commands.record();
  await waitFor(() => {
    if (!looping.isNew) throw new Error('the row does not come');
  });
};
