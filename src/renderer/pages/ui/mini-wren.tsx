// Mini Wren, a small window for one page, with no sidebar: a page's popup
// (a sign-in, a payment), an extension's popup window, an app's window, a
// link from another app, or New Mini Wren. Its toolbar is its title bar:
// the window's buttons (on Windows, in a row above the rest, after the page's
// icon and title), back and forward once the page has somewhere to go, a
// field with the page's address, and a button that moves the page to a tab
// of a window the user browses in (⌘O, File's Open as Tab), with a menu
// beside it of every space to move it to instead. Then the page, edge to
// edge. A click on the address, Open Command Bar or New Tab opens the omnibox
// for the page, in the middle of the window. A page the button moves to
// another profile asks first (components/window/profile-move-dialog.tsx). The
// window is light or dark as the system is.
//
// On the New Tab page, as an empty one opens, it is the omnibox alone
// instead, filling the window, which the app draws with no buttons
// (windows/mini_wren/mod.rs). A press that moves on the omnibox's background
// moves the window. What is chosen opens in its page, and once the page has
// left the New Tab page, the toolbar and the page come back. Until then the
// omnibox stays, for another choice, as what was chosen may not leave it: the
// New Tab page itself, a download or another app's link. Closing the omnibox
// closes the window: Escape, or its close button. ⌘W closes the window too,
// and so does going to another window or app. A dialog over the window
// takes the omnibox away, and it opens afresh once the dialog has closed.

import { ChevronDown, ChevronLeft, ChevronRight } from "lucide-react";
import { useEffect } from "react";
import { ReloadButton } from "@/components/address/navigation";
import { PageInfoButton } from "@/components/address/page-info";
import { Favicon } from "@/components/icons/favicon";
import { Omnibox } from "@/components/omnibox/omnibox";
import { useShownOmnibox } from "@/components/omnibox/shown";
import { WINDOW_BUTTONS } from "@/components/window/native-buttons";
import { SpaceIcon } from "@/components/space/space-icon";
import { TabView } from "@/components/tab-view/tab-view";
import { Button } from "@/components/ui/button";
import { Keycap } from "@/components/ui/keycap";
import { Menu, type MenuItem } from "@/components/ui/menu";
import { ProfileMoveDialog } from "@/components/window/profile-move-dialog";
import { QuitDialog } from "@/components/window/quit-dialog";
import { BrowserToast } from "@/components/window/toast";
import { onTitleBarContextMenu, WindowControls } from "@/components/window/window-controls";
import { appWindow, browser, type BrowserTab, hasApp, type WindowMiniWren } from "@/ipc";
import { useBrowser, useTabShape } from "@/state/browser";
import { useShortcut } from "@/state/shortcuts";
import { useSpace } from "@/state/space";
import { useMiniWrenTheme, useShowWindow, useWindowBlocked, useWindowOnNewTabPage } from "@/state/window";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";
import { formatKeys } from "@/utils/shortcut";
import { address, isNewTab } from "@/utils/url";

export function MiniWrenWindow({ miniWren }: { miniWren: WindowMiniWren }) {
  const { space } = useSpace();
  useMiniWrenTheme(space);
  // Drawn only once the app has said which it is, so it never shows as the
  // other first.
  const onNewTabPage = useWindowOnNewTabPage();
  useShowWindow(onNewTabPage !== undefined);
  useWindowButtons(onNewTabPage);
  if (onNewTabPage === undefined) return null;
  return onNewTabPage ? <NewTabOmnibox /> : <PageWithToolbar miniWren={miniWren} />;
}

// On the New Tab page: the omnibox, filling the window. What it opens loads
// in the page, and the app then draws the toolbar and the page instead. It
// stays open as what was chosen opens, so it is done only as it closes.
function NewTabOmnibox() {
  const blocked = useWindowBlocked();
  const close = () => {
    appWindow.close().catch(logFailure);
  };
  return (
    <div data-scheme="system" inert={blocked} className="relative h-full">
      {!blocked && <Omnibox target="current" place="window" onDone={close} />}
      <QuitDialog />
    </div>
  );
}

