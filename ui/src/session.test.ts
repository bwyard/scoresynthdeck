import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { HOLD_MS } from './holding';
import { PIANO } from './parts';
import { createSession } from './session.svelte';
import { createStore } from './test/app';
import { createFakeDeck } from './test/fake-deck';
import type { Everything } from './types/Everything';

/** The session alone, without a window. The clock only goes on when a test says so. */
const begin = async (start: Partial<Everything> = {}) => {
  const deck = createFakeDeck(start);
  const session = createSession(deck, createStore());
  const end = session.start();
  await vi.advanceTimersByTimeAsync(0);
  const press = (button: string) => {
    deck.tell('control', { kind: 'press', button });
  };
  const played = () => deck.play.mock.calls.map(([event]) => event);
  return { deck, session, end, press, played };
};

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe('following the deck', () => {
  it('looks for keyboards until it ends', async () => {
    const { deck, session, end } = await begin();
    deck.keyboards.mockResolvedValue(['Small piano']);
    await vi.advanceTimersByTimeAsync(1999);
    expect(session.keyboards).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(session.keyboards).toEqual(['Small piano']);
    end();
    deck.keyboards.mockClear();
    await vi.advanceTimersByTimeAsync(10_000);
    expect(deck.keyboards).not.toHaveBeenCalled();
    deck.tell('control', { kind: 'lowest', note: 72 });
    expect(session.lowest).toBe(48);
  });

  it('takes the lowest key from the deck, and moves on from there', async () => {
    const { deck, session } = await begin();
    deck.tell('control', { kind: 'lowest', note: 60 });
    expect(session.lowest).toBe(60);
    session.commands.octaveDown();
    expect(session.lowest).toBe(48);
    session.act('key', { kind: 'key', above: 4 });
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ part: PIANO, note: 52 }));
  });

  it('shows the keys of a MIDI keyboard wherever its octave buttons take them', async () => {
    const { deck, session } = await begin();
    const tap = (note: number) => {
      deck.tell('live', { kind: 'noteOn', part: PIANO, note, velocity: 0.8 });
      deck.tell('key', note);
      deck.tell('live', { kind: 'noteOff', part: PIANO, note });
      return session.lowest;
    };
    expect([48, 72, 36, 60, 24, 12, 0, 24].map(tap)).toEqual([48, 48, 36, 36, 24, 12, 0, 0]);
    expect([84, 108, 120].map(tap)).toEqual([60, 84, 96]);
  });

  it('stays where a key is held while the other hand plays far away', async () => {
    const { deck, session } = await begin();
    const press = (note: number) => {
      deck.tell('live', { kind: 'noteOn', part: PIANO, note, velocity: 0.8 });
      deck.tell('key', note);
    };
    press(50);
    press(90);
    expect(session.lowest).toBe(48);
    deck.tell('live', { kind: 'noteOff', part: PIANO, note: 50 });
    press(91);
    expect(session.lowest).toBe(72);
  });

  it('keeps only the newest part of the wave', async () => {
    const { deck, session } = await begin();
    expect(session.wave).toHaveLength(512);
    deck.tell('drawing', [1, 2]);
    expect(session.wave).toHaveLength(512);
    expect(session.wave.slice(-3)).toEqual([0, 1, 2]);
  });

  it('sends the arrows to a screen until that is gone, and they are no buttons', async () => {
    const { session, press, deck } = await begin();
    const steer = vi.fn();
    const leave = session.steerWith({ step: steer, jump: vi.fn() });
    press('left');
    press('play');
    leave();
    press('right');
    expect(steer.mock.calls).toEqual([['left']]);
    expect(deck.run).toHaveBeenCalledTimes(1);
  });
});

