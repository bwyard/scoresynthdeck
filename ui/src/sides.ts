/** Every page of the screen, and what it is called there. */
export const PAGE_NAMES = {
  pads: 'Main',
  beat: 'Steps of this sound',
  grid: 'Beat grid',
  steps: 'Notes',
  layers: 'Layers',
  sweep: 'Slow move',
  loops: 'Kept loops',
  pull: 'Quantize',
  sounds: 'Sounds',
  songs: 'Songs',
  apart: 'Layers apart',
  build: 'Build',
  settings: 'Settings',
  help: 'Help',
  theremin: 'Theremin',
  easy: 'Easier playing',
  groups: 'Groups',
  mixer: 'Mixer',
  gear: 'Speaker and microphone',
  looks: 'Screen and colours',
  pad: 'Pads',
  buttons: 'Buttons',
  news: "What's new",
  licences: 'Licences',
  midi: 'MIDI knobs and pedals',
  live: 'Playing live',
  show: 'Songs for a show',
  tapping: 'Tempo by hand',
  shows: 'Which sounds show',
  clicks: 'Click notes',
  files: 'Open a sample',
  record: 'Record a sample',
  sample: 'Change a sample',
  stops: 'Pads it stops',
  kits: 'Drum kits',
  chop: 'Cut up',
} as const;

export type Side = keyof typeof PAGE_NAMES;

const WITH_ROWS: readonly Side[] = ['beat', 'grid'];
export const hasRows = (side: Side) => WITH_ROWS.includes(side);
