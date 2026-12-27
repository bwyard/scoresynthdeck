/** Does one thing after the other. What comes while something is being done waits, and sees what it changed. */
export const createTurns = () => {
  let last: Promise<unknown> = Promise.resolve();
  return <Result>(act: () => Result | Promise<Result>): Promise<Result> => {
    const next = last.then(act);
    last = next.catch(() => null);
    return next;
  };
};