describe('an arrow of the deck that is held', () => {
  const steered = async () => {
    const begun = await begin();
    const step = vi.fn();
    const jump = vi.fn(() => 'Bottom bar');
    begun.session.steerWith({ step, jump });
    const letGo = (button: string) => {
      begun.deck.tell('control', { kind: 'release', button });
    };
    return { ...begun, step, jump, letGo };
  };

  it('jumps once and says where to, and is no step when it is let go', async () => {
    const { session, press, letGo, step, jump } = await steered();
    press('ok');
    await vi.advanceTimersByTimeAsync(HOLD_MS * 4);
    letGo('ok');
    expect(jump.mock.calls).toEqual([['ok']]);
    expect(step).not.toHaveBeenCalled();
    expect(session.message).toBe('Bottom bar');
  });

  it('is one step when it is only tapped', async () => {
    const { press, letGo, step, jump } = await steered();
    press('down');
    await vi.advanceTimersByTimeAsync(HOLD_MS - 1);
    letGo('down');
    await vi.advanceTimersByTimeAsync(HOLD_MS * 4);
    expect(step.mock.calls).toEqual([['down']]);
    expect(jump).not.toHaveBeenCalled();
  });

  it('only waits for up, down and OK', async () => {
    const { press, letGo, step, jump } = await steered();
    press('left');
    expect(step.mock.calls).toEqual([['left']]);
    await vi.advanceTimersByTimeAsync(HOLD_MS * 4);
    letGo('left');
    expect(step).toHaveBeenCalledOnce();
    expect(jump).not.toHaveBeenCalled();
  });

  it.each(['left', 'right'])('goes before %s, which is pressed while it is down', async (side) => {
    const { press, letGo, step, jump } = await steered();
    press('down');
    press(side);
    letGo('down');
    letGo(side);
    await vi.advanceTimersByTimeAsync(HOLD_MS * 4);
    expect(step.mock.calls).toEqual([['down'], [side]]);
    expect(jump).not.toHaveBeenCalled();
  });

  it('goes before another button too', async () => {
    const { deck, press, letGo, step } = await steered();
    step.mockImplementation(() => {
      expect(deck.run).not.toHaveBeenCalled();
    });
    press('ok');
    press('play');
    letGo('ok');
    expect(step.mock.calls).toEqual([['ok']]);
    expect(deck.run).toHaveBeenCalledOnce();
  });
});

