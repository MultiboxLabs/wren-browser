import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import type { MouseEvent } from "react";
import { hasApp, menu } from "@/ipc";
import { Navigation } from "@/components/address/navigation";
import { SidebarIcon, WrenMark } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { useHoldUntil } from "@/components/ui/hold";
import { SpaceBackground } from "@/components/space-background";
import { onTitleBarContextMenu, WindowControls } from "@/components/window-controls";
import { useAddressBar } from "@/state/address-bar";
import { useTab, useTabShape } from "@/state/browser";
import { useShortcut } from "@/state/shortcuts";
import type { Space } from "@/state/space";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { EASE_SLIDE } from "@/utils/motion";
import { withKeys } from "@/utils/shortcut";
import { CAPTION_HEIGHT, useCaptionHover } from "./window-caption-hover";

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

// How far below the bar its shadow is drawn, past what unveils it.
const SHADOW_REACH = 32;

/**
 * The caption bar that hides by itself: out over the page while the window's
 * top edge is pointed at, so the page keeps its size and place, with the
 * window's buttons alone, as Wren's are in the sidebar meanwhile. `left`: the
 * right edge of the sidebar beside it, 0 with none. `enabled`: false while
 * nothing may bring it out (a page full screen).
 *
 * It is unveiled downwards, its buttons in place from the start, as Snap
 * Layouts' overlay is laid where Maximise is when it is first drawn
 * (window-controls.tsx). Away, it is not in the page at all: a drag region
 * clipped out of sight would still move the window (index.css).
 */
export function AutoHideCaptionBar({
  left,
  enabled,
  space,
  toward
}: {
  left: number;
  enabled: boolean;
  space: Space;
  toward: Space | null;
}) {
  const { over, enter, leave, edge } = useCaptionHover({ left, enabled });
  const still = useReducedMotion();
  const veiled = { clipPath: "inset(0px 0px 100% 0px)" };
  return (
    <>
      {/* Where the pointer brings it out, with no app to watch it (state/edge-hover.ts). */}
      {!hasApp && enabled && (
        <div className="no-drag absolute top-0 right-0 z-30" style={{ left, height: edge }} onPointerEnter={enter} />
      )}
      <AnimatePresence>
        {over && enabled && (
          <motion.header
            initial={veiled}
            animate={{ clipPath: `inset(0px 0px -${SHADOW_REACH}px 0px)` }}
            exit={veiled}
            transition={{ duration: still ? 0 : 0.15, ease: EASE_SLIDE }}
            onContextMenu={onTitleBarContextMenu}
            onPointerLeave={leave}
            style={{ left, height: CAPTION_HEIGHT }}
            // Over the toasts, which would cover its buttons.
            className="floating-panel floating-caption drag absolute top-0 right-0 z-30 flex justify-end"
          >
            <SpaceBackground space={space} toward={toward} material className="absolute inset-0" />
            <WindowControls className="relative h-full" />
          </motion.header>
        )}
      </AnimatePresence>
    </>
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
