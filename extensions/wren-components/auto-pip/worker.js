// The service worker's part of Picture in Picture for a page out of sight
// (page.js has the whole of it): each port from a page is joined to the app,
// which first hears which tab the page is in, as Chromium reports it. It is
// named by its window and its place there, as an extension's ID of a tab is
// not the app's.

import { joinToApp } from "../app-port.js";

chrome.runtime.onConnect.addListener((page) => {
  if (page.name !== "auto-pip") return;
  const tab = page.sender?.tab;
  if (!tab) {
    page.disconnect();
    return;
  }
  joinToApp(page, { watched: { browser: tab.windowId, index: tab.index } });
});
