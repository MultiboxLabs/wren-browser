// The window's buttons where the page has them (`ButtonPlaces.windows`,
// features/window/window-buttons.ts), at the window's top right. They are one
// set over the view area (pages/ui/view-area.tsx), not a part of each tab's
// bar, so they stay as tabs switch, as a peek covers the page and its bar,
// and with no tab at all. The view area says what is under them, which leaves
// room for them (`ControlsRoom`), and they are drawn in its colour.

import { barInk } from "@/features/address/bar-ink";
import { useBarColour } from "@/features/address/top-colour";
import { cn } from "@/utils/cn";
import { onTitleBarContextMenu, WindowControls } from "./window-controls";

/** What is in the view area's top right corner: a page's address bar, the side panel's header, or, with no tab, nothing. */
export type Corner = "page" | "panel" | "empty";

/** `tab`: the one whose page is laid out, whose bar they are over where that is in the corner. */
export function PageControls({ corner, tab }: { corner: Corner; tab: number | null }) {
  const colour = useBarColour(tab);
  return (
    <div
      {...barInk(corner === "page" ? colour : null)}
      onContextMenu={onTitleBarContextMenu}
      // With nothing under them to move the window by, this is its title bar.
      className={cn("page-bar absolute top-0 right-0 flex h-page-bar justify-end", corner === "empty" && "drag left-0")}
    >
      <WindowControls className="h-full" />
    </div>
  );
}

/** The room they take at the end of what is under them (`--window-controls-room`, pages/ui/view-area.tsx). */
export function ControlsRoom() {
  return <div className="w-(--window-controls-room) shrink-0" />;
}
