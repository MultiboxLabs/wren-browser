/**
 * A queue of things to do one at a time, in the order they are asked for.
 * What it answers does `doing` once those before it have ended, well or not.
 */
export function oneAtATime() {
  let last: Promise<unknown> = Promise.resolve();
  return <T>(doing: () => Promise<T>): Promise<T> => {
    const turn = last.then(doing);
    last = turn.catch(() => {});
    return turn;
  };
}
