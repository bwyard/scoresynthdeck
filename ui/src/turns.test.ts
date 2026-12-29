import { describe, expect, it, vi } from 'vitest';
import { createInOrder, createNewest, createTurns } from './turns';

describe('answers that overtake each other', () => {
  it('leaves out an old one, but not because a later one failed', async () => {
    const inOrder = createInOrder();
    const used = vi.fn<(answer: string) => void>();
    let answer: (text: string) => void = () => undefined;
    const slow = new Promise<string>((resolve) => {
      answer = resolve;
    });
    const old = inOrder(() => slow, used);
    await inOrder(() => Promise.resolve('new'), used);
    answer('old');
    await old;
    expect(used.mock.calls).toEqual([['new']]);
    const next = inOrder(() => Promise.resolve('next'), used);
    await expect(inOrder(() => Promise.reject(new Error('no')), used)).rejects.toThrow('no');
    await next;
    expect(used).toHaveBeenLastCalledWith('next');
  });
});

describe('an answer that comes late', () => {
  it('is only wanted while nothing newer has begun', () => {
    const begin = createNewest();
    const first = begin();
    expect(first()).toBe(true);
    const second = begin();
    expect([first(), second()]).toEqual([false, true]);
  });
});

describe('one thing after the other', () => {
  it('waits for what came before', async () => {
    const inTurn = createTurns();
    const done = vi.fn<(what: string) => void>();
    const first = inTurn(async () => {
      await new Promise((resolve) => setTimeout(resolve, 20));
      done('first');
    });
    const second = inTurn(() => {
      done('second');
    });
    await Promise.all([second, first]);
    expect(done.mock.calls).toEqual([['first'], ['second']]);
  });

  it('goes on after something that failed', async () => {
    const inTurn = createTurns();
    const failed = inTurn(() => Promise.reject(new Error('no')));
    const next = inTurn(() => 'done');
    await expect(failed).rejects.toThrow('no');
    await expect(next).resolves.toBe('done');
  });
});
