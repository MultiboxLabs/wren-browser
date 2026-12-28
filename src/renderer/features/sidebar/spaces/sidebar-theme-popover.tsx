// The theme picker as the sidebar opens it, for a space being edited
// (space-theme.tsx) and one being made (new-space.tsx): beside the sidebar and
// halfway down it, whatever opens it, so that it is in one place for both and
// leaves the sidebar in sight.

import type { ComponentProps } from "react";
import { ThemePopover } from "@/features/space/space-fields";

/** Drawn in a box as wide as the sidebar's own, which it is placed by. */
export function SidebarThemePopover(props: Omit<ComponentProps<typeof ThemePopover>, "anchor">) {
  return (
    <ThemePopover
      {...props}
      // Past the padding the floating sidebar's panel has at its right, or
      // docked, the gap to the page, and 5 points more, so the two edges stand
      // apart. It has no width, as its box would be a drag region over the
      // sidebar (index.css).
      anchor={<span aria-hidden className="absolute inset-y-0 -right-3.25 w-0" />}
    />
  );
}
