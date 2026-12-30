// Sees into the pages of a shot's app by its DevTools port (src/main/testing/mod.rs):
// waits until a tab's page has loaded what it shows, and tells Wren's own page
// so. The interface knows only when a page's load event came, not whether its
// fonts and late images have.

import { PLAYED_EVENT, samePage, SETTLED_EVENT, type Site } from "../../src/renderer/e2e/shots/catalog";

type Target = { type: string; url: string; webSocketDebuggerUrl: string };

/** Everything the port offers to look into. */
async function targets(port: number): Promise<Target[]> {
  return (await fetch(`http://127.0.0.1:${port}/json/list`)).json() as Promise<Target[]>;
}

/** Runs `script` in a target's page, waits for what it promises, and answers it. */
async function evaluate<T>(target: Target, script: string): Promise<T> {
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = () => reject(new Error(`DevTools did not open ${target.url}.`));
  });
  try {
    return await new Promise<T>((resolve, reject) => {
      socket.onmessage = (message) => {
        const { id, result, error } = JSON.parse(String(message.data));
        if (id !== 1) return;
        if (error) reject(new Error(error.message));
        else if (result.exceptionDetails)
          reject(new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text));
        else resolve(result.result.value);
      };
      socket.onclose = () => reject(new Error(`${target.url} closed.`));
      const params = { expression: script, awaitPromise: true, returnByValue: true, userGesture: true };
      socket.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params }));
    });
  } finally {
    socket.onclose = null;
    socket.close();
  }
}

/** What DevTools says of a page that is going to another document. */
const NAVIGATING = /context was destroyed|default execution context|navigated or closed/;

/** Evaluates `script`, again if the page goes to another document meanwhile, as one just opened can. */
async function whileThere(target: Target, script: string): Promise<void> {
  for (let tries = 0; ; tries++) {
    try {
      return await evaluate(target, script);
    } catch (error) {
      if (tries === 10 || !NAVIGATING.test(String(error))) throw error;
      await Bun.sleep(500);
    }
  }
}

// Runs in a site's page, so it is written out whole and takes only its
// argument: presses what is to be dismissed, from now on, scrolls, then waits
// for the fonts and for every image in view.
async function rest({ scroll = 0, dismiss = [] }: { scroll?: number; dismiss?: string[] }) {
  const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
  if (document.readyState !== "complete")
    await Promise.race([new Promise((resolve) => addEventListener("load", resolve, { once: true })), sleep(8_000)]);
  const pressed = new Set<Element>();
  const labels = dismiss.map((label) => label.toLowerCase());
  const press = () => {
    for (const button of document.querySelectorAll<HTMLElement>("button, a, [role=button]")) {
      const says = [button.innerText, button.getAttribute("aria-label")].map(
        (text) => text?.trim().toLowerCase() ?? ""
      );
      if (pressed.has(button) || !labels.some((label) => says.includes(label)) || !button.checkVisibility()) continue;
      button.click();
      pressed.add(button);
    }
    // What closes can leave a link focused, whose address would then show over the page.
    if (pressed.size > 0 && document.activeElement instanceof HTMLElement) document.activeElement.blur();
  };
  // Most come a moment after the page, and some as late as the picture.
  if (labels.length > 0) setInterval(press, 250);
  for (let tries = 0; labels.length > 0 && pressed.size === 0 && tries < 20; tries++) await sleep(250);
  scrollTo({ top: scroll, behavior: "instant" });
  await sleep(1000);
  await document.fonts.ready;
  const inView = [...document.images].filter((image) => {
    const box = image.getBoundingClientRect();
    return box.width > 0 && box.bottom > 0 && box.top < innerHeight;
  });
  // One that fails is asked for again, as a busy site turns some away.
  const load = async (image: HTMLImageElement) => {
    for (let tries = 0; ; tries++) {
      const come = await image.decode().then(
        () => true,
        () => false
      );
      if (come || !image.currentSrc || !image.isConnected) return;
      if (tries === 3) throw new Error(`An image did not load: ${image.currentSrc}`);
      await sleep(500 * (tries + 1));
      image.src = image.currentSrc;
    }
  };
  await Promise.race([Promise.all(inView.map(load)), sleep(15_000)]);
}

/** Finds the DevTools page target for `url`, or throws with the targets available. */
async function findTarget(port: number, url: string): Promise<Target> {
  const all = await targets(port);
  const target = all.find(({ type, url: pageUrl }) => type === "page" && samePage(pageUrl, url));
  if (!target)
    throw new Error(`DevTools has no page on ${url}. It has:\n${all.map(({ url: u }) => `  ${u}`).join("\n")}`);
  return target;
}

