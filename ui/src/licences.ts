/** One licence text, and everybody's work that has it. */
type Licence = {
  readonly kind: string;
  readonly works: readonly string[];
  readonly text: string;
};
/** One line of the list, and what to read behind it. */
export type Entry = { readonly title: string; readonly group: string; readonly text: string };

/** Between two licences. Some have shorter lines of their own. */
const LINE = /^={64}\n/m;
/** Stands before every work, each on a line of its own. */
const USED_BY = 'Used by: ';

const readLicence = (piece: string): Licence => {
  const [kind = '', ...rest] = piece.split('\n');
  const end = rest.findIndex((line) => !line.startsWith(USED_BY));
  const works = rest.slice(0, end).map((line) => line.slice(USED_BY.length));
  return { kind, works, text: rest.slice(end).join('\n').trim() };
};

const { compare } = new Intl.Collator('en', { sensitivity: 'base', numeric: true });
/** The first letter, without what some names begin with, such as an @. */
const letterOf = (name: string) => /[a-z]/i.exec(name)?.[0].toUpperCase() ?? '';

const isSame = (one: Entry, other: Entry) => one.title === other.title && one.group === other.group;
/** The same work once, with every text it has. */
const joined = (entries: readonly Entry[]): readonly Entry[] =>
  entries
    .filter((entry, at) => entries.findIndex((other) => isSame(entry, other)) === at)
    .map((entry) => {
      const texts = entries.filter((other) => isSame(entry, other)).map(({ text }) => text);
      return { ...entry, text: [...new Set(texts)].join('\n\n\n') };
    });

const sorted = (entries: readonly Entry[]) =>
  joined(entries).toSorted((a, b) => compare(a.group, b.group) || compare(a.title, b.title));

/** Reads what `pnpm licences` writes. */
export const readLicences = (written: string) => {
  const [thanks = '', ...pieces] = written.split(LINE);
  const works = pieces
    .map(readLicence)
    .flatMap(({ kind, works: users, text }) =>
      users.map((title) => ({ kind, title, text: `${kind}\n${title}\n\n${text}` })),
    );
  const listed = (groupOf: (work: (typeof works)[number]) => string): readonly Entry[] => [
    { title: 'Thank you', group: '', text: thanks.trim() },
    ...sorted(works.map((work) => ({ title: work.title, text: work.text, group: groupOf(work) }))),
  ];
  return {
    byName: listed(({ title }) => letterOf(title)),
    byLicence: listed(({ kind }) => kind),
  };
};
