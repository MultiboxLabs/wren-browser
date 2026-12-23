// How the service worker's parts reach the app.

// The app's native host, which only Wren Components may reach
// (src/main/extensions/components.rs).
const HOST = "dev.multibox.wren.components";

/**
 * Joins `page`, a port from a page, to a port of its own to the app, which
 * hears `first` before anything the page says. What either end sends goes
 * through untouched, and when one end goes, the other is closed.
 */
export function joinToApp(page, first) {
  const app = chrome.runtime.connectNative(HOST);
  app.postMessage(first);
  page.onMessage.addListener((message) => app.postMessage(message));
  app.onMessage.addListener((message) => page.postMessage(message));
  page.onDisconnect.addListener(() => app.disconnect());
  app.onDisconnect.addListener(() => page.disconnect());
}
