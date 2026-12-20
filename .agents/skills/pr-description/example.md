This adds a Shortcuts pane to Settings, where you can change the keyboard shortcut for any of Wren's commands and choose whether Wren or the website you're on gets it first. Changes apply straight away and show up in Wren's menus. Shortcuts already taken by another command or reserved by Wren are refused. A search button in the title bar finds a command by its name or by the keys you hold down.

## Added

**Shortcuts you can change** (Settings → Shortcuts)

- **43 commands, in five groups:** Windows, Tabs, Spaces, Page and Wren. Each comes with the default key and "prefer" setting from your list, plus Reload, Force Reload and Stop Loading.
- **A Spaces group:** Switch to Space 1 to 9, on ⌃1–⌃9 by default.
- **On each row:**
  - Click the key to record a new one. Delete clears it.
  - A menu picks Prefer Site or Prefer Wren.
  - A reset button shows once the row differs from its default.
- **Taken or reserved keys are refused** with a message under the row, such as "⌘W is already used by Close Tab" or "⌘Q is reserved."
- **New Mini Wren** shows a greyed-out wren where the others have the menu, with the tooltip "Works in Every App".
- **Changes are saved and take effect at once.** The menus and the keys follow them, and they're kept across restarts.

**Search in the Shortcuts pane**

- **A round glass button in the title bar** opens into a search field, with a short animation.
- **By name:** typing a group's name, such as "tabs", keeps the whole group.
- **By key:** the keyboard button switches to "Type Shortcut". Holding ⌘ shows every command whose key includes ⌘, and pressing a full shortcut shows its one command, or says it's reserved or unused.
- **An X clears the text.**
- **Closing:** Esc closes the search, and so does clicking beside it in the title bar while it's empty.

**Reusable pieces**

- **`ScrollArea`** (`ui/scroll-area.tsx`): a scrollbar Wren draws itself, which can start below a title bar and stop above a rounded corner.
- **`ButtonGroup`'s new `single` option:** a glass group holding one button that fills the whole glass, and `glassGroup()` gives its look to elements that aren't a `ButtonGroup`.
- **`HeaderSearch` and `HeaderSearchButton`:** the title bar search, ready for any pane.
- **`PaneToolbar`:** a place at the end of Settings' title bar where a pane can put its own controls.
- **`useKeyRecorder`:** recording a shortcut from the keyboard, shared by a row's key field and the search.

**Main process**

- **A new `shortcuts` part** (`src/main/shortcuts/`) holds the table of commands, checks keys and builds the list of keys Wren Runtime runs. It also answers which command has a key.
- **`db/shortcuts.rs`** saves your changes.
- **`ipc/shortcuts.rs`** handles the calls from the page: get, record, owner, prefer, restore default and set recording.
- **New tests:** they check that the pane and the main process list the same commands, that space keys point at the right space, and that ⌘+ and ⇧⌘= count as one key.

## Changed

- **Open Location is now Open Command Bar:** the menu item, its command ID and its two VoiceOver labels.
- **The Settings window is titled "Wren Settings"** in the Dock's menu and Mission Control.
- **The sidebar's Hide/Keep Sidebar tooltip** shows Toggle Sidebar's current key, not a fixed ⌘S.
- **New Mini Wren's key in other apps** follows its row.
- **Glass button groups, Back/Forward included:**
  - **Pressing:** the glass grows 1pt on each side.
  - **Hovering:** the highlight shows at once, and it's fainter in light mode.
  - **One colour through a press,** with no flicker.
  - **The line between the buttons** stays hidden while one is pressed.
- **Settings' title bar:** its controls sit 8pt from both edges, and clicks in it reach the page.
- **Settings' scrollbar** runs from below the title bar to above the window's corner, and is brighter in dark mode.
- **Selected text in Settings' fields** is highlighted in your accent colour.
- **⌃1–⌃9 are no longer reserved,** so another command can use one once its space row gives it up.

## Removed

- **`src/main/menus/shortcuts.rs`:** the fixed keys moved into the new `shortcuts` part.
- **`shortcut()` in `utils/shortcut.ts`:** replaced by `formatKeys`, `withKeys` and their helpers.
- **`hoverFill` on `ButtonGroup`:** renamed to `single`.
- **The page-level workarounds for Chromium's scrollbar:** the 12px mask strip and the cut-down blur.

## Fixed

- **Recording ⌘W no longer closes Settings.** Every shortcut is paused while a row or the search is listening for a key.
- **Clicking the search button's rim opens it.**
