import eslint from '@eslint/js';
import prettier from 'eslint-config-prettier';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import svelteParser from 'svelte-eslint-parser';
import tseslint from 'typescript-eslint';

const NO_CLASS = 'Prefer functions and plain values over classes.';
const NO_LOOP = 'Prefer map, filter, find or flatMap over a loop.';
const NO_CHANGE = 'Make a new value and keep the old one as it is.';
/** The window's code has stricter rules than the scripts. */
const banned = [
  { selector: 'ClassDeclaration', message: NO_CLASS },
  { selector: 'ClassExpression', message: NO_CLASS },
  {
    selector:
      ':matches(ForStatement, ForInStatement, ForOfStatement, WhileStatement, DoWhileStatement)',
    message: NO_LOOP,
  },
  { selector: 'UpdateExpression', message: NO_CHANGE },
  {
    selector:
      'CallExpression[callee.property.name=/^(push|pop|shift|unshift|splice|sort|reverse)$/]',
    message: NO_CHANGE,
  },
];

/** Parts are made of smaller parts: sparks, glyphs, sigils and then arcana. Never the other way round. */
const LEVELS = ['sparks', 'glyphs', 'sigils', 'arcana'];
/** Only the larger parts know the whole app. The small ones get what they show. */
const SMALL = ['sparks', 'glyphs'];
/** The app has two front pages. What is only for one of them is in a folder with its name. */
const PC = { group: ['**/pc/*'], message: 'Only the window on a computer has this.' };
const DECK = { group: ['**/deck/*'], message: 'Only the real deck has this.' };
const PLACES = [
  { folder: '', banned: [PC, DECK] },
  { folder: 'deck/', banned: [PC] },
  // The computer can show a picture of the real deck.
  { folder: 'pc/', banned: [] },
];
const levelRules = LEVELS.flatMap((level, at) => PLACES.map((place) => ({ level, at, ...place })))
  .map(({ level, at, folder, banned: others }) => ({
    files: [`ui/src/${level}/${folder}*.svelte`],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            ...others,
            ...LEVELS.slice(at + 1).map((larger) => ({
              group: [`**/${larger}/*`],
              message: `${level} are not made of ${larger}.`,
            })),
            ...(SMALL.includes(level)
              ? [{ group: ['**/session.svelte'], message: 'Give it only what it shows.' }]
              : []),
          ],
        },
      ],
    },
  }))
  .filter(({ rules }) => rules['no-restricted-imports'][1].patterns.length);

export default tseslint.config(
  {
    ignores: [
      '**/node_modules/**',
      '**/target/**',
      '**/gen/**',
      'ui/dist/**',
      'ui/src/types/**',
      'case/out/**',
      'board/out/**',
      // Their types come with tscircuit, which is only installed in that folder. KiCad checks them.
      'board/**/*.tsx',
      'firmware/**/bootrom.ts',
    ],
  },
  eslint.configs.recommended,
  tseslint.configs.strictTypeChecked,
  tseslint.configs.stylisticTypeChecked,
  ...svelte.configs['flat/recommended'],
  prettier,
  {
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    rules: {
      complexity: ['error', 10],
      'max-depth': ['error', 3],
      'max-params': ['error', 4],
      'no-restricted-syntax': [
        'error',
        { selector: 'ClassDeclaration', message: NO_CLASS },
        { selector: 'ClassExpression', message: NO_CLASS },
      ],
      'no-console': ['error', { allow: ['warn', 'error'] }],
      'prefer-const': 'error',
      '@typescript-eslint/consistent-type-definitions': ['error', 'type'],
      '@typescript-eslint/consistent-type-imports': ['error', { prefer: 'type-imports' }],
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_' },
      ],
    },
  },
  {
    files: ['**/*.svelte', '**/*.svelte.ts'],
    languageOptions: {
      parser: svelteParser,
      parserOptions: { parser: tseslint.parser, extraFileExtensions: ['.svelte'] },
      globals: globals.browser,
    },
    // `let { x } = $props()` and $state are changed by Svelte, which this rule cannot see.
    rules: { 'prefer-const': 'off' },
  },
  {
    files: ['ui/src/**/*.{ts,svelte}'],
    rules: {
      eqeqeq: 'error',
      'no-restricted-syntax': ['error', ...banned],
      '@typescript-eslint/no-unsafe-type-assertion': 'error',
      '@typescript-eslint/switch-exhaustiveness-check': [
        'error',
        { considerDefaultExhaustiveForUnions: true },
      ],
    },
  },
  {
    files: ['ui/src/**/*.svelte'],
    rules: {
      'svelte/block-lang': ['error', { script: 'ts' }],
      'svelte/button-has-type': 'error',
      'svelte/derived-has-same-inputs-outputs': 'error',
      'svelte/no-add-event-listener': 'error',
      'svelte/no-ignored-unsubscribe': 'error',
      'svelte/no-target-blank': 'error',
      'svelte/no-top-level-browser-globals': 'error',
      'svelte/require-event-prefix': 'error',
      'svelte/shorthand-attribute': 'error',
      'svelte/shorthand-directive': 'error',
      // The linter does not know the types of events and callbacks in the markup. svelte-check does.
      '@typescript-eslint/no-unsafe-argument': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
    },
  },
  {
    // A command, so it prints what it found.
    files: ['board/**/*.ts', 'case/*.ts', 'licences/*.ts'],
    rules: { 'no-console': 'off' },
  },
  {
    // Matchers from the test tools have types the linter cannot follow.
    files: ['**/*.test.ts'],
    rules: {
      '@typescript-eslint/no-unsafe-call': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
    },
  },
  {
    // Plain scripts have no types to check.
    files: ['**/*.{js,mjs}', '**/*.config.ts'],
    extends: [tseslint.configs.disableTypeChecked],
    languageOptions: { globals: globals.node },
    rules: { 'no-console': 'off' },
  },
  ...levelRules,
);
