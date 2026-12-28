// The look of the window: its scheme and its colour, on the page and on the
// window around it.

import { useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { useSystemScheme } from "@/hooks/use-system-scheme";
import { appWindow, hasApp } from "@/ipc";
import { neutralSpace, type Space, themeKey } from "@/stores/space-look";
import { useAccentColour, useFullScreen, useMaximized, useWindowActive } from "@/stores/window";
import { cssColor } from "@/utils/theme/color";

/**
 * A browser window's look, its space's: on the page (`useRootTheme`), and
 * on the window around it, whose blur and buttons the app draws in the
 * space's scheme. `toward`: the space the sidebar's content moves toward,
 * whose colour is mixed in (features/space/space-blend.ts).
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
  const accent = useAccentColour();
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
