// The bar across a browser window's top, where it has one
// (features/window/window-buttons.ts), with the window's buttons: Wren's at
// its right on Windows (window-controls.tsx), and the platform's own at its
// left on macOS (native-buttons.ts). It is always there, with Wren's own
// buttons too where there is a sidebar (`CaptionBar`), or, as Auto-Hide
// Window Top Bar in Settings says, out only as the window's top edge is
// pointed at (`AutoHideCaptionBar`), with Wren's in the sidebar's top row.
// Where the page's address bar has the window's buttons, there is none
// (page-controls.tsx).

import { motion, useTransform } from "motion/react";
import type { MouseEvent, ReactNode } from "react";
import { Navigation } from "@/features/address/navigation";
import { SidebarIcon, WrenMark } from "@/components/icons/icons";
import { Button } from "@/components/ui/button";
import { useHoldUntil } from "@/components/ui/hold";
import { hasApp, menu } from "@/ipc";
import { useAddressBar } from "@/features/address/address-bar";
import { useTab, useTabShape } from "@/stores/browser";
import { useShortcut } from "@/stores/shortcuts";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";
import { withKeys } from "@/utils/shortcut";
import { type AutoHideCaption, CAPTION_HEIGHT } from "./auto-hide-caption";
import { onTitleBarContextMenu, WindowControls } from "./window-controls";

// WinUI 3 caption strip (40px, matching Wren's original header row): 28px
// buttons with equal 6px top, left, and bottom margins, with full-height
// (40px) Windows caption controls on the right. The platform's own buttons, if
// it has them, have their room at the left (`--window-buttons`).
export function CaptionBar({ children }: { children?: ReactNode }) {
  return (
    <header
      id="top-bar"
      onContextMenu={onTitleBarContextMenu}
      className={cn(
        "drag flex h-10 shrink-0 items-center gap-1",
        hasNativeWindowButtons() ? "pl-[calc(var(--window-buttons)+12px)]" : "pl-1.5"
      )}
    >
      {children}
      <div className="flex-1" />
      <WindowControls className="h-full" />
    </header>
  );
}

/**
 * The caption bar that hides by itself (auto-hide-caption.ts), with the
 * window's buttons alone, as Wren's are in the sidebar meanwhile. It draws no
 * background: it is on the window, in a row as tall as it is out, which pushes
 * the view area down.
 *
 * It is unveiled downwards, its buttons in place from the start, as Snap
 * Layouts' overlay is laid where Maximise is when it is first drawn
 * (window-controls.tsx). Away, it is not in the page at all: a drag region
 * clipped out of sight would still move the window (index.css).
 */
export function AutoHideCaptionBar({ caption }: { caption: AutoHideCaption }) {
  const { reach, present, left, edge, enter, leave } = caption;
  const clipPath = useTransform(() => `inset(0px 0px ${CAPTION_HEIGHT - reach.get()}px 0px)`);
  return (
    <>
      {/* Where the pointer brings it out, with no app to watch it (features/window/edge-hover.ts). */}
      {!hasApp && (
        <div className="no-drag absolute top-0 right-0 z-10" style={{ left, height: edge }} onPointerEnter={enter} />
      )}
      {present && (
        <motion.div id="top-bar" style={{ height: reach }} className="relative shrink-0">
          <motion.header
            onContextMenu={onTitleBarContextMenu}
            onPointerLeave={leave}
            style={{ height: CAPTION_HEIGHT, clipPath }}
            className="drag absolute inset-x-0 top-0 flex justify-end"
          >
            <WindowControls className="h-full" />
          </motion.header>
        </motion.div>
      )}
    </>
  );
}

/**
 * Wren's own buttons, in a row of the caller's: the Wren Menu button, which
 * shows the main menu, before the sidebar toggle and navigation controls.
 */
export function BarButtons({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  const addressBar = useAddressBar();
  const active = useTab(useTabShape().active);
  const toggleKeys = useShortcut("toggle-sidebar")?.keys;
  // The main menu holds the floating sidebar out until it closes.
  const holdUntil = useHoldUntil();
  const openMenu = (event: MouseEvent<HTMLButtonElement>) => {
    if (!hasApp) return;
    const rect = event.currentTarget.getBoundingClientRect();
    holdUntil(menu.showMainMenu(rect.left, rect.bottom + 4)).catch(logFailure);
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
