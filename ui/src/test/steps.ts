import { screen } from '@testing-library/svelte';
import type { UserEvent } from '@testing-library/user-event';
import type { Layer } from '../types/Layer';
import type { Note } from '../types/Note';
import { NEW_LAYER } from './fake-deck';

const NOTES: Note[] = [
  { at: 0, length: 240, note: 60, loudness: 0.8, sound: 'Organ', part: 0, chance: 100 },
  { at: 540, length: 400, note: 64, loudness: 0.5, sound: 'Organ', part: 0, chance: 100 },
];
export const TUNE: Layer = { ...NEW_LAYER, sounds: ['Organ'], notes: NOTES };
export const VOICE: Layer = { ...NEW_LAYER, sounds: ['Microphone'] };

export const line = (name: RegExp | string) => screen.getByRole('button', { name });
export const shownNow = () => screen.getByRole('button', { name: /^What to show/ });
export const pickShown = async (user: UserEvent, name: string) => {
  await user.click(shownNow());
  await user.click(line(name));
};
