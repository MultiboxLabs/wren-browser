// The top bar, a zone of the browser's window (browser-window.tsx), with the
// bar features/window/window-buttons.ts names. Fixed, it is across the
// window, above the sidebar and the view area. Hiding by itself, it is over
// the view area alone, or in a stack over the strip too, and pushes them down
// as it comes out. It takes no room where there is none, and the window's
// buttons are in the sidebar, or over the view area
// (features/window/page-controls.tsx).

import type { ReactNode } from "react";
import type { AutoHideCaption } from "@/features/window/auto-hide-caption";
import { AutoHideCaptionBar, CaptionBar } from "@/features/window/window-caption";
import { useButtonPlaces } from "@/features/window/window-buttons";

export function TopBar({
  caption,
  buttons
}: {
  /** The bar that hides by itself. */
  caption: AutoHideCaption;
  /** Wren's own buttons, which the fixed bar has with the window's. */
  buttons?: ReactNode;
}) {
  switch (useButtonPlaces().topBar) {
    case null:
      return null;
    case "fixed":
      return <CaptionBar>{buttons}</CaptionBar>;
    case "autoHide":
      return <AutoHideCaptionBar caption={caption} />;
  }
}
