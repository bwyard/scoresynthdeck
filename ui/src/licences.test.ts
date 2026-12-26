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
Used by: Alpha 2.0.0, @new/beta 1.0.0, beta 1.0.0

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
      'Zlib License: beta 1.0.0',
    ]);
  });

  it('knows the licence, the work and the text of everything in the app', () => {
    const real = readLicences(written);
    const kinds = new Set(real.byLicence.map(({ group }) => group));
    expect([...kinds].filter((kind) => kind && !/licen[cs]e/i.test(kind))).toEqual([]);
    expect(real.byName.filter(({ title, text }) => !title || text.length < 200)).toEqual([]);
    expect(real.byName.length).toBeGreaterThan(100);
  });
});

describe.each([
  { front: 'the deck', device: true, way: ['Settings', 'Licences'] },
  { front: 'the computer', device: false, way: ['Licences'] },
])('the page Licences on $front', ({ device, way }) => {
  it('shows one licence at a time, in two orders', async () => {
    const { user } = await open({ device });
    await way.reduce(async (before, name) => {
      await before;
      await user.click(button(name));
    }, Promise.resolve());
    expect(await screen.findByText(/mi-plaits-dsp, a Rust version of Plaits/)).toBeVisible();
    await user.click(button('settings of sounds from BeepBox'));
    expect(screen.getByText(/2012-2024 John Nesky and contributing authors/)).toBeVisible();
    await user.click(button('By licence'));
    const list = within(screen.getByRole('navigation', { name: 'All licences' }));
    expect(list.getByRole('heading', { name: 'MIT License' })).toBeVisible();
    expect(screen.getByText(/Thank you all/)).toBeVisible();
  });
});
