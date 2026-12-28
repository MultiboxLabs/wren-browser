// How round the window's corners are, which the page's corners follow
// (features/tab-view/card.css). Wren can't ask the system, so index.css has
// what it expects on each platform, and Window Radius Offset in Settings
// (db/settings.rs) corrects it for a window that differs.

import { useLayoutEffect } from "react";
import { useWindowSetting } from "@/stores/window-setting";

/** The most the offset adds. It takes away no more than the whole expected radius. */
export const MAX_WINDOW_RADIUS_OFFSET = 16;

/** The setting, read and followed: undefined until the app says, and none with no app. */
export const useWindowRadiusOffsetSetting = () => useWindowSetting("windowRadiusOffset", 0);

/** Rounds the page to a window `offset` off the radius expected: puts it on <html>, where index.css adds the two. */
export function useWindowCorner(offset: number | undefined) {
  useLayoutEffect(() => {
    if (offset === undefined) return;
    const { style } = document.documentElement;
    style.setProperty("--window-corner-offset", `${offset}px`);
    return () => {
      style.removeProperty("--window-corner-offset");
    };
  }, [offset]);
}

/** The radius Wren expects on this platform, before the offset, in CSS pixels (index.css). */
export const expectedWindowRadius = () =>
  parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--window-corner-expected")) || 0;
