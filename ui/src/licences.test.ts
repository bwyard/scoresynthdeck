import { screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { readLicences } from './licences';
import written from './licences.txt?raw';
import { button, open } from './test/app';

const LINE = '='.repeat(64);
const WRITTEN = `Thank you all.

${LINE}
Zlib License
Used by: beta 1.0.0

One

${LINE}
MIT License
Used by: Alpha 2.0.0
Used by: @new/beta 1.0.0
Used by: beta 1.0.0
Used by: Gamma, and more of it

Two
=========
and more
`;

describe('the list of licences', () => {
  const { byName, byLicence } = readLicences(WRITTEN);
  const titles = (entries: typeof byName) =>
    entries.map(({ group, title }) => `${group}: ${title}`);

  it('is sorted by name, with each work once and all its licences', () => {
    expect(titles(byName)).toEqual([
      ': Thank you',
      'A: Alpha 2.0.0',
      'B: beta 1.0.0',
      'G: Gamma, and more of it',
      'N: @new/beta 1.0.0',
    ]);
    const beta = byName.find(({ title }) => title === 'beta 1.0.0')?.text;
    expect(beta).toContain('One');
    expect(beta).toContain('and more');
  });

  it('is sorted by licence', () => {
    expect(titles(byLicence)).toEqual([
      ': Thank you',
      'MIT License: @new/beta 1.0.0',
      'MIT License: Alpha 2.0.0',
      'MIT License: beta 1.0.0',
      'MIT License: Gamma, and more of it',
      'Zlib License: beta 1.0.0',
    ]);
  });

  const real = readLicences(written);
  const worksOf = (name: RegExp) => real.byName.filter(({ title }) => name.test(title));

  it('knows the licence, the work and the text of everything in the app', () => {
    const kinds = new Set(real.byLicence.map(({ group }) => group));
    expect([...kinds].filter((kind) => kind && !/licen[cs]e/i.test(kind))).toEqual([]);
    expect(real.byName.filter(({ title, text }) => !title || text.length < 200)).toEqual([]);
    expect(real.byName.length).toBeGreaterThan(100);
  });

  it('has no text where somebody still had to fill in a name', () => {
    const forms = real.byName.filter(({ text }) => /<(year|owner|copyright holders)>/i.test(text));
    expect(forms.map(({ title }) => title)).toEqual([]);
  });

  it.each([
    [/^mi-plaits-dsp /, 'Copyright (c) 2022 Oliver Rockstedt'],
    [/^Plaits /, 'Copyright 2016 Emilie Gillet.'],
    [/^Score .*score-effects/, 'Bree Yard'],
    [/^Score .*score-voices/, 'Bree Yard'],
    [/^BeepBox FM, and settings/, '2012-2024 John Nesky'],
    [/^symphonia /, 'Mozilla Public License'],
    [/^libm /, 'Copyright (c) 2018 Jorge Aparicio'],
  ])('has %s, with whose it is', (name, whose) => {
    expect(worksOf(name).map(({ text }) => text)).toEqual([expect.stringContaining(whose)]);
  });

  it('says on the first page where the source is of all that has the Mozilla licence', () => {
    const [thanks] = real.byName;
    const names = real.byLicence
      .filter(({ group }) => group.startsWith('Mozilla'))
      .map(({ title }) => (title.split(' ')[0] ?? title).replace(/^symphonia.*/, 'Symphonia'));
    expect(names.length).toBeGreaterThan(5);
    expect(names.filter((name) => !thanks?.text.includes(name))).toEqual([]);
  });
});

describe.each([
  { front: 'the deck', device: true, way: ['Menu', 'Settings', 'Licences'] },
  { front: 'the computer', device: false, way: ['Licences'] },
])('the page Licences on $front', ({ device, way }) => {
  it('shows one licence at a time, in two orders', async () => {
    const { user } = await open({ device });
    await way.reduce(async (before, name) => {
      await before;
      await user.click(button(name));
    }, Promise.resolve());
    expect(await screen.findByText(/a Rust version of Plaits/)).toBeVisible();
    await user.click(button('BeepBox FM, and settings of other sounds from BeepBox'));
    expect(screen.getByText(/2012-2024 John Nesky and contributing authors/)).toBeVisible();
    await user.click(button('By licence'));
    const list = within(screen.getByRole('navigation', { name: 'All licences' }));
    expect(list.getByRole('heading', { name: 'MIT License' })).toBeVisible();
    expect(screen.getByText(/Thank you all/)).toBeVisible();
  });
});
