// A settings window's frame (settings.css): the sidebar of panes, with a
// search field at its top, and beside it the pane chosen, under its title.
// A pane can put controls at its title's end (`PaneToolbar`). A page a pane
// opens, and the pane again on Back, slide in as `PageMotion` says
// (settings.css). The sidebar, the title, its toolbar and the scrolling rows
// are the same on every platform, and only where the title bar goes differs:
//
// - macOS: the sidebar is a column the window's full height, with the
//   window's buttons at its top above the search field; and past a hairline,
//   the pane, whose title bar floats over its rows as they scroll, out of
//   the blur and fade at their top that would stop Liquid Glass there. Both
//   are see-through to the window's backdrop, one material from edge to
//   edge. The whole top bar drags the window except for the window controls
//   and the navigation group.
// - Windows: a title bar across the top with Back and Forward, the window's
//   name and its buttons, as WinUI 3 draws a window with a navigation pane;
//   under it, the sidebar on the window's Mica and the pane on a layer of
//   its own, its title staying put over its rows.

import { createContext, type ReactNode, useContext, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { WrenMark } from "@/components/icons/icons";
import { ScrollArea } from "@/components/ui/scroll-area";
import { onTitleBarContextMenu, WindowControls } from "@/components/window/window-controls";
import { appWindow, hasApp } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";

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
  const scroller = useRef<HTMLDivElement>(null);
  const [toolbar, setToolbar] = useState<HTMLElement | null>(null);
  useLayoutEffect(() => {
    scroller.current?.scrollTo(0, 0);
  }, [pane]);
  // Where the platform puts no buttons of its own on the window, the frame
  // draws a title bar for them, and Back and Forward go there too.
  const ownTitleBar = !hasNativeWindowButtons();

  const heading = (
    <>
      <h1
        key={pane}
        data-settings-title
        data-page-motion={motion}
        className="truncate text-(length:--settings-title) font-semibold"
      >
        {title}
      </h1>
      <div ref={setToolbar} className="pointer-events-auto ml-auto flex shrink-0 items-center" />
    </>
  );

  const body = (
    <>
      <nav aria-label={label} className="flex w-(--settings-sidebar-width) shrink-0 flex-col">
        {/* On macOS, room above the search field for the window's buttons (--settings-nav-top). */}
        <div className="settings-nav-top drag shrink-0 px-(--settings-sidebar-padding) pt-(--settings-nav-top) pb-(--settings-sidebar-padding)">
          {search}
        </div>
        <div data-bounces="" className="settings-scroll min-h-0 flex-1">
          <div className="settings-list">{sidebar}</div>
        </div>
        {sidebarFooter}
      </nav>
      <div className="settings-content relative isolate flex min-w-0 flex-1 flex-col">
        {ownTitleBar ? (
          // Its title's letters as far from the layer's top as from its start.
          <header className="flex shrink-0 items-center gap-3 px-(--settings-pane-padding) pt-5 pb-4">{heading}</header>
        ) : (
          <>
            <PaneBlur />
            {/* Its 36px controls, the navigation's and a pane's toolbar's, sit as
                far from its sides as from its top: (52px - 36px) / 2. */}
            <header className="drag pointer-events-none absolute inset-x-0 top-0 z-1 flex h-(--settings-header-height) items-center gap-2.5 px-2 pb-(--settings-pane-top)">
              {navigation && <div className="pointer-events-auto flex shrink-0">{navigation}</div>}
              {heading}
            </header>
          </>
        )}
        {/* The rows' scrollbar starts below the title bar and ends where the
            window's corner starts to curve. */}
        <ScrollArea
          className="isolate min-h-0 flex-1"
          viewportClassName="settings-pane size-full"
          viewportRef={scroller}
          scrollbarTop="var(--settings-scrollbar-top)"
          scrollbarBottom="var(--window-corner)"
        >
          <main key={pane} data-page-motion={motion} className="settings-list flex flex-col gap-(--settings-group-gap)">
            <ToolbarSlot value={toolbar}>{children}</ToolbarSlot>
          </main>
        </ScrollArea>
      </div>
    </>
  );

  return (
    <div
      data-settings
      className={cn("flex h-full overflow-hidden", ownTitleBar && "flex-col")}
      onPointerDownCapture={(event) => event.currentTarget.toggleAttribute("data-pointer", true)}
      onKeyDownCapture={(event) => event.currentTarget.removeAttribute("data-pointer")}
    >
      {ownTitleBar ? (
        <>
          <TitleBar navigation={navigation} />
          <div className="flex min-h-0 flex-1">{body}</div>
        </>
      ) : (
        body
      )}
    </div>
  );
}

// The title bar across the window's top where it draws its own buttons
// (window-controls.tsx): Back and Forward, the wren and the window's name,
// and the buttons at its end, the bar's full height. Back's arrow sits over
// the panes' icons (settings.css). It drags the window, and a right-click
// opens the window's menu.
function TitleBar({ navigation }: { navigation?: ReactNode }) {
  return (
    <div
      onContextMenu={onTitleBarContextMenu}
      className="settings-title-bar drag flex h-(--settings-title-bar) shrink-0 items-center"
    >
      {navigation}
      <span className="settings-title-bar-label flex items-center gap-2.5 pl-3">
        <WrenMark size={16} />
        {strings.settings.window.title}
      </span>
      <WindowControls className="ml-auto h-full" />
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
    appWindow.setButtons([at("--settings-buttons-x"), at("--settings-buttons-y")]).catch(logFailure);
  }, []);
}
