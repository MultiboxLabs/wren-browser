import type { DbSidebarState, SidebarRegion, SidebarRegions } from "./types.generated";

/** The sidebar as the user left it, for the next run. */
export type SidebarState = DbSidebarState;

/** A rectangle in points from the window's top left; it may reach beyond the window. */
export type HoverRegion = SidebarRegion;

/** Where the pointer counts as over the sidebar. */
export type SidebarHoverRegions = SidebarRegions;

export const sidebar = {
  /** What was saved, or null for nothing yet. */
  state: () => wren.invoke<SidebarState | null>("sidebar.state"),
  save: (state: SidebarState) => wren.invoke<null>("sidebar.save", state),
  /**
   * Where the pointer brings the sidebar out and keeps it out: the app
   * watches every move, beyond the window too. Answers whether it is over
   * now; `onHovered` says when that changes.
   */
  setHoverRegions: (regions: SidebarHoverRegions) => wren.invoke<boolean>("sidebar.setHoverRegions", regions),
  onHovered: (listener: (over: boolean) => void) => wren.on<boolean>("sidebar.hovered", listener)
};