describe('hearing what was chosen', () => {
  it('plays the last key for half a second', async () => {
    const { deck, session, played } = await begin();
    deck.tell('key', 67);
    session.commands.nextSound();
    expect(played().slice(1)).toEqual([{ kind: 'noteOn', part: PIANO, note: 67, velocity: 0.8 }]);
    await vi.advanceTimersByTimeAsync(499);
    expect(played()).toHaveLength(2);
    await vi.advanceTimersByTimeAsync(1);
    expect(played().slice(2)).toEqual([{ kind: 'noteOff', part: PIANO, note: 67 }]);
  });

  it('ends the note before the next sound, which then plays as long', async () => {
    const { session, played } = await begin();
    session.commands.nextSound();
    await vi.advanceTimersByTimeAsync(400);
    session.commands.nextSound();
    expect(played().map(({ kind }) => kind)).toEqual([
      'sound',
      'noteOn',
      'noteOff',
      'sound',
      'noteOn',
    ]);
    await vi.advanceTimersByTimeAsync(499);
    expect(played()).toHaveLength(5);
  });

  it('goes to the sound before, round the end', async () => {
    const { deck, session } = await begin();
    session.commands.previousSound();
    expect(deck.play).toHaveBeenCalledWith({ kind: 'sound', part: PIANO, sound: 3 });
    expect(session.nameFor(PIANO)).toBe('Kick');
  });

  it('plays no row that is picked in the beat while recording', async () => {
    const { deck, session } = await begin();
    await session.show('beat');
    await session.commands.record();
    deck.tell('control', { kind: 'turn', knob: 0, by: 2 });
    expect(session.selected).toBe(2);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('is not called changed before the deck has answered, and does not move any more', async () => {
    const { deck, session } = await begin();
    const moving = session.parts.map((part) => ({
      ...part,
      movement: { ...part.movement, amount: 0.5 },
    }));
    deck.tell('parts', moving);
    session.choose({ list: 'ready', at: 1 });
    expect(session.parts[PIANO]).toMatchObject({ sound: 1, knobs: [0.9, 0.5, 0.5, 0.5] });
    expect(session.isChanged).toBe(false);
  });
});

describe('choosing while a sample is still read', () => {
  const SAMPLES = [7, 8, 9, 10].map((id) => ({ id, name: `Sample ${String(id)}` }));
  /** Every sample takes a second to read. */
  const beginSlowly = async () => {
    const all = await begin();
    const { deck, session } = all;
    deck.own.mockResolvedValue(SAMPLES);
    await session.sampling.look();
    const read = deck.useSample.getMockImplementation();
    deck.useSample.mockImplementation(async (id, part) => {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      if (!read) throw new Error('nothing to read with');
      return read(id, part);
    });
    return { ...all, wait: () => vi.advanceTimersByTimeAsync(5000) };
  };
  const sample = (at: number) => ({ list: 'sample', at }) as const;

  it('counts every click of the knob, and reads only where that ends', async () => {
    const { deck, session, wait } = await beginSlowly();
    session.choose(sample(7));
    await vi.advanceTimersByTimeAsync(100);
    session.commands.nextSound();
    session.commands.nextSound();
    session.commands.nextSound();
    expect(session.place).toMatchObject(sample(10));
    await wait();
    expect(session.parts[PIANO]?.sample?.id).toBe(10);
    expect(deck.useSample.mock.calls).toEqual([
      [7, PIANO],
      [10, PIANO],
    ]);
  });

  it('ends with the ready-made sound that was chosen last', async () => {
    const { deck, session, wait } = await beginSlowly();
    session.choose(sample(7));
    await vi.advanceTimersByTimeAsync(100);
    session.choose({ list: 'ready', at: 1 });
    expect(session.place).toMatchObject({ list: 'ready', at: 1 });
    await wait();
    expect(session.nameFor(PIANO)).toBe('Church organ');
    const given = deck.play.mock.calls.findIndex(([event]) => event.kind === 'ready');
    expect(deck.play.mock.invocationCallOrder[given]).toBeGreaterThan(
      deck.useSample.mock.invocationCallOrder[0] ?? Infinity,
    );
  });

  it('gives each pad its own, and plays none that somebody left', async () => {
    const { session, played, wait } = await beginSlowly();
    session.hitPad('finger', 1);
    session.choose(sample(8));
    session.hitPad('finger', 2);
    session.choose(sample(9));
    session.hitPad('finger', 3);
    const before = played().length;
    await wait();
    expect([1, 2].map((pad) => session.parts[pad]?.sample?.id)).toEqual([8, 9]);
    expect(played()).toHaveLength(before);
  });

  it('goes back to the old sound when the last one can not be read, and says why', async () => {
    const { deck, session, wait } = await beginSlowly();
    deck.useSample.mockRejectedValueOnce('it is gone');
    session.choose(sample(8));
    await wait();
    expect(session.message).toBe('Not used: it is gone');
    expect(session.nameFor(PIANO)).toBe('Classic synth');
    expect(session.place).not.toMatchObject(sample(8));
  });

  it('forgets no press of Fine, no pad that is stopped and no name', async () => {
    const { deck, session, wait } = await beginSlowly();
    session.hitPad('finger', 2);
    session.choose(sample(7));
    await wait();
    const { sampling, mine } = session;
    const finer = () => sampling.changeCut(({ fine }) => ({ fine: fine + 0.1 }));
    mine.beginKeeping();
    await Promise.all([
      finer(),
      finer(),
      sampling.toggleStop(4),
      sampling.toggleStop(5),
      mine.take('Creak'),
    ]);
    expect(session.parts[2]?.sample?.fine).toBeCloseTo(0.2);
    expect(session.parts[2]?.stops).toBe(0b11010);
    expect(deck.keepSound).toHaveBeenCalledWith(2, 'Creak');
  });
});

describe('playing with fingers', () => {
  it('slides on the piano only with a finger that began there', async () => {
    const { deck, session } = await begin();
    session.hitPad('finger', 2);
    deck.play.mockClear();
    session.slide('finger', 60);
    session.slide('nobody', 60);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('does nothing for a pad that is not there', async () => {
    const { deck, session } = await begin();
    session.hitPad('finger', 17);
    expect(deck.play).not.toHaveBeenCalled();
  });
});

describe('the pages', () => {
  it('say what the button of the shape does next', async () => {
    const { session } = await begin();
    const next = () => {
      session.nextShaping();
      return [session.turning, session.message];
    };
    expect([next(), next(), next()]).toEqual([
      ['shape', 'Press again: let it move'],
      ['move', 'Now turn up How much'],
      ['sound', 'Play something!'],
    ]);
  });

  it('shows a song that was opened on Main, with its own sounds', async () => {
    const { session } = await begin();
    session.choose({ list: 'ready', at: 0 });
    await session.show('beat');
    await session.show('songs');
    await session.open('song-1766000000');
    expect(session.side).toBe('pads');
    expect(session.nameFor(PIANO)).toBe('Classic synth');
  });

  it('has a song that was just saved in the list', async () => {
    const { session } = await begin();
    await session.commands.save();
    expect(session.tape.saved).toEqual(['song-1766000000']);
  });

  it('closes the microphone and stops for a new song', async () => {
    const { deck, session } = await begin();
    await session.commands.microphone();
    await session.tape.begin();
    expect(deck.microphone).toHaveBeenLastCalledWith(false);
    expect([session.tape.listening, session.tape.playing]).toEqual([false, false]);
    expect(session.tape.saved).toEqual(['song-1766000000']);
  });

  it('goes slower, but not slower than the song can', async () => {
    const { deck, session } = await begin();
    await session.commands.slower();
    expect(session.tape.song.tempo).toBe(95);
    deck.tell('song', { ...session.tape.song, tempo: 62 });
    await session.commands.slower();
    expect(session.tape.song.tempo).toBe(60);
  });
});

describe('the lights', () => {
  it('go out after a moment, but the name of a note can be read for longer', async () => {
    const { deck, session } = await begin();
    const { lights } = session;
    deck.tell('loop', [1, 33]);
    await vi.advanceTimersByTimeAsync(119);
    expect(lights.isLit(1, 33)).toBe(true);
    expect(lights.isLit(1, 34)).toBe(false);
    expect(lights.isLit(2, 33)).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(lights.isLit(1, 33)).toBe(false);
    await vi.advanceTimersByTimeAsync(479);
    expect(lights.looped(1)).toEqual([33]);
    await vi.advanceTimersByTimeAsync(1);
    expect(lights.looped(1)).toEqual([]);
  });

  it('name every note once, from low to high', async () => {
    const { deck, session } = await begin();
    [64, 60, 64].forEach((note) => {
      deck.tell('loop', [0, note]);
      deck.tell('live', { kind: 'noteOn', part: 0, note, velocity: 1 });
    });
    expect(session.lights.looped(0)).toEqual([60, 64]);
    expect(session.lights.held(0)).toEqual([60, 64]);
    deck.tell('live', { kind: 'noteOff', part: 0, note: 64 });
    expect(session.lights.held(0)).toEqual([60]);
  });
});

describe('the tape', () => {
  it('records into a song that plays without starting it again', async () => {
    const { deck, session } = await begin();
    deck.addLayer();
    await session.commands.play();
    await session.commands.record();
    expect(deck.run.mock.calls).toEqual([[false, false]]);
    expect(session.tape.recording).toBe(true);
  });

  it('counts in for the first recording, also when it plays already', async () => {
    const { deck, session } = await begin();
    await session.commands.play();
    await session.commands.record();
    expect(deck.run.mock.calls).toEqual([
      [false, false],
      [true, false],
    ]);
  });

  it('shows the step only while it plays', async () => {
    const { deck, session } = await begin();
    deck.tell('step', 3);
    expect(session.tape.step).toBeNull();
    await session.commands.play();
    deck.tell('step', 3);
    expect(session.tape.step).toBe(3);
    await session.commands.play();
    expect(session.tape.step).toBeNull();
  });

  it('finishes the keys before the microphone opens', async () => {
    const { deck, session } = await begin();
    await session.commands.record();
    await session.commands.microphone();
    expect(deck.record).toHaveBeenLastCalledWith(false);
    expect(session.tape.recording).toBe(false);
    expect(session.tape.listening).toBe(true);
  });

  it('closes the microphone for a song that is opened', async () => {
    const { deck, session } = await begin();
    await session.commands.microphone();
    await session.open('song-1766000000');
    expect(deck.microphone).toHaveBeenLastCalledWith(false);
    expect(session.tape.listening).toBe(false);
  });

  it('opens the microphone after all when it is wanted again in time', async () => {
    const { deck, session } = await begin();
    let opened: (done: null) => void = () => undefined;
    deck.microphone.mockReturnValueOnce(
      new Promise((resolve) => {
        opened = resolve;
      }),
    );
    session.commands.microphone();
    session.commands.microphone();
    expect(session.tape.listening).toBe(false);
    session.commands.microphone();
    opened(null);
    await vi.advanceTimersByTimeAsync(0);
    expect(deck.microphone.mock.calls).toEqual([[true]]);
    expect(deck.run).toHaveBeenCalledWith(true, false);
    expect(session.tape.listening).toBe(true);
  });
});

describe('the row of the beat', () => {
  it('is picked with the first knob, and stays between the ends', async () => {
    const { deck, session } = await begin();
    await session.show('beat');
    const turn = (knob: number, by: number) => {
      deck.tell('control', { kind: 'turn', knob, by });
    };
    turn(0, -1);
    expect(session.selected).toBe(PIANO);
    expect(deck.play).not.toHaveBeenCalled();
    turn(0, 99);
    expect(session.selected).toBe(16);
    turn(0, -99);
    expect(session.selected).toBe(PIANO);
  });

  it('leaves the knobs after it to the sounds', async () => {
    const { session } = await begin();
    session.hitPad('finger', 2);
    await session.show('beat');
    expect(session.dials.map(({ name, knob }) => [name, knob])).toEqual([
      ['Row', 0],
      ['Group', 1],
      ['Sound', 2],
      ['This sound', 4],
    ]);
    // Its name is above the steps already. Here it would push the last knob off the screen.
    expect(session.dials[0]?.text).toBe('2');
  });
});

describe('the keys while the beat is open', () => {
  it('play the row that was just picked, and never the one before', async () => {
    const { deck, session } = await begin();
    session.hitPad('finger', 2);
    await session.show('beat');
    session.hitKey('key', 60);
    session.hitRow('finger', 4);
    session.hitKey('key', 62);
    const order = [
      ...deck.keysPlay.mock.invocationCallOrder,
      ...deck.play.mock.invocationCallOrder,
    ];
    expect(deck.keysPlay.mock.calls).toEqual([[2], [4]]);
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ part: PIANO, note: 62 }));
    expect(Math.max(...order)).toBe(deck.play.mock.invocationCallOrder.at(-1));
    expect([session.selected, session.stepNote]).toEqual([4, 62]);
    session.commands.back();
    session.hitKey('key', 64);
    expect(deck.keysPlay).toHaveBeenLastCalledWith(PIANO);
    expect(session.selected).toBe(PIANO);
  });

  it('goes to the pad that is hit, and stays there while the piano plays', async () => {
    const { deck, session } = await begin();
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await session.show('beat');
    deck.tell('live', { kind: 'noteOn', part: 5, note: 37, velocity: 1 });
    deck.tell('key', 60);
    expect(session.selected).toBe(5);
  });
});

describe('the names of the pads', () => {
  it('have their note only while another pad has the same sound', async () => {
    const { session } = await begin();
    expect([session.padName(1), session.padName(2)]).toEqual(['Kick A1', 'Kick A#1']);
    session.hitPad('finger', 1);
    session.choose({ list: 'ready', at: 0 });
    expect(session.padName(1)).toBe('Grand piano');
    session.hitPad('finger', 2);
    session.choose({ list: 'ready', at: 0 });
    expect([session.padName(1), session.padName(2)]).toEqual(['Grand piano A1', 'Grand piano A#1']);
    expect(session.padName(PIANO)).toBe('Classic synth');
  });

  describe('after a kit', () => {
    const PIANO_KNOBS = [0.3, 0.5, 0.5, 0.5];
    const ORGAN_KNOBS = [0.9, 0.5, 0.5, 0.5];
    /** Pad 3 plays the grand piano, and gets this from the kit. The deck says so before it answers. */
    const openKit = async (sound: number, knobs: number[], turned = PIANO_KNOBS) => {
      const all = await begin();
      const { deck, session } = all;
      const withPad = (part: object) =>
        session.parts.map((it, at) => (at === 3 ? { ...it, ...part } : it));
      session.hitPad('finger', 3);
      session.choose({ list: 'ready', at: 0 });
      const old = withPad({ knobs: turned });
      deck.tell('parts', old);
      const parts = withPad({ sound, knobs });
      deck.openKit.mockImplementationOnce(() => {
        deck.tell('parts', parts);
        return Promise.resolve([{ parts, song: session.tape.song }, null]);
      });
      await session.sampling.openKit('Mine');
      return {
        ...all,
        undo: () => {
          deck.tell('parts', old);
        },
      };
    };

    it.each([
      ['another synth', 3, ORGAN_KNOBS, 'Big kick'],
      ['the same synth', 1, ORGAN_KNOBS, 'Church organ'],
      ['a sound that is not ready-made', 1, [0.1, 0.1, 0.5, 0.5], 'Organ'],
    ] as const)('are those of the new sounds: %s', async (_, sound, knobs, name) => {
      const { session } = await openKit(sound, [...knobs]);
      expect(session.nameFor(3)).toBe(name);
      expect(session.isChanged).toBe(false);
    });

    it('go on from the new sound with Previous sound', async () => {
      const { deck, session } = await openKit(3, ORGAN_KNOBS);
      session.commands.previousSound();
      expect(session.nameFor(3)).toBe('Church organ');
      expect(deck.play).toHaveBeenCalledWith(
        expect.objectContaining({ kind: 'ready', knobs: ORGAN_KNOBS }),
      );
    });

    it('come back with Undo, also when another sound was picked in between', async () => {
      const { session, undo } = await openKit(3, ORGAN_KNOBS, [0.4, 0.5, 0.5, 0.5]);
      session.choose({ list: 'ready', at: 1 });
      expect(session.nameFor(3)).toBe('Church organ');
      undo();
      expect(session.nameFor(3)).toBe('Grand piano');
      expect(session.isChanged).toBe(true);
    });
  });

  it('stay when a knob is turned on a sound the deck began with', async () => {
    const { deck, session } = await begin();
    const all = await deck.everything();
    const withKnob = (value: number) =>
      all.parts.map((part, at) => (at === 1 ? { ...part, knobs: [value, 0.5, 0.5, 0.5] } : part));
    deck.open.mockResolvedValue({ ...all, parts: withKnob(0.9) });
    await session.open('song-1766000000');
    expect(session.padName(1)).toBe('Big kick');
    deck.tell('parts', withKnob(0.2));
    expect(session.padName(1)).toBe('Big kick');
    session.hitPad('finger', 1);
    expect(session.isChanged).toBe(true);
  });
});

describe('a new song', () => {
  it('keeps what is changed before all of it is there', async () => {
    const { deck, session } = await begin();
    let goOn: () => void = () => undefined;
    const late = new Promise<void>((resolve) => {
      goOn = resolve;
    });
    const all = await deck.everything();
    deck.everything.mockImplementationOnce(async () => {
      await late;
      return all;
    });
    const begins = session.tape.begin();
    await vi.advanceTimersByTimeAsync(0);
    expect(deck.everything).toHaveBeenCalledTimes(3);
    await session.tape.edit({ kind: 'bars', bars: 4 });
    goOn();
    await begins;
    expect(session.tape.song.bars).toBe(4);
  });
});
