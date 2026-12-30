// How the window is, as the app says: in use, full screen, maximised or
// blocked, and what kind of window it is.

import { appWindow, hasApp, type WindowMiniWren } from "@/ipc";
import { logFailureThen } from "@/utils/log";
import { appValue, useKept } from "./app-value";

/**
 * Whether the window is in use, as the app says: it counts the window's
 * sheets and Chromium's bubbles over it, which take the keyboard from the
 * page without leaving the window. Outside the app (Vite in a browser), the
 * page's own focus stands in.
 */
export const useWindowActive = () => useKept(active);

const active = hasApp
  ? appValue({ ask: appWindow.active, listen: appWindow.onActive, initial: true })
  : appValue({ ask: async () => document.hasFocus(), listen: onPageFocus, initial: true }, true);

function onPageFocus(listener: (focused: boolean) => void) {
  const over = new AbortController();
  addEventListener("focus", () => listener(true), { signal: over.signal });
  addEventListener("blur", () => listener(false), { signal: over.signal });
  return () => over.abort();
}

/**
 * What makes the window a Mini Wren, which it is from the start: null for a
 * browser window, and undefined until the app has said. Outside the app, a
 * browser window's.
 */
export const useWindowMiniWren = () => useKept(miniWren);

const miniWren = appValue<WindowMiniWren | null | undefined>({
  ask: () => appWindow.miniWren().catch(logFailureThen(() => null)),
  initial: hasApp ? undefined : null
});

/**
 * Whether one of Chromium's dialogs over the window blocks it. The page takes
 * no clicks, keys or scrolls then, as Chrome's window does not; Wren keeps
 * them from the window below its title bar, and the page from the rest.
 */
export const useWindowBlocked = () => useKept(blocked);

const blocked = appValue({ ask: appWindow.blocked, listen: appWindow.onBlocked, initial: false });

/**
 * Whether the window is a Mini Wren on the New Tab page, drawn as the
 * omnibox alone (`appWindow.newTabPage`); undefined until the app has said.
 */
export const useWindowOnNewTabPage = () => useKept(onNewTabPage);

const onNewTabPage = appValue<boolean | undefined>({
  ask: appWindow.newTabPage,
  listen: appWindow.onNewTabPage,
  initial: hasApp ? undefined : false
});

/** Whether the window is full screen, from as it starts to go until it starts to come back. */
export const useFullScreen = () => useKept(fullScreen);

const fullScreen = appValue({ ask: appWindow.fullScreen, listen: appWindow.onFullScreen, initial: false });

/** Whether the window is maximised, which on macOS is zoomed. */
export const useMaximized = () => useKept(maximized);

const maximized = appValue({ ask: appWindow.maximized, listen: appWindow.onMaximized, initial: false });

/** Whether the system draws a backdrop behind the page, which it does until the app says not. */
export const useHasBackdrop = () => useKept(hasBackdrop);

const hasBackdrop = appValue({ ask: appWindow.hasBackdrop, initial: true });

/** Whether the pointer is over Windows' layered Snap Layouts maximise button overlay. */
export const useMaximizeHovered = () => useKept(maximizeHovered);

const maximizeHovered = appValue({
  ask: appWindow.maximizeHovered,
  listen: appWindow.onMaximizeHovered,
  initial: false
});

// The default accent outside the app or if the system can't supply one.
const SYSTEM_BLUE = "#007aff";

// Null until the app has said. A failed lookup must not leave the window
// waiting to open.
const accentColour = appValue<string | null>({
  ask: () => appWindow.accentColour().catch(logFailureThen(() => SYSTEM_BLUE)),
  listen: appWindow.onAccentColour,
  initial: hasApp ? null : SYSTEM_BLUE
});

/** The system's accent colour; null until the app has said. */
export const useAccentColour = () => useKept(accentColour);
