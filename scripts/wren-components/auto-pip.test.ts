// Tests how Wren Components says that a page has a video being watched
// (extensions/wren-components/auto-pip/). They are here because that folder is
// bundled into the app whole.

import { expect, test } from "bun:test";

const folder = new URL("../../extensions/wren-components/", import.meta.url);
const script = await Bun.file(new URL("auto-pip/page.js", folder)).text();

const watched = {
  paused: false,
  ended: false,
  muted: false,
  volume: 1,
  loop: false,
  disablePictureInPicture: false,
  duration: 60,
  size: { width: 640, height: 360 },
  visible: true
};

type Report = { hidden: boolean; watched: boolean };

/** Runs the script in a page in view, in a window in use, where `videos` play. */
function page(...videos: Partial<typeof watched>[]) {
  const heard = new Map<string, () => void>();
  const listen = (name: string, listener: () => void) => heard.set(name, listener);
  const location = new URL("https://example.com/watch/1");
  const said: Report[] = [];
  let open = 0;
  let tick: (() => void) | undefined;
  let fromApp: ((message: unknown) => void) | undefined;
  const elements = videos.map((video) => {
    const element = { ...watched, ...video };
    return { ...element, getBoundingClientRect: () => element.size, checkVisibility: () => element.visible };
  });
  const document = {
    hidden: false,
    pictureInPictureElement: null as object | null,
    addEventListener: listen,
    querySelectorAll: () => elements
  };
  const connect = () => {
    open++;
    return {
      disconnect: () => open--,
      postMessage: (report: Report) => said.push(report),
      onMessage: { addListener: (listener: typeof fromApp) => (fromApp = listener) },
      onDisconnect: { addListener() {} }
    };
  };
  new Function("document", "location", "window", "chrome", "setInterval", "clearInterval", script)(
    document,
    location,
    { addEventListener: listen },
    { runtime: { connect } },
    (look: () => void) => ((tick = look), 1),
    () => (tick = undefined)
  );
  const fire = (name: string) => heard.get(name)?.();
  fire("playing");
  return {
    videos: elements,
    said,
    fire,
    open: () => open,
    repeats: () => tick !== undefined,
    tick: () => tick?.(),
    use: (windowInUse: boolean) => fromApp?.({ windowInUse }),
    go: (url: string) => (location.href = url),
    pip(inside: boolean) {
      document.pictureInPictureElement = inside ? {} : null;
      fire(inside ? "enterpictureinpicture" : "leavepictureinpicture");
    },
    pause() {
      for (const video of elements) video.paused = true;
      fire("pause");
    },
    show(shown: boolean) {
      document.hidden = !shown;
      fire("visibilitychange");
    }
  };
}

test("in a window in use, a page says how it is only as that changes", () => {
  const tab = page({});
  expect(tab.repeats()).toBe(false);
  tab.fire("volumechange");
  tab.show(false);
  tab.show(true);
  expect(tab.said).toEqual([
    { hidden: false, watched: true },
    { hidden: true, watched: true },
    { hidden: false, watched: true }
  ]);
  expect(tab.repeats()).toBe(false);
});

test("in a window not in use, a page in view goes on saying how it is", () => {
  const tab = page({});
  tab.use(false);
  expect(tab.said).toHaveLength(2);
  expect(tab.repeats()).toBe(true);
  tab.tick();
  expect(tab.said).toHaveLength(3);
  tab.show(false);
  expect(tab.repeats()).toBe(false);
  tab.show(true);
  expect(tab.repeats()).toBe(true);
  tab.use(true);
  expect(tab.said.at(-1)).toEqual({ hidden: false, watched: true });
  expect(tab.repeats()).toBe(false);
});

test("a page where nothing plays any more lets go of its port", () => {
  const inView = page({});
  inView.pause();
  expect(inView.open()).toBe(0);
  const hidden = page({});
  hidden.show(false);
  hidden.pause();
  expect(hidden.open()).toBe(0);
});

test("a video paused in Picture in Picture keeps the port until it is back", () => {
  const tab = page({});
  tab.show(false);
  tab.pip(true);
  tab.pause();
  expect(tab.open()).toBe(1);
  tab.show(true);
  tab.pip(false);
  expect(tab.open()).toBe(0);
});

