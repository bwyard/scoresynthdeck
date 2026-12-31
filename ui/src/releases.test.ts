import { screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import app from '../../crates/deck-sim/tauri.conf.json';
import { readReleases, RELEASES } from './releases';
import { button, open, openFromMenu } from './test/app';

const WRITTEN = `# Changelog

## [0.3.0](https://github.com/a/b/compare/v0.2.0...v0.3.0) (2027-01-02)


### Features

* **beat:** a longer beat ([#12](https://github.com/a/b/issues/12)) ([abc1234](https://github.com/a/b/commit/abc1234)), closes [#9](https://github.com/a/b/issues/9)
* knobs (all of them) move


### Bug Fixes

* no more clicks ([def5678](https://github.com/a/b/commit/def5678))

## 0.2.0 (2027-01-01)

### Something else

* old
`;

describe('the changelog', () => {
  it('is read without links to the code', () => {
    expect(readReleases(WRITTEN)).toEqual([
      {
        version: '0.3.0',
        date: '2027-01-02',
        parts: [
          { name: 'New', items: ['Beat: a longer beat', 'Knobs (all of them) move'] },
          { name: 'Fixed', items: ['No more clicks'] },
        ],
      },
      { version: '0.2.0', date: '2027-01-01', parts: [{ name: 'Something else', items: ['Old'] }] },
    ]);
    expect(readReleases('')).toEqual([]);
  });

  it('begins with the version of this app', () => {
    const [newest] = RELEASES;
    expect(newest?.version).toBe(app.version);
    expect(newest?.parts.flatMap(({ items }) => items)).not.toEqual([]);
  });
});

describe("What's new", () => {
  it('is in Settings, and shows what each version brought', async () => {
    const { user } = await open();
    await openFromMenu(user, 'Settings');
    expect(screen.getByText(`This is version ${app.version}`)).toBeVisible();
    await user.click(button("What's new"));
    expect(button(`Version ${app.version}`)).toHaveAttribute('aria-current', 'page');
    const [first] = RELEASES[0]?.parts[0]?.items ?? [];
    expect(screen.getByText(first ?? '')).toBeVisible();
  });

  it('says a change once that is in there for two commits', () => {
    const twice = `## 0.2.0 (2027-01-02)

### Bug Fixes

* a late note ([1234567](https://example.com/1))
* a late note ([89abcde](https://example.com/2))
`;
    expect(readReleases(twice)[0]?.parts[0]?.items).toEqual(['A late note']);
  });
});
