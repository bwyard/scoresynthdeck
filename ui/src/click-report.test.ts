import { describe, expect, it } from 'vitest';
import {
  backAndForth,
  neverUsed,
  nothingHappened,
  readNotes,
  regretted,
  reportOf,
  waysTo,
} from './click-report';
import type { ClickNote } from './types/ClickNote';

const press = (at: number, page: string, name: string, more: Partial<ClickNote> = {}) => ({
  at: at * 1_000,
  page,
  name,
  by: 'touch' as const,
  arrow: null,
  did: true,
  times: 1,
  ...more,
});
const arrow = (at: number, which: string, name: string, did = true) =>
  press(at, 'Main', name, { by: 'arrows', arrow: which, did });

describe('the report of click notes', () => {
  it('reads every whole line, and leaves out the rest', () => {
    const note = press(1, 'Main', 'Shape');
    const text = [JSON.stringify(note), '{"at":2,"pa', '7', '{"at":2}', ''].join('\n');
    expect(readNotes(text)).toEqual([note]);
  });

  it('counts the arrows to each thing, from the press before', () => {
    const notes = [
      arrow(1, 'right', 'Move'),
      press(2, 'Main', 'Play'),
      arrow(3, 'down', 'Shape'),
      arrow(4, 'right', 'Move'),
      arrow(5, 'ok', 'Move'),
      arrow(6, 'ok', 'Move'),
    ];
    expect(waysTo(notes)).toEqual([
      { to: 'Main: Move', presses: 3 },
      { to: 'Main: Move', presses: 1 },
    ]);
  });

  it('finds a page that was left again at once', () => {
    const there = [press(1, 'Main', 'Songs'), press(4, 'Songs', 'Main'), press(5, 'Main', 'Beat')];
    expect(backAndForth(there)).toEqual(['Main > Songs > Main']);
    const longer = there.map((note, at) => ({ ...note, at: at * 60_000 }));
    expect(backAndForth(longer)).toEqual([]);
    expect(backAndForth([...there.slice(0, 2), press(5, 'Beat', 'Main')])).toEqual([]);
  });

  it('finds what did nothing', () => {
    const notes = [press(1, 'Songs', 'New song', { did: false }), arrow(2, 'up', 'Main', false)];
    expect(nothingHappened([...notes, press(3, 'Main', 'Beat')])).toEqual([
      'Songs: New song',
      'Main: Main (arrow)',
    ]);
  });

  it('finds what was taken back right away', () => {
    const wrong = press(1, 'Build', 'Take it out');
    expect(regretted([wrong, press(3, 'Build', 'Undo')])).toEqual(['Build: Take it out']);
    expect(regretted([wrong, press(3, 'Build', 'Undo'), press(4, 'Build', 'Undo')])).toHaveLength(
      1,
    );
    expect(regretted([wrong, press(30, 'Build', 'Undo')])).toEqual([]);
  });

  it('names the controls that nobody used, and only the pages that nobody opened', () => {
    const { closed, onPages, around } = neverUsed([
      press(1, 'Main', 'Shape'),
      press(2, 'Main', 'Play'),
      arrow(3, 'right', 'Move'),
    ]);
    const [main] = onPages;
    expect(onPages.map(({ page }) => page)).toEqual(['Main']);
    expect(main?.names).toContain('Move');
    expect(main?.names).not.toContain('Shape');
    expect(closed).toContain('Drum kits');
    expect(closed).not.toContain('Main');
    expect(around).toContain('Undo');
    expect(around).not.toContain('Play');
  });

  it('is short, and has everything', () => {
    const report = reportOf([
      press(0, 'Main', 'Pads', { times: 40 }),
      arrow(60, 'right', 'Move'),
      arrow(61, 'ok', 'Move'),
      press(120, 'Main', 'Shape', { did: false }),
    ]);
    expect(report).toContain('41 by touch, 2 by arrows, 0 by key, 0 by midi, in 2 minutes');
    expect(report).toContain('  2.0 on average, 2 at most, 1 x  Main: Move');
    expect(report).toContain('  1 x  Main: Shape');
    expect(report.split('\n').length).toBeLessThan(40);
    expect(reportOf([])).toBe('There is nothing in this file yet.');
  });
});
