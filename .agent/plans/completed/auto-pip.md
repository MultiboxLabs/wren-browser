# Automatic Picture in Picture

A record of a completed plan. A video being watched plays in Picture in Picture while its page is out of sight, and goes back in the page once it is seen again. Settings > Tabs turns it off. `e7e2b4b7` brought it, `56aa5be8` measured how much of the window is covered, and `2025c47f` made the tests ask for a new version when Wren Components' worker changes.

- **Settled.**
  1. Wren Components detects and the app acts. The script sees a video's size, length, sound and loop. Chromium lets a page enter only on a click or a key, and the app at any time.
  2. A page is out of sight as Chromium hides it, or once 40% of its window is covered, and back under 25%. It was 80% and 50% first, and the user found that too late. Chromium alone notices only a window wholly covered, a second or two late.
  3. The window is measured, not the video. That was turned down as too much for what it gains.
  4. The app measures only a window not in use. `document.hasFocus()` stayed true in a page with Wren in the background, so the page can't say.
  5. A site that turns Picture in Picture off has its way, but on the pages `ALLOWED` lists in `auto-pip/page.js`: a site's player, not its previews.
- **Verified.** The user saw it work on the Mac and Windows, before the change to 40%. Checks and unit tests passed on both.
- **Deferred.** A tab is matched by its window's ID and its index there, as an extension's tab ID is not Wren Runtime's. No header says that a Browser's ID is an extension's window ID, so ask Wren Runtime to say it, or to give a tab's. The script doesn't find a video in a shadow root. Locking the screen, ⌘H and a video in full screen were not tried.
