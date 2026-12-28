import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import type { Settings, SettingsChange } from "@/ipc";
import { DEFAULT_SETTINGS, settingsStore } from "./settings";

const settled = () => new Promise((resolve) => setTimeout(resolve));
const saved: Settings = { ...DEFAULT_SETTINGS, windowRadiusOffset: 4 };

let logged: ReturnType<typeof spyOn>;
beforeEach(() => {
  logged = spyOn(console, "error").mockImplementation(() => {});
});
afterEach(() => logged.mockRestore());

/** An app that keeps `saved`, whose answers to changes come as `answers` are called. */
function appOf(get: () => Promise<Settings> = async () => saved) {
  const answers: ((given: Settings | Error) => void)[] = [];
  let say = (_: Settings) => {};
  const calls = {
    get: mock(get),
    onChanged: (listener: (values: Settings) => void) => {
      say = listener;
      return () => {};
    },
    update: (_: SettingsChange) =>
      new Promise<Settings>((resolve, reject) =>
        answers.push((given) => (given instanceof Error ? reject(given) : resolve(given)))
      )
  };
  return { calls, answers, say: (values: Settings) => say(values) };
}

const offsetOf = (store: ReturnType<typeof settingsStore>) => store.get().values.windowRadiusOffset;

describe("settingsStore", () => {
  test("has the defaults while it waits, and then what is saved", async () => {
    const store = settingsStore(true, appOf().calls);
    store.subscribe(() => {});
    expect(store.get()).toEqual({ values: DEFAULT_SETTINGS, status: "loading" });
    await settled();
    expect(store.get()).toEqual({ values: saved, status: "read" });
  });

  test("says so when they can't be read, apart from not yet, and keeps the defaults", async () => {
    const store = settingsStore(true, appOf(() => Promise.reject(new Error("no"))).calls);
    store.subscribe(() => {});
    await settled();
    expect(store.get()).toEqual({ values: DEFAULT_SETTINGS, status: "failed" });
  });

  test("keeps a newer change over the answer to an older one, and over the app's word of it", async () => {
    const app = appOf();
    const store = settingsStore(true, app.calls);
    store.subscribe(() => {});
    await settled();
    store.update({ windowRadiusOffset: 5 });
    store.update({ windowRadiusOffset: 6 });
    app.say({ ...saved, windowRadiusOffset: 5 });
    expect(offsetOf(store)).toBe(6);
    app.answers[0]({ ...saved, windowRadiusOffset: 5 });
    await settled();
    expect(offsetOf(store)).toBe(6);
    app.answers[1]({ ...saved, windowRadiusOffset: 6 });
    await settled();
    app.say({ ...saved, windowRadiusOffset: 1 });
    expect(offsetOf(store)).toBe(1);
  });

  test("shows what is saved again when a change can't be kept", async () => {
    const app = appOf();
    const store = settingsStore(true, app.calls);
    store.subscribe(() => {});
    await settled();
    store.update({ windowRadiusOffset: 9 });
    expect(offsetOf(store)).toBe(9);
    app.answers[0](new Error("no"));
    await settled();
    expect(offsetOf(store)).toBe(4);
    expect(app.calls.get).toHaveBeenCalledTimes(2);
  });

  test("keeps changes itself with no app", () => {
    const store = settingsStore(false);
    store.update({ matchPageColour: false });
    expect(store.get()).toEqual({ values: { ...DEFAULT_SETTINGS, matchPageColour: false }, status: "read" });
  });
});
