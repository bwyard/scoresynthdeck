import { beforeEach, describe, expect, it, vi } from 'vitest';
import { createHolding, HOLD_MS } from './holding';

describe('a button that is held', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    return () => {
      vi.useRealTimers();
    };
  });
  const begin = () => {
    const tap = vi.fn();
    const hold = vi.fn();
    const did = () => ({ taps: tap.mock.calls.flat(), holds: hold.mock.calls.flat() });
    return { did, holding: createHolding<string>(tap, hold) };
  };

  it('is a tap when it is let go a moment before the time is over', () => {
    const { did, holding } = begin();
    holding.press('ok');
    vi.advanceTimersByTime(HOLD_MS - 1);
    expect(did()).toEqual({ taps: [], holds: [] });
    holding.letGo('ok');
    vi.advanceTimersByTime(HOLD_MS * 3);
    expect(did()).toEqual({ taps: ['ok'], holds: [] });
  });

  it('is held once, however long, and is no tap after that', () => {
    const { did, holding } = begin();
    holding.press('ok');
    vi.advanceTimersByTime(HOLD_MS);
    expect(did()).toEqual({ taps: [], holds: ['ok'] });
    vi.advanceTimersByTime(HOLD_MS * 9);
    holding.letGo('ok');
    expect(did()).toEqual({ taps: [], holds: ['ok'] });
  });

  it('is nothing when the finger goes off it', () => {
    const { did, holding } = begin();
    holding.press('down');
    holding.forget();
    holding.letGo('down');
    vi.advanceTimersByTime(HOLD_MS * 2);
    expect(did()).toEqual({ taps: [], holds: [] });
  });

  it('is a tap when the next one comes before it is let go', () => {
    const { did, holding } = begin();
    holding.press('down');
    holding.press('ok');
    holding.letGo('down');
    holding.letGo('ok');
    vi.advanceTimersByTime(HOLD_MS * 2);
    expect(did()).toEqual({ taps: ['down', 'ok'], holds: [] });
  });
});
