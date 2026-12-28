import type { Deck } from './deck';
import type { Dressed } from './types/Dressed';
import type { Stage } from './types/Stage';

type Around = {
  readonly deck: Pick<Deck, 'playLive' | 'endLive' | 'lock' | 'panic'>;
  readonly say: (message: string) => void;
  readonly wear: (dressed: Dressed) => void;
};

/** What makes it safe to play for others. The deck does it, and here is what the screen shows of it. */
export const createStage = ({ deck, say, wear }: Around) => {
  let stage = $state.raw<Stage>({ isLive: false, isLocked: false });
  /** What somebody wants to end and has not confirmed yet. */
  let ending = $state<'live' | 'lock' | null>(null);

  const change = (next: Partial<Stage>) => {
    stage = { ...stage, ...next };
    ending = null;
  };
  const trying = async (failed: string, act: () => Promise<unknown>) => {
    try {
      await act();
    } catch (problem) {
      ending = null;
      say(`${failed}: ${String(problem)}`);
    }
  };

  return {
    get isLive() {
      return stage.isLive;
    },
    get isLocked() {
      return stage.isLocked;
    },
    /** What is on, in words. Nothing when neither is. */
    get text() {
      if (stage.isLive) return stage.isLocked ? 'Live and locked' : 'Live';
      return stage.isLocked ? 'Locked' : '';
    },
    /** A message as it stands behind that, without saying it a second time. */
    after: (message: string) => {
      const rest = stage.isLive ? message.replace(/^You play live\. /, '') : message;
      return stage.isLocked
        ? rest.replace(/^Locked\. /, '').replace('it is locked. Turn', 'turn')
        : rest;
    },
    get ending() {
      return ending;
    },
    show: change,
    playLive: () =>
      trying('Not live', async () => {
        await deck.playLive();
        change({ isLive: true });
        say('You play live. Nothing you change is saved');
      }),
    /** Whether to end it is asked at another place on the screen, so that no single touch does it. */
    askToEnd: (what: 'live' | 'lock') => {
      ending = what;
    },
    stay: () => {
      ending = null;
    },
    endLive: (keeps: boolean) =>
      trying('Still live', async () => {
        wear(await deck.endLive(keeps));
        change({ isLive: false });
        say(keeps ? 'The changes are saved' : 'It is the saved song again');
      }),
    lock: () =>
      trying('Not locked', async () => {
        await deck.lock(true);
        change({ isLocked: true });
        say('Locked. You can play, and nothing can be lost');
      }),
    unlock: () =>
      trying('Still locked', async () => {
        await deck.lock(false);
        change({ isLocked: false });
        say('The lock is off');
      }),
    panic: () => {
      deck.panic();
      say('Quiet. The beat goes on');
    },
  };
};
