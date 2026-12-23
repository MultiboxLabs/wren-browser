# Automatic Picture in Picture

A record of a completed plan. A video being watched plays in Picture in Picture while its page is out of sight, and goes back in the page once it is seen again. Settings > Tabs turns it off. `e7e2b4b7` brought it, `56aa5be8` measured how much of the window is covered, and `2025c47f` made the tests ask for a new version when Wren Components' worker changes.

- **Settled.**
  1. Wren Components detects and the app acts. The script sees a video's size, length, sound and loop. Chromium lets a page enter only on a click or a key, and the app at any time.
  2. A page is out of sight as Chromium hides it, or once 65% of its window is covered, and back under 45%. The user chose it, after 80% and 40%. Chromium alone notices only a window wholly covered, a second or two late.
  3. The window is measured, not the video. That was turned down as too much for what it gains.
  4. A page says how it is as its video or its being in view changes. Nothing says that another app's window covers part of one, so in a window not in use the page repeats itself twice a second, and the app looks each time. The app tells the page which it is: `document.hasFocus()` stayed true in a page with Wren in the background.
  5. A site that turns Picture in Picture off has its way, but on the pages `ALLOWED` lists in `auto-pip/page.js`: a site's player, not its previews.
  6. Chromium has one Picture in Picture window. A video the person put there is left alone, and one Wren put there gives way to the next one left.
- **Verified.** The user saw it work, the last version included. Checks passed on the Mac and Windows, with every unit test on the Mac and those of this part on Windows.
- **Deferred.** A tab is matched by its window's ID and its index there, as an extension's tab ID is not Wren Runtime's. Wren Runtime says that a Browser's ID is an extension's window ID, and will document it. Its next version will look a tab up by the extension's ID of it, which is to take this one's place (the TODO in `extensions/bridge.rs`). The script doesn't find a video in a shadow root. Locking the screen, ⌘H and a video in full screen were not tried, nor was a call's own window, which Wren may not take for one the person opened.
