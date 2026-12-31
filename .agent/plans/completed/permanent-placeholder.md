# A permanent placeholder

A record of a completed plan. Every Browser of a browser window keeps one hidden New Tab page, pinned and first in Chromium's order, so closing or moving its last tab no longer needs a step before it. It came in the commit that added this record.

- **Settled.**
  1. It may be active beside other tabs, as Next Tab passes it. The window then shows the space empty, and ⌘W closes the window.
  2. It is left out of the session, and each Browser is given one. A space that was empty at quit comes back with no Browser until something needs one. The space in front gets one at once, as its window opens the omnibox for a new tab (`useOpenWithoutActiveTab` in the page), and the others when something opens in them.
  3. One that is lost is replaced a second later. A tab added to a closing Browser may keep it open, and Chromium waits half a second at most for a closing page.
  4. The pass of Unload Tabs After unloads it whenever it is hidden, even with the setting off.
- **Verified.** Checks and unit tests passed on the Mac, and so did every scenario of `bun run test:e2e`. The user closed a window, deleted a space, quit and relaunched, with several spaces open.
- **Not verified.** The Windows checks were not run. No test covers ⌘W on the empty space, Next Tab past it, or its page being unloaded.
