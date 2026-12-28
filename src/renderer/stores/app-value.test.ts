import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { appValue, kept } from "./app-value";

const settled = () => new Promise((resolve) => setTimeout(resolve));

let logged: ReturnType<typeof spyOn>;
beforeEach(() => {
  logged = spyOn(console, "error").mockImplementation(() => {});
});
afterEach(() => logged.mockRestore());

/** An app that answers `answer` once let, and says what `say` is given. */
function appOf(answer: () => number) {
  const listeners = new Set<(value: number) => void>();
  const gate = Promise.withResolvers<void>();
  return {
    ask: mock(() => gate.promise.then(answer)),
    listen: mock((listener: (value: number) => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    }),
    say: (value: number) => listeners.forEach((listener) => listener(value)),
    let: async () => {
      gate.resolve();
      await settled();
    }
  };
}

describe("kept", () => {
  test("tells what reads it of a new value, and nobody of an equal one", () => {
    const value = kept([1], (was, next) => was[0] === next[0]);
    const first = value.get();
    const listener = mock();
    const stop = value.subscribe(listener);
    value.set([1]);
    expect(listener).not.toHaveBeenCalled();
    expect(value.get()).toBe(first);
    value.set([2]);
    expect(listener).toHaveBeenCalledTimes(1);
    stop();
    value.set([3]);
    expect(listener).toHaveBeenCalledTimes(1);
  });
});

describe("appValue", () => {
  test("asks once for all that reads it, as the first does, and goes on after the last", async () => {
    const app = appOf(() => 7);
    const value = appValue({ ...app, initial: 0 }, true);
    expect(app.ask).not.toHaveBeenCalled();
    const stops = [value.subscribe(() => {}), value.subscribe(() => {})];
    await app.let();
    expect(value.get()).toBe(7);
    stops.forEach((stop) => stop());
    app.say(8);
    expect(value.get()).toBe(8);
    value.subscribe(() => {});
    expect(app.ask).toHaveBeenCalledTimes(1);
    expect(app.listen).toHaveBeenCalledTimes(1);
  });

  test("keeps a message heard before the answer", async () => {
    const app = appOf(() => 7);
    const value = appValue({ ...app, initial: 0 }, true);
    value.start();
    app.say(8);
    await app.let();
    expect(value.get()).toBe(8);
  });

  test("stays as it was when the app can't answer, which is logged", async () => {
    const app = appOf(() => {
      throw new Error("no");
    });
    const value = appValue({ ...app, initial: 0 }, true);
    value.start();
    await app.let();
    expect(value.get()).toBe(0);
    expect(logged).toHaveBeenCalledTimes(1);
  });

  test("asks nothing with no app", async () => {
    const app = appOf(() => 7);
    const value = appValue({ ...app, initial: 0 }, false);
    value.subscribe(() => {});
    await app.let();
    expect(app.ask).not.toHaveBeenCalled();
    expect(value.get()).toBe(0);
  });
});
