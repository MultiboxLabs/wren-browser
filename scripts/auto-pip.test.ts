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

/** Runs the script in a page with `videos`, and counts the ports it has open. */
function page(...videos: Partial<typeof watched>[]) {
  const heard = new Map<string, () => void>();
  const listen = (name: string, listener: () => void) => heard.set(name, listener);
  let open = 0;
  const document = {
    hidden: false,
    addEventListener: listen,
    querySelectorAll: () =>
      videos.map((video) => {
        const { size, visible, ...rest } = { ...watched, ...video };
        return { ...rest, getBoundingClientRect: () => size, checkVisibility: () => visible };
      })
  };
  const connect = () => {
    open++;
    return { disconnect: () => open--, onDisconnect: { addListener() {} } };
  };
  new Function("document", "window", "chrome", script)(
    document,
    { addEventListener: listen },
    { runtime: { connect } }
  );
  return {
    open: () => open,
    fire: (name: string) => heard.get(name)?.(),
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

test("a port is open while a page with a watched video is hidden", () => {
  const tab = page({});
  expect(tab.open()).toBe(0);
  tab.show(false);
  expect(tab.open()).toBe(1);
  tab.show(true);
  expect(tab.open()).toBe(0);
});

test("a live video counts, and one watched among others", () => {
  expect(portsOnceHidden({ duration: Infinity })).toBe(1);
  expect(portsOnceHidden({ muted: true }, {})).toBe(1);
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
  tab.fire("pagehide");
  tab.show(false);
  expect(tab.open()).toBe(0);
  tab.show(true);
  tab.fire("pageshow");
  tab.show(false);
  expect(tab.open()).toBe(1);
});