test("in a window not in use, the port is kept for the next video, and nothing repeats meanwhile", () => {
  const tab = page({});
  tab.use(false);
  tab.pause();
  expect(tab.open()).toBe(1);
  expect(tab.repeats()).toBe(false);
  tab.use(true);
  expect(tab.open()).toBe(0);
});

test("a video that starts in a hidden page isn't watched", () => {
  const tab = page({ paused: true });
  tab.show(false);
  tab.videos[0].paused = false;
  tab.fire("playing");
  expect(tab.open()).toBe(0);
});

test("a live video counts, and one watched among others", () => {
  expect(page({ duration: Infinity }).said).toEqual([{ hidden: false, watched: true }]);
  expect(page({ muted: true }, {}).said).toEqual([{ hidden: false, watched: true }]);
});

test("a video that couldn't be watched opens no port", () => {
  expect(page().open()).toBe(0);
  for (const video of [
    { paused: true },
    { ended: true },
    { muted: true },
    { volume: 0 },
    { loop: true },
    { disablePictureInPicture: true },
    { duration: 14 },
    { duration: NaN }
  ])
    expect(page(video).open()).toBe(0);
});

test("a video too small or unseen isn't watched, until it is seen", () => {
  for (const video of [
    { size: { width: 199, height: 360 } },
    { size: { width: 640, height: 109 } },
    { visible: false }
  ])
    expect(page(video).said).toEqual([{ hidden: false, watched: false }]);
});

test("a site's ban on Picture in Picture is lifted on the pages allowed alone, each time", () => {
  const tab = page({ disablePictureInPicture: true });
  const [video] = tab.videos;
  for (const url of [
    "https://www.netflix.com/browse",
    "https://www.netflix.com/title/watch/1",
    "https://notnetflix.com/watch/1"
  ]) {
    tab.go(url);
    tab.fire("playing");
    expect(tab.open()).toBe(0);
    expect(video.disablePictureInPicture).toBe(true);
  }
  tab.go("https://www.netflix.com/watch/1");
  tab.fire("playing");
  expect(tab.open()).toBe(1);
  expect(video.disablePictureInPicture).toBe(false);
  video.disablePictureInPicture = true;
  tab.show(false);
  expect(video.disablePictureInPicture).toBe(false);
});

test("a page going for another is not one left, until it is back", () => {
  const tab = page({});
  tab.fire("pagehide");
  tab.show(false);
  expect(tab.open()).toBe(0);
  tab.fire("pageshow");
  tab.show(true);
  expect(tab.open()).toBe(1);
});

/** One end of a port, which hears what `hear` is given. */
function end(sender?: object) {
  const listeners: ((message: unknown) => void)[] = [];
  const gone: (() => void)[] = [];
  const said: unknown[] = [];
  let closed = false;
  return {
    name: "auto-pip",
    sender,
    said,
    isClosed: () => closed,
    hear: (message: unknown) => listeners.forEach((listener) => listener(message)),
    drop: () => gone.forEach((listener) => listener()),
    postMessage: (message: unknown) => said.push(message),
    disconnect: () => (closed = true),
    onMessage: { addListener: (listener: (message: unknown) => void) => listeners.push(listener) },
    onDisconnect: { addListener: (listener: () => void) => gone.push(listener) }
  };
}

test("the worker names the page's tab first, then passes on what each end says", async () => {
  const app = end();
  let connected: ((port: ReturnType<typeof end>) => void) | undefined;
  Object.assign(globalThis, {
    chrome: {
      runtime: {
        connectNative: () => app,
        onConnect: { addListener: (listener: typeof connected) => (connected = listener) }
      }
    }
  });
  await import(new URL("auto-pip/worker.js", folder).href);

  const tabless = end({});
  connected?.(tabless);
  expect(tabless.isClosed()).toBe(true);

  const page = end({ tab: { id: 9, windowId: 7, index: 2 } });
  connected?.(page);
  page.hear({ hidden: true, watched: true });
  app.hear({ windowInUse: false });
  expect(app.said).toEqual([{ watched: { browser: 7, index: 2 } }, { hidden: true, watched: true }]);
  expect(page.said).toEqual([{ windowInUse: false }]);
  page.drop();
  expect(app.isClosed()).toBe(true);
});
