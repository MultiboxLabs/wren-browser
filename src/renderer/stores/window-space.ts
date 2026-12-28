// Which space or profile the window is on, as the app says, and the spaces it
// can show.

import { appWindow, type SpaceEntry, type WindowProfile, type WindowSpace } from "@/ipc";
import { appValue, useKept } from "./app-value";
import { NEW_SPACE } from "./space-look";
import { useSpaces } from "./spaces";
import { useWindowMiniWren } from "./window";

const windowSpace = appValue<WindowSpace | null>({
  ask: appWindow.space,
  listen: appWindow.onSpace,
  initial: null
});

const windowProfile = appValue<WindowProfile | null>({
  ask: appWindow.profile,
  listen: appWindow.onProfile,
  initial: null
});

/**
 * Where the window is among the spaces: the ID of the one it shows,
 * `NEW_SPACE` while the user makes one, and null for none, or until the app
 * has said.
 */
export const useWindowSpace = () =>
  useKept(windowSpace, (on) => (on?.kind === "space" ? on.id : on?.kind === "newSpace" ? NEW_SPACE : null));

const none: SpaceEntry[] = [];

/**
 * The spaces the window can show, of any profile, in the user's order, and
 * the profile it shows rather than spaces, null for a window of spaces. A
 * window on a profile has no spaces, but for a Mini Wren, whose page can go
 * to any.
 */
export function useSpaceList(): { spaces: SpaceEntry[]; profile: WindowProfile | null } {
  const { list } = useSpaces();
  const profile = useKept(windowProfile);
  const miniWren = useWindowMiniWren();
  return { spaces: profile && !miniWren ? none : (list ?? none), profile };
}
