// What the page asks of a peek in front of another tab: its three buttons,
// and a click on the tab behind it, which closes it as Close does. The app
// tells the page when the main menu's Open as Tab asks the peek to expand.
// However a peek closes, the page hears it from the peek's <wren-view>
// (`wrenviewclose`). The peeks come with the tabs (tabs.ts).
// src/main/ipc/peeks.rs is the app's side.

export const peeks = {
  /** Closes the peek, and shows the tab behind it again. */
  close: (tab: number) => wren.invoke<null>("peeks.close", tab),
  /** Makes the peek a tab of the list, at its top. */
  expand: (tab: number) => wren.invoke<null>("peeks.expand", tab),
  /** Makes the peek and the tab behind it a split in the list, the peek on the right. */
  split: (tab: number) => wren.invoke<null>("peeks.split", tab),
  /** Calls `listener` with each peek the main menu's Open as Tab asks to expand. */
  onExpandAsked: (listener: (tab: number) => void) => wren.on<number>("peeks.expandAsked", listener)
};
