// A settings window's frame (settings.css): the sidebar of panes, a column
// the window's full height, with the window's buttons at its top and a
// search field under them; and beside it, past a hairline, the pane chosen,
// under its title. Both are see-through to the window's backdrop, one
// material from edge to edge. The whole top bar drags the window except
// for the window controls and the navigation group. A page a pane opens,
// and the pane again on Back, slide in as `PageMotion` says (settings.css).

import { type ReactNode, useEffect, useLayoutEffect, useRef } from "react";
import { ScrollArea } from "@/components/ui/scroll-area";
import { appWindow, hasApp } from "@/ipc";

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
  const scroller = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    scroller.current?.scrollTo(0, 0);
  }, [pane]);
  return (
    <div
      data-settings
      className="flex h-full overflow-hidden"
      onPointerDownCapture={(event) => event.currentTarget.toggleAttribute("data-pointer", true)}
      onKeyDownCapture={(event) => event.currentTarget.removeAttribute("data-pointer")}
    >
      <nav aria-label={label} className="flex w-(--settings-sidebar-width) shrink-0 flex-col">
        {/* Leave room for the window buttons above the search field. */}
        <div className="drag shrink-0 px-(--settings-sidebar-padding) pt-(--settings-header-height) pb-(--settings-sidebar-padding)">
          {search}
        </div>
        <div data-bounces="" className="settings-scroll min-h-0 flex-1">
          <div className="settings-list">{sidebar}</div>
        </div>
        {sidebarFooter}
      </nav>
      <div className="relative isolate min-w-0 flex-1">
        <PaneBlur />
        <header className="drag pointer-events-none absolute inset-x-0 top-0 z-1 flex h-(--settings-header-height) items-center gap-2.5 pr-(--settings-pane-padding) pb-(--settings-pane-top) pl-2">
          {navigation && <div className="pointer-events-auto flex shrink-0">{navigation}</div>}
          <h1
            key={pane}
            data-settings-title
            data-page-motion={motion}
            className="truncate text-(length:--settings-title) font-semibold"
          >
            {title}
          </h1>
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
            {children}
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
    if (!hasApp) return;
    const style = getComputedStyle(document.documentElement);
    const at = (name: string) => parseFloat(style.getPropertyValue(name));
    appWindow.setButtons([at("--settings-buttons-x"), at("--settings-buttons-y")]).catch(() => {});
  }, []);
}
