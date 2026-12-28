import { type Command, isCommand } from './commands';

/** The buttons whose job can be chosen, and what they do at first. The octave buttons work inside the panel. */
const FIRST = {
  play: 'play',
  record: 'record',
  click: 'click',
  undo: 'undo',
  sounds: 'sounds',
} as const satisfies Record<string, Command>;

export type Button = keyof typeof FIRST;
type Jobs = Readonly<Record<Button, Command>>;
export type Store = Pick<Storage, 'getItem' | 'setItem'>;

const KEY = 'buttons';
const isButton = (name: string): name is Button => Object.hasOwn(FIRST, name);
export const BUTTONS: readonly Button[] = Object.keys(FIRST).filter(isButton);

/** The jobs that were kept, without anything that is unknown or damaged. */
const read = (text: string | null): Jobs => {
  try {
    const kept: unknown = JSON.parse(text ?? '{}');
    const good = Object.entries(kept ?? {}).filter(
      ([button, job]) => isButton(button) && typeof job === 'string' && isCommand(job),
    );
    return { ...FIRST, ...Object.fromEntries(good) };
  } catch {
    return FIRST;
  }
};

/** What every button of the deck does. It is kept in `store` for the next time. The deck is told too, because
 * Stop and Panic have to work while the window hangs. */
export const createButtons = (store: Store, tell: (jobs: Jobs) => void = () => undefined) => {
  let jobs = $state.raw<Jobs>(read(store.getItem(KEY)));
  const change = (next: Jobs) => {
    jobs = next;
    store.setItem(KEY, JSON.stringify(jobs));
    tell(jobs);
  };
  return {
    jobOf: (button: string) => (isButton(button) ? jobs[button] : undefined),
    choose: (button: Button, job: Command) => {
      change({ ...jobs, [button]: job });
    },
    reset: () => {
      change(FIRST);
    },
    tellAgain: () => {
      tell(jobs);
    },
  };
};
