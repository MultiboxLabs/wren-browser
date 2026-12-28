// The sidebar's toolbar, beside the window's buttons: its own button, and
// Back, Forward and Reload while the address is in the sidebar. Where the
// window's buttons are elsewhere, it has what a window's caption does, or is
// not there at all.

import { SidebarIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { useAddressBar } from "@/features/address/address-bar";
import { Navigation } from "@/features/address/navigation";
import { useButtonPlaces } from "@/features/window/window-buttons";
import { BarButtons } from "@/features/window/window-caption";
import { onTitleBarContextMenu } from "@/features/window/window-controls";
import { useTab, useTabShape } from "@/stores/browser";
import { useShortcut } from "@/stores/shortcuts";
import { strings } from "@/strings";
import { withKeys } from "@/utils/shortcut";

export type ToolbarProps = {
  /** Docked beside the page: its button hides it, rather than keeps it. */
  open: boolean;
  onToggle: () => void;
};

export function Toolbar({ open, onToggle }: ToolbarProps) {
  const { windows, wrens } = useButtonPlaces();
  if (windows === "sidebar") return <BesideButtons open={open} onToggle={onToggle} />;
  if (wrens !== "sidebar") return null;
  return (
    // As far in from the window's edge as in the caption bar.
    <div onContextMenu={onTitleBarContextMenu} className="-ml-0.5 flex h-10 shrink-0 items-center gap-1">
      <BarButtons open={open} onToggle={onToggle} />
    </div>
  );
}

function BesideButtons({ open, onToggle }: ToolbarProps) {
  // Its label names Toggle Sidebar's key, as the user set it.
  const toggleKeys = useShortcut("toggle-sidebar")?.keys;
  const active = useTab(useTabShape().active);
  const addressBar = useAddressBar();
  return (
    <div className="flex h-10 shrink-0 items-center">
      <div className="w-[max(0px,calc(var(--window-buttons)-8px))] shrink-0" />
      <Button
        icon={SidebarIcon}
        label={withKeys(open ? strings.sidebar.buttons.hide : strings.sidebar.buttons.keep, toggleKeys)}
        iconSize={19}
        className="ml-1.75"
        onClick={onToggle}
      />
      <div className="flex-1" />
      {/* Atop the page with the address, as the setting may say (address/page-bar.tsx). */}
      {addressBar === "sidebar" && <Navigation tab={active} className="gap-1.5" />}
    </div>
  );
}
