// The platform boot.tsx marks <html> with (data-platform). How something
// looks on each platform is its stylesheet's to say, by that attribute; read
// it here only where what is drawn or said differs, such as a pop-up
// button's chevrons on macOS and a combo box's on Windows, or ⌘S and Ctrl+S.

/** Whether Wren runs on macOS. Outside a page, as in a unit test, it doesn't. */
export function isMac() {
  return typeof document !== "undefined" && document.documentElement.dataset.platform === "mac";
}
