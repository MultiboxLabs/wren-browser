// A settings window's frame (settings.css): the sidebar of panes, a column
// the window's full height, with the window's buttons at its top and a
// search field under them; and beside it, past a hairline, the pane chosen,
// under its title. Both are see-through to the window's backdrop, one
// material from edge to edge. The whole top bar drags the window except
// for the window controls and the navigation group. A pane can put
// controls at the title bar's end (`PaneToolbar`), over its rows as they
// scroll, out of the blur and fade at their top that would stop Liquid
// Glass there. A page a pane opens, and the pane again on Back, slide in as
// `PageMotion` says (settings.css).

import { createContext, type ReactNode, useContext, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { ScrollArea } from "@/components/ui/scroll-area";
import { onTitleBarContextMenu, WindowControls } from "@/components/window-controls";
import { appWindow, hasApp } from "@/ipc";
import { hasNativeWindowButtons } from "@/state/window";
import { cn } from "@/utils/cn";

// The end of the title bar, where a pane's toolbar goes, once it is drawn.
const ToolbarSlot = createContext<HTMLElement | null>(null);

/** Controls the pane shows at the end of its title bar, such as a search field. */
export function PaneToolbar({ children }: { children: ReactNode }) {
  const slot = useContext(ToolbarSlot);
  return slot && createPortal(children, slot);
}

/** How what shows came in: a page opened from its pane, or its pane on Back out of it. */
export type PageMotion = "push" | "pop";

export function SettingsFrame({
  label,
  search,
  sidebar,
  sidebarFooter,
  navigation,
  title,
  pane,
  motion,
  children
}: {
  /** The sidebar's name, for VoiceOver: the window's. */
  label: string;
  /** Its search field (`SidebarSearch`), which stays as the panes scroll. */
  search: ReactNode;
  sidebar: ReactNode;
  sidebarFooter: ReactNode;
  navigation?: ReactNode;
  title: string;
  /** Which pane or page shows: its rows scroll from the top each time it changes. */
  pane: string;
  /** How it came in, when a page was opened or left. Without it, it shows at once. */
  motion?: PageMotion;
  /** The pane's groups of rows. */
  children: ReactNode;
}) {
  useWindowButtons();
  const nativeButtons = hasNativeWindowButtons();
  const scroller = useRef<HTMLDivElement>(null);
  const [toolbar, setToolbar] = useState<HTMLElement | null>(null);
  useLayoutEffect(() => {
    scroller.current?.scrollTo(0, 0);
  }, [pane]);
  return (
    <div
      data-settings
      className="flex h-full overflow-hidden"
      onContextMenu={(event) => {
        if (event.clientY <= 56) onTitleBarContextMenu(event);
      }}
      onPointerDownCapture={(event) => event.currentTarget.toggleAttribute("data-pointer", true)}
      onKeyDownCapture={(event) => event.currentTarget.removeAttribute("data-pointer")}
    >
      <nav aria-label={label} className="flex w-(--settings-sidebar-width) shrink-0 flex-col">
        {/* Leave room for movable native window buttons above the search field on macOS. */}
        <div
          className={cn(
            "drag shrink-0 px-(--settings-sidebar-padding) pb-(--settings-sidebar-padding)",
            nativeButtons ? "pt-(--settings-header-height)" : "pt-3"
          )}
        >
          {search}
        </div>
        <div data-bounces="" className="settings-scroll min-h-0 flex-1">
          <div className="settings-list">{sidebar}</div>
        </div>
        {sidebarFooter}
      </nav>
      <div className="relative isolate min-w-0 flex-1">
        <PaneBlur />
        {/* Its 36px controls, the navigation's and a pane's toolbar's, sit as
            far from its sides as from its top: (52px - 36px) / 2. */}
        <header
          className={cn(
            "drag pointer-events-none absolute inset-x-0 top-0 z-1 flex h-(--settings-header-height) items-center gap-2.5 pb-(--settings-pane-top)",
            nativeButtons ? "px-2" : "pr-0 pl-2"
          )}
        >
          {navigation && <div className="pointer-events-auto flex shrink-0">{navigation}</div>}
          <h1
            key={pane}
            data-settings-title
            data-page-motion={motion}
            className="truncate text-(length:--settings-title) font-semibold"
          >
            {title}
          </h1>
          <div
            ref={setToolbar}
            className={cn("pointer-events-auto ml-auto flex shrink-0 items-center", !nativeButtons && "pr-2")}
          />
          {!nativeButtons && (
            <WindowControls maximizable={false} className="pointer-events-auto h-(--settings-title-bar) self-start" />
          )}
        </header>
        {/* The rows scroll under the title bar, and their scrollbar starts
            below it and ends where the window's corner starts to curve. */}
        <ScrollArea
          className="isolate h-full"
          viewportClassName="settings-pane size-full"
          viewportRef={scroller}
          scrollbarTop="var(--settings-header-height)"
          scrollbarBottom="var(--window-corner)"
        >
          <main key={pane} data-page-motion={motion} className="settings-list flex flex-col gap-(--settings-group-gap)">
            <ToolbarSlot value={toolbar}>{children}</ToolbarSlot>
          </main>
        </ScrollArea>
      </div>
    </div>
  );
}

// Blur the pane's own pixels. A masked backdrop-filter turns off Liquid
// Glass throughout the window. Soften the bottom of the strip and use it
// to mix the blurred rows with the original, keeping their combined opacity.
function PaneBlur() {
  return (
    <svg aria-hidden width="0" height="0" className="absolute">
      <filter id="settings-pane-blur" x="0" y="0" width="100%" height="100%" colorInterpolationFilters="sRGB">
        <feFlood height="43" />
        <feGaussianBlur stdDeviation="0 7" height="64" result="strip" />
        <feGaussianBlur in="SourceGraphic" stdDeviation="1.7" height="64" result="blurred" />
        <feComposite in="blurred" in2="strip" operator="in" result="soft" />
        <feComposite in="SourceGraphic" in2="strip" operator="out" result="sharp" />
        <feComposite in="soft" in2="sharp" operator="arithmetic" k2="1" k3="1" />
      </filter>
    </svg>
  );
}

// Puts the window's buttons at the sidebar's top, where the
// platform's stylesheet says (--settings-buttons-*).
function useWindowButtons() {
  useEffect(() => {
    if (!hasApp || !hasNativeWindowButtons()) return;
    const style = getComputedStyle(document.documentElement);
    const at = (name: string) => parseFloat(style.getPropertyValue(name));
    appWindow.setButtons([at("--settings-buttons-x"), at("--settings-buttons-y")]).catch(() => {});
  }, []);
}
