// The service worker's part of Picture in Picture for a page out of sight
// (page.js has the whole of it): each port from a page is joined to one of its
// own to the app's native host, and says only which tab the page is in, as
// Chromium reports it: by its window and its place there, as an extension's ID
// of a tab is not the app's. When either goes, the other is closed.

import { HOST } from "../host.js";

chrome.runtime.onConnect.addListener((page) => {
  if (page.name !== "auto-pip") return;
  const tab = page.sender?.tab;
  if (!tab) {
    page.disconnect();
    return;
  }
  const app = chrome.runtime.connectNative(HOST);
  app.postMessage({ left: { browser: tab.windowId, index: tab.index } });
  page.onDisconnect.addListener(() => app.disconnect());
  app.onDisconnect.addListener(() => page.disconnect());
});
