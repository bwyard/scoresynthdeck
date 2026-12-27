import { readFile, writeFile } from 'node:fs/promises';
import { benchTable, modelTable, wayTable } from './bench/tables';
import { cableTable } from './cable';
import { ITEMS } from './converter';
import { picture } from './picture';
import { BOARD, CURRENT_LIMIT, INSIDE, MARGINS, spareAmp, spareVolt, STARTS, USUAL } from './power';
import { pairTable, setTable } from './together';

/**
 * The parts of the documents that come from the code: tables between two marks, and the picture. `bun documents.ts` writes
 * them, and a test fails when they are old.
 */
const FOLDER = new URL('../docs/', import.meta.url);

const partTable = () => {
  const real = ITEMS.filter(({ name, isLeftOut }) => !name.startsWith('TP') && isLeftOut !== true);
  const numbers = [...new Set(real.map(({ part }) => part.number))];
  return [
    '| Part | How many | Where |',
    '|---|---|---|',
    ...numbers.map((number) => {
      const items = real.filter(({ part }) => part.number === number);
      const sheet = items[0]?.part.sheet ?? '';
      const names = items.map(({ name }) => name).toSorted((a, b) => a.localeCompare(b, 'en'));
      return `| [${number}](${sheet}) | ${String(items.length)} | ${names.join(', ')} |`;
    }),
  ];
};
/** Places that stay empty. They are not in the list of parts and not in its price. */
const emptyTable = () => [
  '| Place | Part, only if it is needed |',
  '|---|---|',
  ...ITEMS.filter(({ isLeftOut }) => isLeftOut === true).map(
    ({ name, value = '', part }) => `| ${name} | [${part.number}](${part.sheet}), ${value} |`,
  ),
];
const startTable = () => [
  '| | Usual, into the capacitors | At most, into the capacitors | At most, with 3.3 V already awake | Heat in U10 while it starts, at most |',
  '|---|---|---|---|---|',
  ...(
    [
      ['Without C1006, as built', STARTS.without],
      ['With C1006', STARTS.fitted],
    ] as const
  ).map(
    ([name, { usual, capacitors, all, watt }]) =>
      `| ${name} | ${usual.toFixed(2)} A | ${capacitors.toFixed(2)} A | ${all.toFixed(2)} A | ${watt.toFixed(1)} W |`,
  ),
];
const marginTable = () => [
  '| Supply | Most that is asked | What it can give | Spare | Volt that are there | Volt it needs | Spare |',
  '|---|---|---|---|---|---|---|',
  ...Object.entries(MARGINS).map(([name, margin]) => {
    const { asked, given, volt, needed } = margin;
    const isLimited = Number.isFinite(given);
    const amp = isLimited
      ? `${given.toFixed(2)} A | ${(spareAmp(margin) * 100).toFixed(0)} %`
      : 'a wire | |';
    return `| ${name} | ${asked.toFixed(3)} A | ${amp}${isLimited ? ' |' : ''} ${volt.toFixed(2)} | ${needed.toFixed(2)} | ${spareVolt(margin).toFixed(2)} V |`;
  }),
];
const deckTable = () => [
  '| | Watt | Ampere at 5 V |',
  '|---|---|---|',
  ...(
    [
      ['Usual, no module', USUAL.without, USUAL.without / 5],
      ['Usual, with a module', USUAL.withModules, USUAL.withModules / 5],
      ['Worst case, everything loud and shorted', BOARD.watt, BOARD.amp],
    ] as const
  ).map(([name, watt, amp]) => `| ${name} | ${watt.toFixed(1)} | ${amp.toFixed(2)} |`),
  `| The board cuts itself off | | ${CURRENT_LIMIT.map((amp) => amp.toFixed(2)).join(' to ')} |`,
];
const heatTable = () => [
  '| Chip | °C inside, with 60 °C around the board |',
  '|---|---|',
  ...Object.entries(INSIDE).map(([name, celsius]) => `| ${name} | ${celsius.toFixed(0)} |`),
];

const TABLES: Readonly<Record<string, () => readonly string[]>> = {
  ...{ parts: partTable, margins: marginTable, deck: deckTable, heat: heatTable },
  ...{ empty: emptyTable, start: startTable },
  ...{ pairs: pairTable, sets: setTable, cable: cableTable },
  ...{ bench: benchTable, models: modelTable, ways: wayTable },
};
const filled = (text: string) =>
  text.replaceAll(
    /<!-- (\w+), from the code -->\n[\s\S]*?<!-- end -->/g,
    (_, name: string) =>
      `<!-- ${name}, from the code -->\n${(TABLES[name]?.() ?? []).join('\n')}\n<!-- end -->`,
  );

/** Name, what is there, and what should be. */
export const documents = async () => {
  const pages = await Promise.all(
    ['audio-board.md', 'audio-board-why.md', 'audio-board-bench.md'].map(async (name) => {
      const is = await readFile(new URL(name, FOLDER), 'utf8');
      return { name, is, wanted: filled(is) };
    }),
  );
  const name = 'audio-board.svg';
  const is = await readFile(new URL(name, FOLDER), 'utf8').catch(() => '');
  return [...pages, { name, is, wanted: picture() }];
};
if (import.meta.main)
  await Promise.all(
    (await documents()).map(({ name, wanted }) => writeFile(new URL(name, FOLDER), wanted)),
  );
