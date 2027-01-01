# Keep Tab Warm

A record of a completed plan. A favourite's menu has Keep Tab Warm, ticked while it is on: every window that shows the favourite keeps it open in the background, so its page has loaded by the time it is wanted. It came in the commit that added this record.

- **Settled.**
  1. A favourite kept warm opens by the path a click takes (`pins::open`), told to open in the background. One the window has open already is let be, in whichever space. One whose tab closes comes back on its saved page.
  2. Turning it off closes nothing. Moving the favourite to a space's pins turns it off, and moving it to another profile's favourites does not.
  3. Unload Tabs After passes over favourites kept warm, and still unloads the others. Its exceptions are in one function (`stays_loaded` in `tabs/unload.rs`). Unload Tab in the menu still unloads one.
  4. Closing the last tab of the list may show a favourite kept warm, as Chromium shows a neighbour of the tab that closes. It does so with any open favourite.
- **Known.** Reopen Closed Tab, used once a favourite has come back, opens the closed page as a tab of the list, as a window has one tab for a pin. Each favourite kept warm is a loaded page in every window.
- **Verified.** Checks and unit tests passed on the Mac, and the user tried it in the app. The Windows checks and `bun run test:e2e` were not run, and no scenario covers it.
