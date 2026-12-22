# Tab switching shortcuts

A record of a completed plan. Settings' Shortcuts pane has a Tab Switching section, where the keys of the tab switcher and of Select Next Tab and Select Previous Tab can be changed. The Tab menu no longer shows the tab switcher's keys beside the two Select commands.

- **Settled.**
  1. The tab switcher's keys are in Wren Runtime's shortcut list with every other command's. `KeyWatch` hears only Escape and modifiers let go.
  2. The key that opened the switcher says what ends it: letting go of any of its modifiers but Shift. A key with none, such as F9, switches at once, and again each time it repeats.
  3. The switcher's two commands have no site preference, as a key a site had first could come after its modifier was let go.
  4. Select Next Tab and Select Previous Tab have one key each, so Chrome's other keys for them no longer work.
- **Verified and deferred.** Checks and unit tests passed on the Mac and the Windows laptop, and the user tried it in the app. Deferred: `TabSwitcherUsed` is counted only when the page closes the switcher itself, and not when a key's release chooses a tab.
