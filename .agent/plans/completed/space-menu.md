# A menu for the spaces in the space switcher

A record of a completed plan. A right click on a space in the sidebar's switcher shows a native menu: Change Space Icon…, Rename Space…, Edit Space Theme…, Manage Spaces and Delete Space…. `a5caf053` shared the dialogs and the rename popover first, and the menu came in the commit that added this record.

- **Settled.**
  1. The menu acts on the space clicked, without switching to it. Only editing the theme switches, as the window is the preview.
  2. The theme is drawn in the window as it is picked, and kept only by Save. Cancel, Escape, a press elsewhere, and going to another space or the Library leave it as it was. Saving as the popover closed was built first and turned down.
  3. The theme's picker is beside the sidebar, not on the space's button, so the whole sidebar shows the theme. Its buttons are drawn on the theme, in the picker's colours.
  4. The items that open something end in an ellipsis. Manage Spaces has none, as it only opens a view.
- **Verified and deferred.** Checks and unit tests passed on the Mac. The page was driven in headless Chrome with a stand-in for the main process. The Windows checks and `bun run test:e2e` were not run.
