import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { appWindow, hasApp, type WindowMiniWren } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";
import { cssColor } from "@/utils/theme/color";
import { appValue, useKept } from "./app-value";
import { neutralSpace, type Space, themeKey } from "./space";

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

/**
 * Shows the window once what the page has drawn is on screen: the first
 * frame after the page is `ready` to be seen has painted by the second
 * animation frame. Until then the app keeps the window hidden, so it never
 * opens empty, or as it is not to be.
 */
export function useShowWindow(ready = true) {
  useEffect(() => {
    if (!hasApp || !ready) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => void appWindow.show().catch(logFailure));
    });
    return () => cancelAnimationFrame(frame);
  }, [ready]);
}

/** Whether the window is full screen, from as it starts to go until it starts to come back. */
export const useFullScreen = () => useKept(fullScreen);

const fullScreen = appValue({ ask: appWindow.fullScreen, listen: appWindow.onFullScreen, initial: false });

/** Whether the window is maximised, which on macOS is zoomed. */
export const useMaximized = () => useKept(maximized);

const maximized = appValue({ ask: appWindow.maximized, listen: appWindow.onMaximized, initial: false });

/** Whether the pointer is over Windows' layered Snap Layouts maximise button overlay. */
export const useMaximizeHovered = () => useKept(maximizeHovered);

const maximizeHovered = appValue({
  ask: appWindow.maximizeHovered,
  listen: appWindow.onMaximizeHovered,
  initial: false
});

/**
 * A browser window's look, its space's: on the page (`useRootTheme`), and
 * on the window around it, whose blur and buttons the app draws in the
 * space's scheme. `toward`: the space the sidebar's content moves toward,
 * whose colour is mixed in (stores/space-blend.ts).
 */
export function useWindowTheme(space: Space, toward: Space | null = null) {
  useThemedWindow(space, space.scheme, toward);
}

/**
 * A Mini Wren's look. It is light or dark as the system is, with the
 * window's blur showing through its toolbar, and the window's buttons drawn
 * to match; the space's colour is its accents' alone.
 */
export function useMiniWrenTheme(space: Space) {
  useThemedWindow(space, useSystemScheme(), null);
}

/**
 * The look of a window of Wren's own that shows no space, such as the
 * Settings window: light or dark as the system is, as the platform's own
 * settings windows are, in no colour of a space's. Its controls take the
 * system's accent colour instead, as `--system-accent` on <html>; it is
 * known once `ready` (at once, outside the app).
 */
export function useSystemWindowTheme() {
  const scheme = useSystemScheme();
  const space = useMemo(() => neutralSpace(scheme), [scheme]);
  useThemedWindow(space, scheme, null);
  const accent = useKept(accentColour);
  useLayoutEffect(() => {
    if (!accent) return;
    const { style } = document.documentElement;
    style.setProperty("--system-accent", accent);
    return () => {
      style.removeProperty("--system-accent");
    };
  }, [accent]);
  return { ready: accent !== null };
}

// The default accent outside the app or if the system can't supply one.
const SYSTEM_BLUE = "#007aff";

// Null until the app has said. A failed lookup must not leave the window
// waiting to open.
const accentColour = appValue<string | null>({
  ask: () => appWindow.accentColour().catch(logFailureThen(() => SYSTEM_BLUE)),
  listen: appWindow.onAccentColour,
  initial: hasApp ? null : SYSTEM_BLUE
});

/**
 * Draws the page (`useRootTheme`) and the window around it, its blur and
 * its buttons, in `scheme`, with `space`'s colour.
 */
function useThemedWindow(space: Space, scheme: "light" | "dark", toward: Space | null) {
  useRootTheme(space, scheme, toward);
  useEffect(() => {
    if (hasApp) appWindow.setDark(scheme === "dark");
  }, [scheme]);
}

/**
 * Puts the window's look on <html>, so the colours made from it reach menus
 * and tooltips too: the space's colour (`--space-own`, which index.css mixes
 * with `toward`'s, `--space-to`, into `--space`), the scheme, whether the
 * window is in use, and whether it is full screen. The colour tweens as the
 * background's colours do (features/space/space-background.css), as
 * `themeKey` changes.
 */
function useRootTheme(space: Space, scheme: "light" | "dark", toward: Space | null) {
  const active = useWindowActive();
  const fullScreen = useFullScreen();
  const maximized = useMaximized();
  // The colour tweens (index.css), unless the user picks it: then its key
  // stays as it changes. Apart from the rest, which leave a tween as it is.
  const key = themeKey(space);
  const drawn = useRef(key);
  useLayoutEffect(() => {
    const root = document.documentElement;
    root.toggleAttribute("data-space-picked", drawn.current === key);
    drawn.current = key;
    root.style.setProperty("--space-own", cssColor(space.color));
  }, [key, space.color]);
  useLayoutEffect(() => {
    const root = document.documentElement;
    if (toward) root.style.setProperty("--space-to", cssColor(toward.color));
    else root.style.removeProperty("--space-to");
  }, [toward?.color]);
  useLayoutEffect(() => {
    const root = document.documentElement;
    root.dataset.scheme = scheme;
    root.dataset.active = String(active);
    root.toggleAttribute("data-full-screen", fullScreen);
    root.toggleAttribute("data-maximized", maximized);
  }, [scheme, active, fullScreen, maximized]);
}

/** The system's appearance, light or dark, as it changes. */
export function useSystemScheme() {
  const query = useMemo(() => matchMedia("(prefers-color-scheme: dark)"), []);
  const [dark, setDark] = useState(query.matches);
  useEffect(() => {
    const changed = () => setDark(query.matches);
    query.addEventListener("change", changed);
    return () => query.removeEventListener("change", changed);
  }, [query]);
  return dark ? "dark" : "light";
}
