/** What the case and everything on it looks like: bare aluminium, white caps and dark buttons. */
export const PAINT = {
  case: '#c3c6cc',
  words: '#1a181e',
  button: '#57506a',
  buttonWords: '#ffffff',
  slot: '#0d0c10',
  cap: '#f3efe6',
  capLine: '#1a181e',
  white: '#f3efe6',
  black: '#2b2830',
  hole: '#4d473a',
} as const;

/** The same, as names for the styles. */
export const PAINTED = Object.entries(PAINT)
  .map(([name, colour]) => `--paint-${name}: ${colour}`)
  .join('; ');
