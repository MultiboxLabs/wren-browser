import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { appList } from "./app-list";

type Item = { id: number; name: string; theme?: { hue: number } };

const settled = () => new Promise((resolve) => setTimeout(resolve));

let logged: ReturnType<typeof spyOn>;
beforeEach(() => {
  logged = spyOn(console, "error").mockImplementation(() => {});
});
afterEach(() => logged.mockRestore());

/** A list read from `read`, with what tells it that it changed. */
function listOf(read: () => Promise<Item[]>) {
  let tell = () => {};
  const ask = mock(read);
  const store = appList<Item>(ask, (listener) => ((tell = listener), () => {}), true);
  return { store, ask, changed: () => tell() };
}

describe("appList", () => {
  test("is read once for all that reads it, and again as it changes", async () => {
    const { store, ask, changed } = listOf(async () => [{ id: 1, name: "a" }]);
    expect(store.get()).toEqual({ list: null, failed: false });
    store.subscribe(() => {});
    store.subscribe(() => {});
    await settled();
    expect(store.get().list).toEqual([{ id: 1, name: "a" }]);
    expect(ask).toHaveBeenCalledTimes(1);
    changed();
    await settled();
    expect(ask).toHaveBeenCalledTimes(2);
  });

  test("stays the same object while it says the same, and so does each item that does", async () => {
    let name = "b";
    const { store, changed } = listOf(async () => [
      { id: 1, name: "a", theme: { hue: 1 } },
      { id: 2, name }
    ]);
    store.subscribe(() => {});
    await settled();
    const first = store.get().list!;
    const listener = mock();
    store.subscribe(listener);
    changed();
    await settled();
    expect(store.get().list).toBe(first);
    expect(listener).not.toHaveBeenCalled();
    name = "c";
    changed();
    await settled();
    expect(store.get().list![0]).toBe(first[0]);
    expect(store.get().list![1]).toEqual({ id: 2, name: "c" });
  });

  test("keeps the last list when a later reading fails, and says that it did", async () => {
    let fails = false;
    const { store } = listOf(() => (fails ? Promise.reject(new Error("no")) : Promise.resolve([{ id: 1, name: "a" }])));
    store.subscribe(() => {});
    await settled();
    fails = true;
    await store.reload();
    expect(store.get()).toEqual({ list: [{ id: 1, name: "a" }], failed: true });
    fails = false;
    await store.reload();
    expect(store.get().failed).toBe(false);
  });

  test("goes by the last reading asked for, whichever comes first", async () => {
    const readings = [Promise.withResolvers<Item[]>(), Promise.withResolvers<Item[]>()];
    let next = 0;
    const { store, changed } = listOf(() => readings[next++].promise);
    store.subscribe(() => {});
    changed();
    readings[1].resolve([{ id: 1, name: "new" }]);
    await settled();
    readings[0].resolve([{ id: 1, name: "old" }]);
    await settled();
    expect(store.get().list).toEqual([{ id: 1, name: "new" }]);
  });

  test("is empty, and asks nothing, with no app", () => {
    const ask = mock(async (): Promise<Item[]> => []);
    const store = appList<Item>(ask, () => () => {}, false);
    store.subscribe(() => {});
    expect(store.get()).toEqual({ list: [], failed: false });
    expect(ask).not.toHaveBeenCalled();
  });
});
