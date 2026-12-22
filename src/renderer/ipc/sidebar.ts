import type { HoverRegions } from "./window";

/** The sidebar as the user left it, for the next run. */
export type SidebarState = {
  /** Docked beside the page, rather than away. */
  open: boolean;
  /** The docked sidebar's width. */
  width: number;
};

export const sidebar = {
  /** What was saved, or null for nothing yet. */
  state: () => wren.invoke<SidebarState | null>("sidebar.state"),
  save: (state: SidebarState) => wren.invoke<null>("sidebar.save", state),
  /**
   * Where the pointer brings the sidebar out and keeps it out: the app
   * watches every move, beyond the window too. Answers whether it is over
   * now; `onHovered` says when that changes.
   */
  setHoverRegions: (regions: HoverRegions) => wren.invoke<boolean>("sidebar.setHoverRegions", regions),
  onHovered: (listener: (over: boolean) => void) => wren.on<boolean>("sidebar.hovered", listener)
};
