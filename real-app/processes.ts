import { type ChildProcess, spawn } from 'node:child_process';
import { once } from 'node:events';

type Environment = Readonly<Record<string, string | undefined>>;

/** How much of what a program complained about is shown when it stops. */
const COMPLAINTS = 600;
/** How long a program may take to stop, before it is made to. */
const PATIENCE = 5_000;

const stop = async (one: ChildProcess) => {
  if (one.pid === undefined || one.exitCode !== null || one.signalCode !== null) return;
  const gone = once(one, 'exit');
  one.kill();
  const last = setTimeout(() => one.kill('SIGKILL'), PATIENCE);
  await gone;
  clearTimeout(last);
};

/** Starts other programs, and stops all of them at the end. */
export const createProcesses = () => {
  let running: readonly ChildProcess[] = [];

  return {
    start: (command: string, args: readonly string[], environment: Environment = process.env) => {
      const started = spawn(command, args, {
        env: environment,
        stdio: ['ignore', 'pipe', 'pipe'],
      });
      running = [started, ...running];
      let complaints = '';
      started.stderr.on('data', (more: Buffer) => {
        complaints = `${complaints}${more.toString()}`.slice(-COMPLAINTS);
      });
      const failed = new Promise<never>((_, reject) => {
        started.once('error', (error) => {
          reject(new Error(`${command} can not be started: ${error.message}`));
        });
        started.once('close', () => {
          reject(new Error(`${command} stopped by itself: ${complaints}`));
        });
      });
      // Only whoever waits for the program has to know.
      failed.catch(() => undefined);
      return { output: started.stdout, failed, complaints: () => complaints };
    },
    stopAll: async () => {
      await Promise.all(running.map(stop));
      running = [];
    },
  };
};

export type Processes = ReturnType<typeof createProcesses>;
