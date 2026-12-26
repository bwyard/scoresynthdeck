import { execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { vi } from 'vitest';
import type { Processes } from './processes';

const BYTES = 4;
/** How many pieces of sound are "now". Together they are about a third of a second. */
const NOW = 16;

const loudest = (sound: Buffer) =>
  Array.from({ length: Math.floor(sound.length / BYTES) }, (_, at) =>
    Math.abs(sound.readFloatLE(at * BYTES)),
  ).reduce((most, value) => Math.max(most, value), 0);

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
    '</usr/share/alsa/alsa.conf>\npcm.!default { type pulse }\nctl.!default { type pulse }\n',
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
    () =>
      execFileSync('pactl', ['set-default-source', 'out.monitor'], {
        env: environment,
        stdio: 'pipe',
      }),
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
  output.on('data', (sound: Buffer) => {
    const loudness = loudest(sound);
    now = [...now, loudness].slice(-NOW);
    most = Math.max(most, loudness);
  });
  await Promise.race([once(output, 'data'), failed]);
  return {
    settings,
    /** How loud it is, from 0 to 1. */
    ear: {
      now: () => Math.max(0, ...now),
      /** The loudest since `forget`. */
      most: () => most,
      forget: () => {
        most = 0;
      },
    },
  };
};
