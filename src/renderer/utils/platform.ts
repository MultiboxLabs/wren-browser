// The platform boot.tsx marks <html> with (data-platform). How something
// looks on each platform is its stylesheet's to say, by that attribute; ask
// here only where what is drawn or said differs, such as a pop-up button's
// chevrons on macOS and a combo box's on Windows, or ⌘S and Ctrl+S. Each
// question takes a platform, for tests; by default, the page's.

// vite.config.ts defines it; a unit test has none.
declare const __PAGE_PLATFORM__: string | null;

/** The platform `bun run dev --platform` draws the pages as, in place of the one they run on; null without it. */
export const chosenPlatform = typeof __PAGE_PLATFORM__ !== "undefined" ? __PAGE_PLATFORM__ : null;

/** The platform the page runs on, or is drawn as: "mac" or "windows". None outside a page, as in a unit test. */
export function currentPlatform(): string | undefined {
  return typeof document !== "undefined" ? document.documentElement.dataset.platform : undefined;
}

/** Whether Wren runs on macOS. */
export function isMac(platform = currentPlatform()): boolean {
  return platform === "mac";
}

/**
 * Whether the platform draws movable native window buttons inside the content
 * area that the page positions with `appWindow.setButtons`.
 */
export function hasNativeWindowButtons(platform = currentPlatform()): boolean {
  return platform === "mac";
}
