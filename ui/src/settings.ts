/** The pages of Settings, in the order of the list and of the button Next. */
export const PAGES = [
  { side: 'gear', name: 'Speaker and microphone' },
  { side: 'looks', name: 'Screen and colours' },
  { side: 'pad', name: 'Pads' },
  { side: 'buttons', name: 'Buttons' },
  { side: 'easy', name: 'Easier playing' },
  { side: 'news', name: "What's new" },
  { side: 'licences', name: 'Licences' },
  { side: 'midi', name: 'MIDI knobs and pedals' },
  { side: 'live', name: 'Playing live' },
  { side: 'show', name: 'Songs for a show' },
  { side: 'tapping', name: 'Tempo by hand' },
  { side: 'shows', name: 'Which sounds show' },
  { side: 'clicks', name: 'Click notes' },
] as const;

export type SettingsPage = (typeof PAGES)[number]['side'];

const placeOf = (page: SettingsPage) => PAGES.findIndex(({ side }) => side === page);
export const nameOf = (page: SettingsPage) => PAGES[placeOf(page)]?.name;
/** After the last one comes the first. */
export const after = (page: SettingsPage): SettingsPage =>
  (PAGES[placeOf(page) + 1] ?? PAGES[0]).side;
