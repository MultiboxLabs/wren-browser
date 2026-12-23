// Tests which videos Wren Components takes for watched as their page is
// hidden (extensions/wren-components/auto-pip/page.js). It is here because
// that folder is bundled into the app whole.

import { expect, test } from "bun:test";

const script = await Bun.file(new URL("../extensions/wren-components/auto-pip/page.js", import.meta.url)).text();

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

/** Runs the script in a page in view where `videos` play, with the port it opens. */
function page(...videos: Partial<typeof watched>[]) {
  const heard = new Map<string, () => void>();
  const listen = (name: string, listener: () => void) => heard.set(name, listener);
  let open = 0;
  const location = new URL("https://example.com/watch/1");
  let tick: (() => void) | undefined;
  const said: Report[] = [];
  const elements = videos.map((video) => {
    const { size, visible, ...rest } = { ...watched, ...video };
    return { ...rest, getBoundingClientRect: () => size, checkVisibility: () => visible };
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
  heard.get("playing")?.();
  return {
    videos: elements,
    go: (url: string) => (location.href = url),
    said,
    open: () => open,
    looks: () => tick !== undefined,
    tick: () => tick?.(),
    fire: (name: string) => heard.get(name)?.(),
    pip: (inside: boolean) => (document.pictureInPictureElement = inside ? {} : null),
    show(shown: boolean) {
      document.hidden = !shown;
      heard.get("visibilitychange")?.();
    }
  };
}

const portsOnceHidden = (...videos: Partial<typeof watched>[]) => {
  const tab = page(...videos);
  tab.show(false);
  return tab.open();
};

test("a page says how it is, at once as it is hidden and as it is shown", () => {
  const tab = page({});
  tab.tick();
  tab.show(false);
  tab.show(true);
  expect(tab.open()).toBe(1);
  expect(tab.said.map(({ hidden }) => hidden)).toEqual([false, true, false]);
});

test("the port closes once nothing plays, but not while the page is away or in Picture in Picture", () => {
  const tab = page({});
  tab.show(false);
  tab.videos[0].paused = true;
  tab.tick();
  expect(tab.said.at(-1)).toEqual({ hidden: true, watched: false });
  expect(tab.open()).toBe(1);
  tab.pip(true);
  tab.show(true);
  expect(tab.open()).toBe(1);
  tab.pip(false);
  tab.tick();
  expect(tab.open()).toBe(0);
  expect(tab.looks()).toBe(false);
});

test("a video that starts in a hidden page isn't watched", () => {
  const tab = page({ paused: true });
  tab.show(false);
  tab.videos[0].paused = false;
  tab.fire("playing");
  tab.tick();
  expect(tab.open()).toBe(0);
});

test("a live video counts, and one watched among others", () => {
  expect(portsOnceHidden({ duration: Infinity })).toBe(1);
  expect(portsOnceHidden({ muted: true }, {})).toBe(1);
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
    tab.tick();
    expect(tab.open()).toBe(0);
    expect(video.disablePictureInPicture).toBe(true);
  }
  tab.go("https://www.netflix.com/watch/1");
  tab.tick();
  expect(tab.open()).toBe(1);
  expect(video.disablePictureInPicture).toBe(false);
  video.disablePictureInPicture = true;
  tab.tick();
  expect(video.disablePictureInPicture).toBe(false);
});

test("a video nobody is watching doesn't count", () => {
  expect(portsOnceHidden()).toBe(0);
  for (const video of [
    { paused: true },
    { ended: true },
    { muted: true },
    { volume: 0 },
    { loop: true },
    { disablePictureInPicture: true },
    { duration: 14 },
    { duration: NaN },
    { size: { width: 199, height: 360 } },
    { size: { width: 640, height: 109 } },
    { visible: false }
  ])
    expect(portsOnceHidden(video)).toBe(0);
});

test("a page going for another is not one left, until it is back", () => {
  const tab = page({});
  tab.tick();
  tab.fire("pagehide");
  expect(tab.open()).toBe(0);
  tab.show(false);
  expect(tab.open()).toBe(0);
  tab.fire("pageshow");
  tab.show(true);
  expect(tab.open()).toBe(1);
});
