// The sidebar's state between runs. The page's own storage is thrown away
// with its Profile, so the app keeps it (src/main/db/sidebar.rs).

import { useEffect, useState } from "react";
import { hasApp, sidebar, type SidebarState } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";

export type SavedSidebar = {
  /** What the app has: null if nothing, or outside the app (Vite in a browser). */
  state: SidebarState | null;
  /** Tells the app the sidebar's state, unless it is what the app has. */
  save: (state: SidebarState) => void;
};

/**
 * What the app saved, and what is saved since, as the sidebar is made anew
 * from it when the window's layout has one again. Undefined while the app is
 * being asked, which is brief, and kept from showing the sidebar as it is by
 * default before it moves.
 */
export function useSavedSidebar(): SavedSidebar | undefined {
  const [state, setState] = useState<SidebarState | null | undefined>(hasApp ? undefined : null);
  useEffect(() => {
    if (!hasApp) return;
    sidebar.state().then(
      setState,
      logFailureThen(() => setState(null))
    );
  }, []);
  if (state === undefined) return undefined;
  const save = (next: SidebarState) => {
    if (state?.open === next.open && state.width === next.width) return;
    setState(next);
    if (hasApp) sidebar.save(next).catch(logFailure);
  };
  return { state, save };
}
