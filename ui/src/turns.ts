/** Does one thing after the other. What comes while something is being done waits, and sees what it changed. */
export const createTurns = () => {
  let last: Promise<unknown> = Promise.resolve();
  return <Result>(act: () => Result | Promise<Result>): Promise<Result> => {
    const next = last.then(act);
    last = next.catch(() => null);
    return next;
  };
};

/** Answers can overtake each other on their way. Leaves out one that was asked for before what is there already. */
export const createInOrder = () => {
  let asked = 0;
  let there = 0;
  return async <Answer>(ask: () => Promise<Answer>, use: (answer: Answer) => void) => {
    asked += 1;
    const mine = asked;
    const answer = await ask();
    if (mine < there) return;
    there = mine;
    use(answer);
  };
};

/** Tells an answer that comes late from the one that is wanted now. */
export const createNewest = () => {
  let last: unknown;
  /** Begins something new. What it gives back says whether nothing newer has begun since. */
  return () => {
    const mine = {};
    last = mine;
    return () => last === mine;
  };
};
