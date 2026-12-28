// What the app says of the Browser in front beside its tabs (browser.tsx): its
// side panel, the marks Chromium's bubbles hang off, and what the page in
// front has, such as its site and its requests. The app says each again as
// the window switches to another space's Browser.

import {
  anchors,
  type ExtensionAction,
  extensions,
  noBrowserYet,
  permission,
  type PermissionPrompt,
  type SidePanelState,
  sidePanel,
  type Site,
  site,
  type Toast,
  toast
} from "@/ipc";
import { appValue, useKept } from "./app-value";
import { useHasTabs } from "./browser";

const panel = appValue<SidePanelState | null>({
  ask: sidePanel.state,
  listen: sidePanel.onState,
  initial: null,
  failed: noBrowserYet
});

/** The window's open side panel, if one is; none while the window has no tabs. */
export function useSidePanel() {
  const shown = useKept(panel);
  const hasTabs = useHasTabs();
  return shown?.open && hasTabs ? shown : null;
}

/**
 * Whether the app said the same marks a bubble hangs off as before: it says
 * them again as any anchor changes, as one does for each tab that opens.
 */
const sameMarks = (was: string[], next: string[]) =>
  was.length === next.length && was.every((mark, at) => mark === next[at]);

const showing = appValue<string[]>({
  ask: anchors.showing,
  listen: anchors.onShowing,
  initial: [],
  same: sameMarks,
  failed: noBrowserYet
});

/** The page's marks that one of Chromium's bubbles hangs off now. */
export const useShowing = () => useKept(showing);

const activeSite = appValue<Site | null>({
  ask: site.state,
  listen: site.onState,
  initial: null,
  failed: noBrowserYet
});

/** The active tab's site, as the app last said; null before it has shown a page. */
export const useSite = () => useKept(activeSite);

const actions = appValue<ExtensionAction[]>({
  ask: extensions.actions,
  listen: extensions.onActions,
  initial: [],
  failed: noBrowserYet
});

/** The extensions' actions, as the app last said. */
export const useExtensionActions = () => useKept(actions);

const shownToast = appValue<Toast | null>({
  ask: toast.state,
  listen: toast.onState,
  initial: null,
  failed: noBrowserYet
});

/** The toast showing, Chromium's or the app's own; null while there is none. */
export const useToastShown = () => useKept(shownToast);

const prompt = appValue<PermissionPrompt | null>({
  ask: permission.state,
  listen: permission.onState,
  initial: null,
  failed: noBrowserYet
});

/** The page's request for permissions, which page info's button shows; null while there is none. */
export const usePermissionPrompt = () => useKept(prompt);
