import { spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { vi } from 'vitest';
import type { Processes } from './processes';

/** What the only speaker and microphone are called. */
export const CARD = 'Pretend card';
const BYTES = 4;
/** How many pieces of sound are "now". Together they are about a third of a second. */
const NOW = 16;
const RATE = 48_000;
/** How much sound is kept to hear how high it is: half a second. */
const KEPT = (RATE / 2) * BYTES;

const valuesOf = (sound: Buffer) =>
  Array.from({ length: Math.floor(sound.length / BYTES) }, (_, at) =>
    sound.readFloatLE(at * BYTES),
  );

const loudest = (sound: Buffer) =>
  valuesOf(sound).reduce((most, value) => Math.max(most, Math.abs(value)), 0);

/** How often in a second the sound goes up through the middle. For a pure tone that is its pitch in Hz. */
const pitchOf = (sound: Buffer) => {
  const values = valuesOf(sound);
  const ups = values.filter((value, at) => value >= 0 && (values[at - 1] ?? 0) < 0).length;
  return (ups * RATE) / values.length;
};

/** How much sound is needed to tell two notes next to each other apart: a quarter of a second. */
const FOR_NOTES = (RATE / 4) * BYTES;
/** How strong a note is next to the strongest one, before it counts. */
const COUNTS = 0.25;
const FAINT = 0.002;

const strengthOf = (values: readonly number[], note: number) => {
  const turn = (2 * Math.PI * 440 * 2 ** ((note - 69) / 12)) / RATE;
  const fade = (2 * Math.PI) / values.length;
  const [across, up] = values.reduce<readonly [number, number]>(
    ([x, y], value, at) => {
      const part = value * (1 - Math.cos(fade * at));
      return [x + part * Math.cos(turn * at), y + part * Math.sin(turn * at)];
    },
    [0, 0],
  );
  return (2 * Math.hypot(across, up)) / values.length;
};

/** The notes that are heard, of those from `low` to `high`. Middle C is 60. */
const notesIn = (sound: Buffer, low: number, high: number) => {
  if (sound.length < FOR_NOTES) return [];
  const values = valuesOf(sound.subarray(-FOR_NOTES));
  const all = Array.from({ length: high - low + 1 }, (_, at) => ({
    note: low + at,
    strength: strengthOf(values, low + at),
  }));
  const most = Math.max(FAINT, ...all.map(({ strength }) => strength));
  return all.filter(({ strength }) => strength > most * COUNTS).map(({ note }) => note);
};

/**
 * A sound card that only exists here, and an ear that hears what is played on it. It is the only one
 * the app can find, so no real speaker or microphone is ever used.
 */
export const startSoundCard = async (processes: Processes, folder: string) => {
  const socket = join(folder, 'sound');
  const alsa = join(folder, 'alsa.conf');
  const settings = {
    XDG_RUNTIME_DIR: folder,
    PULSE_SERVER: `unix:${socket}`,
    ALSA_CONFIG_PATH: alsa,
  };
  const environment = { ...process.env, ...settings };
  writeFileSync(
    alsa,
    [
      '</usr/share/alsa/alsa.conf>',
      // With a name, so that it is in the list of speakers and microphones.
      `pcm.!default { type pulse hint { show on description "${CARD}" } }`,
      'ctl.!default { type pulse }\n',
    ].join('\n'),
  );
  const card = processes.start(
    'pulseaudio',
    [
      '-n',
      '--daemonize=no',
      '--exit-idle-time=-1',
      `--load=module-native-protocol-unix socket=${socket} auth-anonymous=1`,
      '--load=module-null-sink sink_name=out rate=48000',
    ],
    environment,
  );
  const ready = vi.waitFor(
    () => {
      // The error of execFileSync holds all settings of the computer, passwords too, and ends up in the log.
      const { status } = spawnSync('pactl', ['set-default-source', 'out.monitor'], {
        env: environment,
        stdio: 'ignore',
      });
      if (status !== 0) throw new Error('pactl does not reach the sound card');
    },
    { timeout: 10_000, interval: 100 },
  );
  await Promise.race([ready, card.failed]);

  const { output, failed } = processes.start(
    'parec',
    [
      '-d',
      'out.monitor',
      '--format=float32le',
      '--rate=48000',
      '--channels=1',
      '--latency-msec=20',
    ],
    environment,
  );
  let now: readonly number[] = [];
  let most = 0;
  let kept = Buffer.alloc(0);
  output.on('data', (sound: Buffer) => {
    const loudness = loudest(sound);
    now = [...now, loudness].slice(-NOW);
    most = Math.max(most, loudness);
    kept = Buffer.concat([kept, sound]).subarray(-KEPT);
  });
  await Promise.race([once(output, 'data'), failed]);
  return {
    settings,
    /** How loud it is, from 0 to 1. */
    ear: {
      now: () => Math.max(0, ...now),
      pitch: () => pitchOf(kept),
      notes: (low: number, high: number) => notesIn(kept, low, high),
      /** The loudest since `forget`. */
      most: () => most,
      forget: () => {
        most = 0;
        kept = Buffer.alloc(0);
      },
    },
  };
};
