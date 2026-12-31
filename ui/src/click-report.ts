import { AROUND, CONTROLS, isSide, TABS } from './click-names';
import { PAGE_NAMES } from './sides';
import type { ClickNote } from './types/ClickNote';

/** Undo so soon after a press says that the press was a mistake. In milliseconds. */
const REGRET = 5_000;
/** A page that is left again so soon was the wrong one. */
const GLANCE = 15_000;

const PRESSES = ['touch', 'arrows', 'key', 'midi'];
const LOOKS = { at: 'number', page: 'string', name: 'string', did: 'boolean', times: 'number' };
/** A line that was cut off when the app closed is left out. */
const isNote = (value: unknown): value is ClickNote => {
  if (typeof value !== 'object' || value === null) return false;
  const all = new Map<string, unknown>(Object.entries(value));
  const isWhole = Object.entries(LOOKS).every(([name, kind]) => typeof all.get(name) === kind);
  return isWhole && PRESSES.some((by) => by === all.get('by'));
};
const readLine = (line: string): readonly ClickNote[] => {
  try {
    const note: unknown = JSON.parse(line);
    return isNote(note) ? [note] : [];
  } catch {
    return [];
  }
};
/** All notes of a file, the first press first. */
export const readNotes = (text: string): readonly ClickNote[] =>
  text
    .split('\n')
    .flatMap(readLine)
    .toSorted((one, other) => one.at - other.at);

const where = ({ page, name }: Pick<ClickNote, 'page' | 'name'>) => `${page}: ${name}`;
/** An arrow only goes somewhere. OK, a finger or a key presses. */
const isMove = ({ by, arrow }: ClickNote) => by === 'arrows' && arrow !== 'ok';

type Way = { readonly to: string; readonly presses: number };
/** How many arrows it took to come to each thing that OK pressed. The OK itself counts too. */
export const waysTo = (notes: readonly ClickNote[]): readonly Way[] =>
  notes.flatMap((note, at) => {
    if (note.by !== 'arrows' || isMove(note)) return [];
    const before = notes.slice(0, at);
    const moves = before.slice(before.findLastIndex((other) => !isMove(other)) + 1);
    return [{ to: where(note), presses: moves.length + 1 }];
  });

type Visit = { readonly page: string; readonly till: number };
const visitsOf = (notes: readonly ClickNote[]) =>
  notes.reduce<readonly Visit[]>((all, { page, at }) => {
    const others = all.at(-1)?.page === page ? all.slice(0, -1) : all;
    return [...others, { page, till: at }];
  }, []);
/** Pages that somebody went to and left again at once, back to where they were. */
export const backAndForth = (notes: readonly ClickNote[]) => {
  const visits = visitsOf(notes);
  return visits.flatMap(({ page, till }, at) => {
    const before = visits[at - 1];
    if (!before || before.page !== visits[at + 1]?.page) return [];
    return till - before.till < GLANCE ? [`${before.page} > ${page} > ${before.page}`] : [];
  });
};

export const nothingHappened = (notes: readonly ClickNote[]) =>
  notes.filter((note) => !note.did).map((note) => where(note) + (isMove(note) ? ' (arrow)' : ''));

/** What was pressed right before Undo. */
export const regretted = (notes: readonly ClickNote[]) =>
  notes.flatMap((note, at) => {
    const before = notes.slice(0, at).findLast((other) => !isMove(other));
    const isUndo = note.name === 'Undo' && !isMove(note);
    const isSoon = before && before.name !== 'Undo' && note.at - before.at < REGRET;
    return isUndo && isSoon ? [where(before)] : [];
  });

/** Controls that nobody pressed, by page. A page that nobody opened is only named. */
export const neverUsed = (notes: readonly ClickNote[]) => {
  const pressed = notes.filter((note) => !isMove(note));
  const names = new Set(pressed.map(({ name }) => name));
  const used = new Set(pressed.map(where));
  const pages = new Set(notes.map(({ page }) => page));
  const all = Object.keys(CONTROLS).filter(isSide);
  return {
    closed: all.map((side) => PAGE_NAMES[side]).filter((page) => !pages.has(page)),
    onPages: all
      .map((side) => ({
        page: PAGE_NAMES[side],
        names: CONTROLS[side].filter((name) => !used.has(where({ page: PAGE_NAMES[side], name }))),
      }))
      .filter((left) => pages.has(left.page) && left.names.length > 0),
    around: [...new Set([...TABS, ...AROUND])].filter((name) => !names.has(name)),
  };
};

const counted = (all: readonly string[], most = 15) => {
  const each = [...new Set(all)].map((name) => ({
    name,
    count: all.filter((other) => other === name).length,
  }));
  const lines = each.toSorted((one, other) => other.count - one.count).slice(0, most);
  return lines.length
    ? lines.map(({ name, count }) => `  ${String(count)} x  ${name}`)
    : ['  None'];
};

const waysText = (ways: readonly Way[]) => {
  const things = [...new Set(ways.map(({ to }) => to))].map((to) => {
    const presses = ways.filter((way) => way.to === to).map((way) => way.presses);
    const usual = presses.reduce((sum, count) => sum + count, 0) / presses.length;
    return { to, usual, most: Math.max(...presses), times: presses.length };
  });
  const lines = things
    .toSorted((one, other) => other.usual - one.usual)
    .map(
      ({ to, usual, most, times }) =>
        `  ${usual.toFixed(1)} on average, ${String(most)} at most, ${String(times)} x  ${to}`,
    );
  return lines.length ? lines : ['  Nobody used the arrows'];
};

const minutes = (notes: readonly ClickNote[]) =>
  Math.round(((notes.at(-1)?.at ?? 0) - (notes[0]?.at ?? 0)) / 60_000);

/** Everything about one session, short enough to read in a minute. */
export const reportOf = (notes: readonly ClickNote[]) => {
  if (notes.length === 0) return 'There is nothing in this file yet.';
  const { closed, onPages, around } = neverUsed(notes);
  const how = PRESSES.map((by) => {
    const times = notes.filter((note) => note.by === by).map((note) => note.times);
    return `${String(times.reduce((sum, count) => sum + count, 0))} by ${by}`;
  });
  return [
    `Click notes: ${how.join(', ')}, in ${String(minutes(notes))} minutes`,
    '',
    'Presses to reach a thing with the arrows',
    ...waysText(waysTo(notes)),
    '',
    'To a page and right back',
    ...counted(backAndForth(notes)),
    '',
    'Nothing happened',
    ...counted(nothingHappened(notes)),
    '',
    'Undo right after',
    ...counted(regretted(notes)),
    '',
    'Never used',
    `  Around the screen: ${around.join(', ') || 'all of it was used'}`,
    ...onPages.map(({ page, names }) => `  ${page}: ${names.join(', ')}`),
    `  Pages nobody opened: ${closed.join(', ') || 'none'}`,
  ].join('\n');
};
