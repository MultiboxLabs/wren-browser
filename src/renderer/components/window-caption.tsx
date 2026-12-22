import type { MouseEvent } from "react";
import { hasApp, menu } from "@/ipc";
import { Navigation } from "@/components/address/navigation";
import { SidebarIcon, WrenMark } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { onTitleBarContextMenu, WindowControls } from "@/components/window-controls";
import { useAddressBar } from "@/state/address-bar";
import { useTab, useTabShape } from "@/state/browser";
import { useShortcut } from "@/state/shortcuts";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { withKeys } from "@/utils/shortcut";

// WinUI 3 caption strip (40px, matching Wren's original header row): 28px
// buttons with equal 6px top, left, and bottom margins, with full-height
// (40px) Windows caption controls on the right.
export function WindowsCaptionBar({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  return (
    <header onContextMenu={onTitleBarContextMenu} className="drag flex h-10 shrink-0 items-center gap-1 pl-1.5">
      <WindowsBarButtons open={open} onToggle={onToggle} />
      <div className="flex-1" />
      <WindowControls className="h-full" />
    </header>
  );
}

/**
 * Wren's own buttons, in a row of the caller's: the Wren Menu button, which
 * shows the main menu, before the sidebar toggle and navigation controls.
 */
export function WindowsBarButtons({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  const addressBar = useAddressBar();
  const active = useTab(useTabShape().active);
  const toggleKeys = useShortcut("toggle-sidebar")?.keys;
  const openMenu = (event: MouseEvent<HTMLButtonElement>) => {
    if (!hasApp) return;
    const rect = event.currentTarget.getBoundingClientRect();
    void menu.showMainMenu(rect.left, rect.bottom + 4).catch(logFailure);
  };
  return (
    <>
      <Button icon={WrenMark} label={strings.menus.app.menu} iconSize={16} onClick={openMenu} />
      <Button
        icon={SidebarIcon}
        label={withKeys(open ? strings.sidebar.buttons.hide : strings.sidebar.buttons.keep, toggleKeys)}
        iconSize={17}
        onClick={onToggle}
      />
      {addressBar === "sidebar" && <Navigation tab={active} className="ml-0.5 gap-0.5" />}
    </>
  );
}
