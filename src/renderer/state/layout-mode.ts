// How a browser window is laid out, as Layout Mode in Settings says
// (db/settings.rs), and what it has in each layout. The window is put together
// in pages/ui/browser-window.tsx.

import type { LayoutMode } from "@/ipc";
import { useWindowSetting } from "./window-setting";

/** The setting, read and followed: undefined until the app says, and vertical with no app. */
export const useLayoutModeSetting = () => useWindowSetting("layoutMode", "vertical");

/** Whether a window laid out so has a sidebar. A stack has none at all. */
export const hasSidebar = (layout: LayoutMode) => layout !== "stack";
