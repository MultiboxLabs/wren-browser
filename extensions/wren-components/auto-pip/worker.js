// The service worker's part of Picture in Picture for a page out of sight
// (page.js has the whole of it): each port from a page is joined to the app,
// which first hears which tab the page is in, as Chromium reports it: by its
// ID here, which the app looks the tab up by.

import { joinToApp } from "../app-port.js";

chrome.runtime.onConnect.addListener((page) => {
  if (page.name !== "auto-pip") return;
  const tab = page.sender?.tab;
  if (!tab) {
    page.disconnect();
    return;
  }
  joinToApp(page, { watched: tab.id });
});
