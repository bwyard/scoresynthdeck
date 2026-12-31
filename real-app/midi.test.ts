import { spawn } from 'node:child_process';
import { closeSync, openSync, readdirSync, writeSync } from 'node:fs';
import { setTimeout as wait } from 'node:timers/promises';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { type App, createApp } from './app';
import { hear, hearNothing } from './checks';

/**
 * Two MIDI devices that only exist in Linux: `modprobe snd-virmidi midi_devs=2`. What the app sends to one of
 * them can be read from its file, and what is written there comes to the app.
 */
const isAskedFor = Boolean(process.env.VIRTUAL_MIDI);
const devices = isAskedFor
  ? readdirSync('/dev/snd').filter((name) => /^midiC\d+D\d+$/.test(name))
  : [];
const nameOf = (device = '') => `Virtual Raw MIDI ${device.replace(/^midiC(\d+)D(\d+)$/, '$1-$2')}`;
const [drums, clock] = devices;

const TICK = 0xf8;
const START = 0xfa;
const STOP = 0xfc;
const SHARED = '.device [aria-label="Shared beat"] p';

const real = createApp({ width: 1280, height: 900 });
let app: App;

/** Everything that comes out of a device, and when. */
const listenTo = (device: string) => {
  const line = spawn('cat', [`/dev/snd/${device}`]);
  let heard: readonly { byte: number; at: number }[] = [];
  line.stdout.on('data', (bytes: Buffer) => {
    const at = performance.now();
    heard = [...heard, ...[...bytes].map((byte) => ({ byte, at }))];
  });
  return {
    bytes: () => heard.map(({ byte }) => byte),
    /** The time between ticks in ms, on average. */
    pace: () => {
      const ticks = heard.filter(({ byte }) => byte === TICK);
      return ((ticks.at(-1)?.at ?? 0) - (ticks[0]?.at ?? 0)) / (ticks.length - 1);
    },
    forget: () => {
      heard = [];
    },
    end: () => line.kill(),
  };
};

/** Another device that plays: a start and then ticks, as evenly as a busy computer can. */
const play = (device: string, bpm: number) => {
  const line = openSync(`/dev/snd/${device}`, 'w');
  const send = (...bytes: number[]) => writeSync(line, Uint8Array.from(bytes));
  const step = 60_000 / bpm / 24;
  const quiet = new AbortController();
  send(START);
  const begun = performance.now();
  const going = (async () => {
    for (let tick = 0; !quiet.signal.aborted; tick += 1) {
      await wait(Math.max(0, begun + tick * step - performance.now()));
      send(TICK);
    }
  })();
  const beQuiet = async () => {
    quiet.abort();
    await going;
  };
  return {
    beQuiet,
    stop: async () => {
      await beQuiet();
      send(STOP);
      closeSync(line);
    },
  };
};

const openMidi = async () => {
  await app.pressOnScreen('Main');
  await app.pressOnScreen('Menu');
  await app.pressOnScreen('Settings');
  await app.pressOnScreen('MIDI knobs and pedals');
};
const says = async (words: string) => {
  await expect.poll(() => app.text(SHARED)).toContain(words);
};

describe.skipIf(!isAskedFor)('the beat in a real MIDI cable', () => {
  beforeAll(async () => {
    app = await real.open();
  });
  afterAll(() => real.close(app));

  it('goes to the device that was picked, from the first beat to Stop', async () => {
    const heard = listenTo(drums ?? '');
    await openMidi();
    await says('keeps time by itself');
    await app.pressOnScreen('This deck leads');
    await says('Pick the device');
    await app.set('Tempo', '120');
    await app.setOnScreen('Device that follows', nameOf(drums));
    await says(`Leads ${nameOf(drums)}`);
    expect(await app.textThatDoesNotFit()).toEqual([]);
    await wait(500);
    expect(heard.bytes()).toEqual([]);
    await hear(app, () => app.press('Play'));
    await wait(5000);
    expect(heard.bytes().slice(0, 3)).toEqual([START, TICK, TICK]);
    expect(heard.pace()).toBeCloseTo(60_000 / 120 / 24, 1);
    heard.forget();
    await app.set('Tempo', '100');
    await wait(3000);
    expect(heard.pace()).toBeGreaterThan(60_000 / 100 / 24 - 0.5);
    expect(new Set(heard.bytes())).toEqual(new Set([TICK]));
    await app.press('Stop');
    await expect.poll(() => heard.bytes().at(-1)).toBe(STOP);
    heard.forget();
    await wait(300);
    expect(heard.bytes()).toEqual([]);
    await app.pressOnScreen('Off');
    await hear(app, () => app.press('Play'));
    await wait(500);
    await app.press('Stop');
    expect(heard.bytes()).toEqual([]);
    heard.end();
    await hearNothing(app);
  });

  it('comes from another device, which plays and stops the deck', async () => {
    await openMidi();
    await app.pressOnScreen('This deck follows');
    await says('Waiting');
    let other = play(clock ?? '', 132);
    await hear(app);
    await says(`Follows ${nameOf(clock)}`);
    await wait(2500);
    await says('at tempo 132');
    expect(await app.textThatDoesNotFit()).toEqual([]);
    await other.stop();
    await hearNothing(app);
    await says('Waiting');

    other = play(clock ?? '', 96);
    await wait(3000);
    await says('at tempo 96');
    await other.beQuiet();
    await says('The clock is lost');
    // The song goes on.
    await hear(app);
    await app.press('Stop');
    await hearNothing(app);
    await says('Waiting');
    await app.pressOnScreen('Off');
  });
});
