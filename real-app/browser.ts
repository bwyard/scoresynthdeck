import { once } from 'node:events';
import { createServer } from 'node:net';
import { vi } from 'vitest';
import type { Processes } from './processes';

const LONGEST = 20_000;

type Move = Readonly<Record<string, unknown> & { type: string }>;
type Reply = { value: unknown };
type Spot = Readonly<{ x: number; y: number }>;
export type Asked = Readonly<{ found: unknown } | { problem: string }>;

const DOWN: Move = { type: 'pointerDown', button: 0 };
const UP: Move = { type: 'pointerUp', button: 0 };
const moveTo = ({ x, y }: Spot): Move => ({
  type: 'pointerMove',
  duration: 0,
  x: Math.round(x),
  y: Math.round(y),
});

const freePort = async () => {
  const server = createServer().listen(0, '127.0.0.1');
  await once(server, 'listening');
  const address = server.address();
  server.close();
  if (!address || typeof address === 'string') throw new Error('no free port');
  return String(address.port);
};

const createCall =
  (port: string) =>
  async (method: string, path: string, body?: unknown): Promise<unknown> => {
    const answer = await fetch(`http://127.0.0.1:${port}${path}`, {
      method,
      headers: { 'content-type': 'application/json' },
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
      signal: AbortSignal.timeout(LONGEST),
    });
    const { value } = (await answer.json()) as Reply;
    if (!answer.ok) throw new Error(`${method} ${path}: ${JSON.stringify(value)}`);
    return value;
  };

/** Opens the app with tauri-driver, which presses and reads what is in its window. */
export const openBrowser = async (
  processes: Processes,
  application: string,
  environment: NodeJS.ProcessEnv,
) => {
  const [port, nativePort] = [await freePort(), await freePort()];
  const driver = processes.start(
    'tauri-driver',
    ['--port', port, '--native-port', nativePort],
    environment,
  );
  const call = createCall(port);
  const ready = vi.waitFor(() => call('GET', '/status'), { timeout: 10_000, interval: 100 });
  await Promise.race([ready, driver.failed]);
  const made = await call('POST', '/session', {
    capabilities: { alwaysMatch: { 'tauri:options': { application } } },
  });
  const session = `/session/${(made as { sessionId: string }).sessionId}`;
  const act = (type: 'pointer' | 'key', actions: readonly Move[]) =>
    call('POST', `${session}/actions`, { actions: [{ type, id: type, actions }] });

  return {
    /** The last things that the app and its driver complained about. */
    complaints: driver.complaints,
    /** Does something inside the window. It can only use what it is given. */
    run: async <Given extends readonly unknown[], Found>(
      what: (...given: Given) => Found,
      ...given: Given
    ) =>
      (await call('POST', `${session}/execute/sync`, {
        script: `return (${what.toString()})(...arguments)`,
        args: given,
      })) as Found,
    /** The same for something that takes a while. It says when it is done, and what came of it or went wrong. */
    ask: async <Given extends readonly unknown[]>(
      what: (done: (reply: Asked) => void, ...given: Given) => void,
      ...given: Given
    ) => {
      const reply = (await call('POST', `${session}/execute/async`, {
        script: `const all = [...arguments]; const done = all.pop(); (${what.toString()})(done, ...all)`,
        args: given,
      })) as Asked;
      if ('problem' in reply) throw new Error(reply.problem);
      return reply.found;
    },
    clickAt: (spot: Spot, hold: number) =>
      act('pointer', [moveTo(spot), DOWN, { type: 'pause', duration: hold }, UP]),
    holdAt: (spot: Spot) => act('pointer', [moveTo(spot), DOWN]),
    slideTo: (spot: Spot) => act('pointer', [moveTo(spot)]),
    letGo: () => act('pointer', [UP]),
    resize: (width: number, height: number) =>
      call('POST', `${session}/window/rect`, { width, height }),
    close: () => call('DELETE', session),
  };
};
