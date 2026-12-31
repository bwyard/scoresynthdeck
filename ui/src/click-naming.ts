import { AROUND, CONTROLS, ELSEWHERE, LISTS, OUR_LISTS, PLAYED, TABS } from './click-names';
import type { Side } from './sides';

export type Shown = {
  readonly name: string;
  /** The closest one first. */
  readonly around: readonly string[];
  readonly isOnScreen: boolean;
  readonly isTurned: boolean;
};

const MORE = '…';
const isIn = (names: readonly string[], name: string) =>
  names.includes(name)
    ? name
    : names.find((it) => it.endsWith(MORE) && name.startsWith(it.slice(0, -MORE.length)));
const begins = (name: string) => [name, ...[', ', ': '].map((sign) => name.split(sign)[0] ?? '')];
const known = (names: readonly string[], name: string) =>
  begins(name)
    .map((begin) => isIn(names, begin))
    .find((found) => found !== undefined);

const onScreen = (side: Side, { name, around }: Shown) => {
  const ours = around.some((it) => OUR_LISTS.includes(it)) ? name : undefined;
  if (around.includes('Top bar')) return known(TABS, name);
  return known(CONTROLS[side], name) ?? ours;
};
const aroundScreen = ({ name, isTurned }: Shown) =>
  known([...AROUND, ...ELSEWHERE], name) ?? (isTurned ? 'Knobs' : undefined);
const played = ({ name, around, isOnScreen }: Shown) =>
  PLAYED[isOnScreen ? 'screen' : 'around'].find(
    ([list, looks]) => around.includes(list) || looks.test(name),
  )?.[0];

export const UNKNOWN = 'Something else';
export const nameFor = (side: Side, shown: Shown) => {
  const name = played(shown) ?? (shown.isOnScreen ? onScreen(side, shown) : aroundScreen(shown));
  if (name !== undefined) return name;
  const inside = shown.around.find((it) => LISTS.includes(it));
  if (inside) return `One of: ${inside}`;
  return shown.around.some((it) => it.startsWith('Files in')) ? 'One of: Files' : UNKNOWN;
};
