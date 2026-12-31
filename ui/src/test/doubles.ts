/** A file of Rust code. The path begins at the top of the project. */
type Source = { readonly path: string; readonly text: string };
type Written = {
  readonly where: string;
  readonly threes: ReadonlySet<string>;
};
/** Two functions that do the same, and how much of them is the same, up to 1. */
export type Double = { readonly one: string; readonly other: string; readonly same: number };
/** Two that may be the same, and why. */
export type Allowed = { readonly one: string; readonly other: string; readonly why: string };

/** Shorter ones are alike by chance. In words and signs. */
const SHORTEST = 22;
/** Above this somebody would write one of them only. */
const SAME = 0.9;

/** Tests may say the same again. Here are the ones in the file of what they test. */
const withoutTests = (text: string) =>
  text.split(/^#\[cfg\(test\)\]\r?\n(?:pub(?:\(\w+\))? )?mod \w+ \{/m)[0] ?? '';
/** The files that are only there for tests. Another file says so. */
const testFiles = (sources: readonly Source[]): ReadonlySet<string> =>
  new Set(
    sources.flatMap(({ text }) =>
      [...text.matchAll(/^#\[cfg\(test\)\]\r?\n(?:pub(?:\(\w+\))? )?mod (\w+);/gm)].map(
        ([, name]) => name ?? '',
      ),
    ),
  );
const isTestFile = (files: ReadonlySet<string>, path: string) =>
  path.split('/').some((part) => files.has(part.replace(/\.rs$/, '')));

/** Every three words in a row. Two texts with the same ones say the same, whatever the function is called. */
const threesOf = (words: readonly string[]): ReadonlySet<string> =>
  new Set(words.slice(0, -2).map((_, at) => words.slice(at, at + 3).join(' ')));
const FUNCTION = /^( *)(?:pub(?:\([a-z]+\))? )?(?:const )?(?:async )?fn (\w+)([\s\S]*?\r?\n)\1\}/gm;
const functionsIn = ({ path, text }: Source): readonly Written[] =>
  [...withoutTests(text).matchAll(FUNCTION)].flatMap(([, , name = '', body = '']) => {
    const words = body.replace(/\/\/.*$/gm, '').match(/[\w.]+|[^\s\w]/g) ?? [];
    return words.length < SHORTEST ? [] : [{ where: `${path} ${name}`, threes: threesOf(words) }];
  });
const alike = (one: Written, other: Written) => {
  const both = [...one.threes].filter((three) => other.threes.has(three)).length;
  return both / (one.threes.size + other.threes.size - both);
};

/** Functions that are there twice, the most alike first. */
export const doublesIn = (sources: readonly Source[]): readonly Double[] => {
  const tests = testFiles(sources);
  const all = sources.filter(({ path }) => !isTestFile(tests, path)).flatMap(functionsIn);
  return all
    .flatMap((one, at) =>
      all
        .slice(at + 1)
        .map((other) => ({ one: one.where, other: other.where, same: alike(one, other) })),
    )
    .filter(({ same }) => same >= SAME)
    .toSorted((a, b) => b.same - a.same);
};

type Pair = Pick<Double, 'one' | 'other'>;
const isPair = (a: Pair) => (b: Pair) =>
  (a.one === b.one && a.other === b.other) || (a.one === b.other && a.other === b.one);

/** What somebody has to do something about, in words. Without any it is all right. */
export const complaints = (
  doubles: readonly Double[],
  allowed: readonly Allowed[],
): readonly string[] => [
  ...doubles
    .filter((double) => !allowed.some(isPair(double)))
    .map(({ one, other }) => `There twice: ${one} and ${other}`),
  ...allowed
    .filter((pair) => !doubles.some(isPair(pair)))
    .map(({ one, other }) => `Allowed, but not there twice any more: ${one} and ${other}`),
];
