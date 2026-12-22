export const menu = {
  /** The main menu's Toggle Sidebar (⌘S), which has the key while a tab has the keyboard too. */
  onToggleSidebar: (listener: () => void) => wren.on<null>("sidebar.toggle", listener),
  /** The main menu, as a popup at `(x, y)` in the page, where there is no menu bar. Answers once it closes. */
  showMainMenu: (x: number, y: number) => wren.invoke<null>("menu.showMainMenu", { x, y })
};
