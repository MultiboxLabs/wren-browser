// Sees into the pages of a shot's app by its DevTools port (src/main/testing/mod.rs):
// waits until a tab's page has loaded what it shows, and tells Wren's own page
// so. The interface knows only when a page's load event came, not whether its
// fonts and late images have.

import { samePage, SETTLED_EVENT, type Site } from "../../src/renderer/e2e/shots/catalog";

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

/** Has each page of `sites` load all it shows, then tells Wren's page. */
export async function settle(port: number, sites: Site[]) {
  const all = await targets(port);
  await Promise.all(
    sites.map(async (site) => {
      const target = all.find(({ type, url }) => type === "page" && samePage(url, site.url));
      if (!target)
        throw new Error(`DevTools has no page on ${site.url}. It has:\n${all.map(({ url }) => `  ${url}`).join("\n")}`);
      await whileThere(target, `(${rest})(${JSON.stringify({ scroll: site.scroll, dismiss: site.dismiss })})`);
    })
  );
  await tell(port, SETTLED_EVENT);
}

/** Has Wren's own page hear `event` on its window. */
export async function tell(port: number, event: string) {
  const page = (await targets(port)).find(({ url }) => url.startsWith("wren://ui"));
  if (!page) throw new Error("DevTools has no page of Wren's own.");
  await evaluate(page, `void window.dispatchEvent(new Event(${JSON.stringify(event)}))`);
}