// The toolbar, and the page under it.
function PageWithToolbar({ miniWren }: { miniWren: WindowMiniWren }) {
  const { space } = useSpace();
  const { current, fullScreen } = useBrowser();
  const { id } = useTabShape();
  const shown = fullScreen ?? current;
  // What is chosen in the omnibox opens in the page's place. A dialog over
  // the window closes it, as in a browser window.
  const omnibox = useShownOmnibox(null, id !== null);
  const blocked = useWindowBlocked();
  useEffect(() => {
    if (blocked) omnibox.done();
  }, [blocked]);
  // The space its page goes to, while that is the one the window takes its
  // colour from. The app finds another if it has gone
  // (windows/mini_wren/as_tab.rs), which the button does not name.
  const target = miniWren.space !== null && space.id === miniWren.space ? space.name : strings.common.app.name;

  return (
    <div data-scheme="system" inert={blocked} className="relative flex h-full flex-col">
      {!fullScreen && (
        <Toolbar
          tab={current}
          target={target}
          onOpenCommandBar={miniWren.address ? () => omnibox.toggle("current") : undefined}
        />
      )}
      {/* Placed from below the toolbar where the window's Close is at its
          right (Windows), and from the window's top otherwise. */}
      <div className={cn(!hasNativeWindowButtons() && "relative")}>
        <BrowserToast />
      </div>
      <main className="flex min-h-0 flex-1">
        <TabView active={shown?.id ?? null} fullScreen={fullScreen !== undefined} bare />
      </main>
      <QuitDialog />
      <ProfileMoveDialog />
      {omnibox.shown && (
        <Omnibox
          key={omnibox.shown.key}
          target={omnibox.shown.target}
          place={omnibox.shown.place}
          onDone={omnibox.done}
        />
      )}
    </div>
  );
}

// Puts the window's buttons at the toolbar's left, as far in from the
// window's top and left as the sidebar has them, which is the middle of the
// toolbar's height. On the New Tab page it has none: its omnibox has a
// button that closes it.
function useWindowButtons(onNewTabPage: boolean | undefined) {
  useEffect(() => {
    if (!hasApp || !hasNativeWindowButtons() || onNewTabPage === undefined) return;
    appWindow.setButtons(onNewTabPage ? null : [WINDOW_BUTTONS.inset, WINDOW_BUTTONS.inset]);
  }, [onNewTabPage]);
}

// The window's title bar, with the window's blur showing through it. A
// press that misses its controls moves the window. On macOS it leaves the
// window's buttons their room at its left, and as much again after them as
// there is before. On Windows they are in a caption row above it, so the
// address keeps the window's whole width. The app makes the window as much
// taller than the page asked as this is (TOOLBAR and CAPTION,
// windows/mini_wren/mod.rs), so change them together.
function Toolbar({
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

// Open, which moves the page to a tab, with its shortcut after the space it
// names, and beside it, joined to it, a menu of every space to move it to
// instead, of any profile, in the user's order. A private page stays in its
// profile, so it has no menu.
function OpenButton({ disabled, target }: { disabled: boolean; target: string }) {
  const { spaces, profile } = useSpace();
  const openKeys = useShortcut("open-as-tab")?.keys;
  const items: MenuItem<string>[] = spaces.map((space) => ({
    id: String(space.id),
    label: space.name,
    mark: <SpaceIcon icon={space.icon} size={14} />
  }));
  const open = (space: number | null) => void appWindow.openAsTab(space).catch(logFailure);
  const choosing = !profile?.offTheRecord && items.length > 0;
  return (
    <div className="no-drag flex shrink-0 gap-px">
      <Button
        variant="filled"
        disabled={disabled}
        onClick={() => open(null)}
        className={cn("gap-1 rounded-mini-wren-bar px-2 text-fg-2", choosing && "rounded-r-none")}
      >
        {strings.miniWren.toolbar.openIn({ target: <span className="font-semibold text-fg">{target}</span> })}
        {openKeys && <Keycap>{formatKeys(openKeys)}</Keycap>}
      </Button>
      {choosing && (
        <Menu
          disabled={disabled}
          trigger={
            <Button
              variant="filled"
              icon={ChevronDown}
              iconSize={14}
              label={strings.miniWren.toolbar.openInAnotherSpace}
              className="w-5.5 rounded-l-none rounded-r-mini-wren-bar"
            />
          }
          items={items}
          onSelect={(id) => open(Number(id))}
          align="end"
        />
      )}
    </div>
  );
}

// Back and forward, as plain chevrons, which suit a bar this small. Back
// shows once the page has somewhere to go back or forward, and forward only
// while it can go forward, to save room in the toolbar.
function History({ tab }: { tab: BrowserTab }) {
  return (
    <div className="flex shrink-0">
      <Button
        icon={ChevronLeft}
        iconSize={18}
        label={strings.address.navigation.back}
        disabled={!tab.canGoBack}
        onClick={() => browser.back()}
      />
      {tab.canGoForward && (
        <Button
          icon={ChevronRight}
          iconSize={18}
          label={strings.address.navigation.forward}
          onClick={() => browser.forward()}
        />
      )}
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
