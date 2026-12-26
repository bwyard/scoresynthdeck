import changelog from '../../CHANGELOG.md?raw';

type Part = { readonly name: string; readonly items: readonly string[] };
export type Release = {
  readonly version: string;
  readonly date: string;
  readonly parts: readonly Part[];
};

/** The headings in the changelog, in the words of the app. */
const NAMES: Readonly<Record<string, string>> = {
  Features: 'New',
  'Performance Improvements': 'Faster',
  'Bug Fixes': 'Fixed',
};

const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** Without the links to the code, which say nothing to somebody who plays. */
const plain = (line: string) =>
  capital(
    line
      .replace(/^[*-] /, '')
      .replace(/,? *(closes )?\(?\[[^\]]*\]\(https?:[^)]*\)\)?/g, '')
      .replaceAll('**', '')
      .trim(),
  );

/** The text under every heading of this level, by heading. */
const under = (text: string, level: string) =>
  text
    .split(new RegExp(`^${level} `, 'm'))
    .slice(1)
    .map((block) => {
      const [heading = '', ...lines] = block.split('\n');
      return { heading: heading.trim(), lines };
    });

/** Reads the changelog, newest version first. */
export const readReleases = (changelog: string): readonly Release[] =>
  under(changelog.replaceAll('\r', ''), '##').map(({ heading, lines }) => ({
    version: /\d+\.\d+\.\d+/.exec(heading)?.[0] ?? '',
    date: /\d{4}-\d{2}-\d{2}/.exec(heading)?.[0] ?? '',
    parts: under(lines.join('\n'), '###').map((part) => ({
      name: NAMES[part.heading] ?? part.heading,
      // The same change can be in there twice, once for each commit.
      items: [...new Set(part.lines.filter((line) => /^[*-] /.test(line)).map(plain))],
    })),
  }));

export const RELEASES = readReleases(changelog);
