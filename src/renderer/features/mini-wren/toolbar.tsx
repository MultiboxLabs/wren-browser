import { ChevronLeft, ChevronRight } from "lucide-react";
import { Favicon } from "@/components/icons/favicon";
import { ReloadButton, WayButton } from "@/features/address/navigation";
import { PageInfoButton } from "@/features/address/page-info";
import { onTitleBarContextMenu, WindowControls } from "@/features/window/window-controls";
import type { BrowserTab } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { hasNativeWindowButtons } from "@/utils/platform";
import { address, isNewTab } from "@/utils/url";
import { OpenButton } from "./open-button";

/**
 * The window's title bar, with the window's blur showing through it. A
 * press that misses its controls moves the window. On macOS it leaves the
 * window's buttons their room at its left, and as much again after them as
 * there is before. On Windows they are in a caption row above it, so the
 * address keeps the window's whole width. The app makes the window as much
 * taller than the page asked as this is (TOOLBAR and CAPTION,
 * windows/mini_wren/mod.rs), so change them together.
 */
export function MiniWrenToolbar({
  tab,
  target,
  onOpenCommandBar
}: {
  tab?: BrowserTab;
  /** Where the page goes, as the button names it: a space, or Wren. */
  target: string;
  /** A click on the address, in a Mini Wren that shows one: the omnibox for the page. */
  onOpenCommandBar?: () => void;
}) {
  const nativeButtons = hasNativeWindowButtons();
  return (
    <header onContextMenu={onTitleBarContextMenu} className="drag shrink-0 border-b border-separator">
      {!nativeButtons && <Caption tab={tab} />}
      <div
        className={cn(
          // 40px with the header's hairline.
          "flex h-[39px] items-center gap-1.5 pr-1.5",
          nativeButtons ? "pl-[calc(var(--window-buttons)+12px)]" : "pl-1.5"
        )}
      >
        {(tab?.canGoBack || tab?.canGoForward) && <History tab={tab} />}
        <AddressField tab={tab} onOpenCommandBar={onOpenCommandBar} />
        <OpenButton disabled={!tab} target={target} />
      </div>
    </header>
  );
}

// The row atop the toolbar on Windows, as its title bars are: the page's icon
// and title at the left, and the window's buttons at the right.
function Caption({ tab }: { tab?: BrowserTab }) {
  return (
    <div className="flex h-8 items-center gap-2 pl-3">
      {tab && (
        <>
          <Favicon url={tab.url} icon={tab.favicon} />
          <span className="min-w-0 truncate text-subtitle text-fg">{tab.title}</span>
        </>
      )}
      <div className="flex-1" />
      <WindowControls />
    </div>
  );
}

// Back and forward, as plain chevrons, which suit a bar this small. Back
// shows once the page has somewhere to go back or forward, and forward only
// while it can go forward, to save room in the toolbar.
function History({ tab }: { tab: BrowserTab }) {
  return (
    <div className="flex shrink-0">
      <WayButton way="back" tab={tab} icon={ChevronLeft} iconSize={18} />
      {tab.canGoForward && <WayButton way="forward" tab={tab} icon={ChevronRight} iconSize={18} />}
    </div>
  );
}

// Where the page is: page info, which the site's bubbles hang off, the
// page's host in the field's middle, and reload. Its two sides are as wide,
// so the text is in the middle. It is lit while the address is hovered or
// pressed, as the sidebar's field is. A Mini Wren that shows no address
// (`onOpenCommandBar` is undefined) has its page's title there, and no page info.
function AddressField({ tab, onOpenCommandBar }: { tab?: BrowserTab; onOpenCommandBar?: () => void }) {
  const url = tab && !isNewTab(tab.url) ? tab.url : "";
  return (
    <div className="no-drag flex h-7 min-w-0 flex-1 items-center rounded-mini-wren-bar bg-fill px-0.5 text-fg-2 has-[>[role=button]:hover]:bg-hover has-[>[role=button]:active]:bg-pressed">
      <div className="flex size-6 shrink-0">
        {onOpenCommandBar && (
          <PageInfoButton tab={tab} miniWren iconSize={16} className="size-6 rounded-mini-wren-field" />
        )}
      </div>
      {onOpenCommandBar ? (
        <div
          role="button"
          tabIndex={-1}
          aria-label={strings.address.field.openCommandBar}
          title={url || undefined}
          onClick={onOpenCommandBar}
          className="flex min-w-0 flex-1 items-center justify-center self-stretch px-1"
        >
          <span className="truncate">{url ? address(url) : tab?.title}</span>
        </div>
      ) : (
        <span className="min-w-0 flex-1 truncate px-1 text-center">{tab?.title}</span>
      )}
      <ReloadButton loading={tab?.loading ?? false} className="size-6 rounded-mini-wren-field" />
    </div>
  );
}
