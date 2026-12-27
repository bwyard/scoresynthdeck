import { setTimeout as pause } from 'node:timers/promises';
import type { readNews } from './inside';

const LOOKS = 1_000;
/** The window normally answers in a few milliseconds. */
const PATIENCE = 3_000;

type Ways = Readonly<{
  keepNews: () => Promise<unknown>;
  readNews: () => Promise<ReturnType<typeof readNews>>;
  complaints: () => string;
  taken: () => number;
  players: () => string;
}>;

const inTime = <Value>(answer: Promise<Value>) =>
  Promise.race([answer.catch(() => undefined), pause(PATIENCE, undefined)]);

/**
 * Looks for a second at every part of the way: the sound card, the thread that makes the sound, the one that
 * tells the window, and the window.
 */
export const whatStillWorks = async (ways: Ways) => {
  const asked = performance.now();
  await inTime(ways.keepNews());
  const answered = performance.now() - asked;
  const before = ways.taken();
  await pause(LOOKS);
  const taken = ways.taken() - before;
  const news = await inTime(ways.readNews());
  return [
    news ? `the window answers in ${answered.toFixed()} ms` : 'the window does not answer',
    news && `in a second the deck told ${String(news.steps.length)} steps (${news.steps.join()})`,
    news &&
      `and ${String(news.drawings)} pictures, ${String(news.withSound)} of them with new sound`,
    news?.lost.length && `it said that the sound was lost: ${JSON.stringify(news.lost)}`,
    `the sound card took ${taken.toFixed(2)} s of sound`,
    ways.players(),
    `complaints: ${ways.complaints() || 'none'}`,
  ]
    .filter(Boolean)
    .join('; ');
};
