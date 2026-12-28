// How a browser window is laid out, as Layout Mode in Settings says
// (db/settings.rs), and what it has in each layout. The window is put together
// in pages/ui/browser-window.tsx. What has the window differ asks for the one
// thing it goes by, here, and never which layout it is, so a new layout is a
// new row of this table. The main process has its own, of what it goes by
// (windows/layout.rs).

import type { LayoutMode } from "@/ipc";
import { useWindowSetting } from "@/stores/window-setting";

export type LayoutParts = {
  /** The sidebar, with the address field, the spaces and the Library. */
  sidebar: boolean;
  /** The strip of tab icons (features/strip/strip.tsx). */
  strip: boolean;
  /** The canvas its pages are on, in rows (features/canvas/canvas.ts). With none, the active page or its split fills the room. */
  canvas: boolean;
  /** Window Margins may be turned off in it. A canvas needs the gaps: its pages are told apart by them, and the active one glows in them. */
  marginsOptional: boolean;
};

const PARTS: Record<LayoutMode, LayoutParts> = {
  vertical: { sidebar: true, strip: false, canvas: false, marginsOptional: true },
  stack: { sidebar: false, strip: true, canvas: true, marginsOptional: false }
};

/** The setting, read and followed: undefined until the app says, and vertical with no app. */
export const useLayoutModeSetting = () => useWindowSetting("layoutMode", "vertical");

/** What a window laid out so has. */
export const partsOf = (layout: LayoutMode) => PARTS[layout];
