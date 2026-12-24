// The top bar, a zone of the browser's window (browser-window.tsx), with the
// bar state/top-bar.ts names. Fixed, it is across the window, above the
// sidebar and the view area. Hiding by itself, it is over the view area alone,
// and pushes it down as it comes out.
// It takes no room where there is none, as on macOS, whose window buttons are
// in the sidebar.

import type { AutoHideCaption } from "@/components/window/auto-hide-caption";
import { AutoHideCaptionBar, WindowsCaptionBar } from "@/components/window/window-caption";
import { useTopBar } from "@/state/top-bar";

export function TopBar({
  sidebarOpen,
  onToggleSidebar,
  caption
}: {
  /** The sidebar is docked. */
  sidebarOpen: boolean;
  onToggleSidebar: () => void;
  /** The bar that hides by itself. */
  caption: AutoHideCaption;
}) {
  switch (useTopBar()) {
    case "none":
      return null;
    case "fixed":
      return <WindowsCaptionBar open={sidebarOpen} onToggle={onToggleSidebar} />;
    case "autoHide":
      return <AutoHideCaptionBar caption={caption} />;
  }
}
