# Unload tabs

A record of a completed plan. A tab's page can be let go to free its memory, and loads again once the tab is selected. A tab's menu has Unload Tab, and Settings > Tabs has Unload Tabs After, off by default. It came in the commit that added this record.

- **Settled.**
  1. "Unload" is the word in the UI, not "hibernate", which promises the page back as it was left. The page's `Tab` says `discarded`, Chromium's word, as `TabState::unloaded` is a restored tab's too.
  2. By hand, any tab Chromium lets go of can be unloaded, one with unsaved work or sound included. Unload Tabs After covers tabs of the list, pinned tabs and favourites, but passes over those in use, as archiving does, and those with DevTools open.
  3. The favicon of any discarded tab is faded in the sidebar, whoever discarded it. A favourite's stays in colour. The strip of a window laid out as a stack was left out.
  4. Archiving and unloading go by one rule and one timer (`features/tabs/unused.rs`).
- **Verified.** Checks and unit tests passed on the Mac. The user saw the menu and tried unloading and selecting tabs. The Windows checks and `bun run test:e2e` were not run, nor was Unload Tabs After seen unloading a tab.
- **Deferred.** After a fresh launch, a tab selected may stay blank until the window or the space is switched and back. The fix is Wren Runtime's, and a workaround here was turned down, so **no release before Wren takes the runtime version that has it.** Whether a tab's last use outlives its unloading, which archiving counts on, is unproven.