/** Has each page of `sites` load all it shows, then tells Wren's page. */
export async function settle(port: number, sites: Site[]) {
  await Promise.all(
    sites.map(async (site) => {
      const target = await findTarget(port, site.url);
      await whileThere(target, `(${rest})(${JSON.stringify({ scroll: site.scroll, dismiss: site.dismiss })})`);
    })
  );
  await tell(port, SETTLED_EVENT);
}

// Runs in a YouTube cookie consent page: submits "Reject all" to redirect back
// to the requested video or track.
function rejectConsent() {
  const button = [...document.querySelectorAll<HTMLElement>("button, input[type=submit]")].find((el) => {
    const label = el instanceof HTMLInputElement ? el.value : el.innerText;
    return label?.trim().toLowerCase() === "reject all";
  });
  button?.click();
}

// Runs in a media tab's page with a user gesture: starts playback, seeks part
// way through so the progress bar shows, and fills in MediaSession metadata
// from the page when the site doesn't set artwork itself (such as Bandcamp).
async function startPlayback() {
  const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
  if (document.readyState !== "complete")
    await Promise.race([new Promise((resolve) => addEventListener("load", resolve, { once: true })), sleep(8_000)]);
  // Dismiss YouTube's in-page cookie consent dialog if shown.
  for (const button of document.querySelectorAll<HTMLElement>("button")) {
    if (button.innerText?.trim().toLowerCase() === "reject all" && button.checkVisibility()) {
      button.click();
      await sleep(1000);
      break;
    }
  }
  const bandcampPlay = document.querySelector<HTMLElement>(".playbutton");
  if (bandcampPlay && bandcampPlay.checkVisibility()) bandcampPlay.click();
  let el: HTMLMediaElement | null = null;
  for (let tries = 0; tries < 50; tries++) {
    el = document.querySelector<HTMLMediaElement>("video, audio");
    if (el) {
      el.muted = false;
      el.volume = 0.05;
      if (el.paused) {
        const bigPlay = document.querySelector<HTMLElement>(
          '.ytp-large-play-button, #play-pause-button[title="Play"], button[aria-label="Play"]'
        );
        if (bigPlay && bigPlay.checkVisibility()) bigPlay.click();
        await el.play().catch(() => {});
      }
      if (!el.paused && Number.isFinite(el.duration) && el.duration > 0 && el.currentTime > 0.2) break;
    }
    await sleep(250);
  }
  if (!el || !Number.isFinite(el.duration) || el.duration <= 0)
    throw new Error("No playable media started on the page.");
  el.currentTime = Math.min(el.duration * 0.36, 75);
  if (el.paused) await el.play().catch(() => {});
  if ("mediaSession" in navigator) {
    const existing = navigator.mediaSession.metadata;
    if (!existing || existing.artwork.length === 0) {
      const title =
        document
          .querySelector<HTMLElement>(".title_link .title, .track_info .title, h2.trackTitle")
          ?.innerText.trim() || document.title;
      const artist =
        document.querySelector<HTMLElement>("#name-section h3 a, [itemprop=byArtist]")?.innerText.trim() || "";
      const art =
        document.querySelector<HTMLImageElement>("#tralbumArt img, .popupImage img")?.src ||
        document.querySelector<HTMLMetaElement>('meta[property="og:image"]')?.content;
      navigator.mediaSession.metadata = new MediaMetadata({
        title,
        artist,
        artwork: art ? [{ src: art, sizes: "512x512", type: "image/jpeg" }] : []
      });
    }
  }
  await sleep(900);
}

/** Rejects YouTube's standalone consent redirect page and waits for the target to return to `url`. */
async function passConsent(port: number, target: Target, url: string): Promise<Target> {
  await whileThere(target, `(${rejectConsent})()`).catch(() => {});
  for (let tries = 0; tries < 30; tries++) {
    await Bun.sleep(400);
    const next = (await targets(port)).find(
      ({ type, url: pageUrl }) => type === "page" && !pageUrl.includes("consent.youtube.com") && samePage(pageUrl, url)
    );
    if (next) return next;
  }
  throw new Error(`Consent redirect did not return to ${url}.`);
}

/** Starts media playback on each page of `urls`, then tells Wren's page. */
export async function play(port: number, urls: string[]) {
  for (const url of urls) {
    let target = await findTarget(port, url);
    if (target.url.includes("consent.youtube.com")) target = await passConsent(port, target, url);
    await whileThere(target, `(${startPlayback})()`);
  }
  await tell(port, PLAYED_EVENT);
}

/** Has Wren's own page hear `event` on its window. */
export async function tell(port: number, event: string) {
  const page = (await targets(port)).find(({ url }) => url.startsWith("wren://ui"));
  if (!page) throw new Error("DevTools has no page of Wren's own.");
  await evaluate(page, `void window.dispatchEvent(new Event(${JSON.stringify(event)}))`);
}
