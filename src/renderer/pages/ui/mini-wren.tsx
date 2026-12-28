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
// another profile asks first (features/window/profile-move-dialog.tsx). The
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

import { MiniWrenToolbar } from "@/features/mini-wren/toolbar";
import { Omnibox } from "@/features/omnibox/omnibox";
import { useShownOmnibox } from "@/features/omnibox/shown";
import { WindowOmnibox } from "@/features/omnibox/window-omnibox";
import { useShownSpace } from "@/features/space/space-provider";
import { TabView } from "@/features/tab-view/tab-view";
import { useNativeButtonsInMiniWren } from "@/features/window/native-buttons";
import { ProfileMoveDialog } from "@/features/window/profile-move-dialog";
import { QuitDialog } from "@/features/window/quit-dialog";
import { useMiniWrenTheme } from "@/features/window/theme";
import { BrowserToast } from "@/features/window/toast";
import { useShowWindow } from "@/hooks/use-show-window";
import { appWindow, type WindowMiniWren } from "@/ipc";
import { useBrowser, useTabShape } from "@/stores/browser";
import { useWindowBlocked, useWindowOnNewTabPage } from "@/stores/window";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { hasNativeWindowButtons } from "@/utils/platform";

export function MiniWrenWindow({ miniWren }: { miniWren: WindowMiniWren }) {
  const space = useShownSpace();
  useMiniWrenTheme(space);
  // Drawn only once the app has said which it is, so it never shows as the
  // other first.
  const onNewTabPage = useWindowOnNewTabPage();
  useShowWindow(onNewTabPage !== undefined);
  useNativeButtonsInMiniWren(onNewTabPage);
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
  const space = useShownSpace();
  const { current, fullScreen } = useBrowser();
  const { id } = useTabShape();
  const shown = fullScreen ?? current;
  // What is chosen in the omnibox opens in the page's place.
  const omnibox = useShownOmnibox(null, id !== null);
  const blocked = useWindowBlocked();
  // The space its page goes to, while that is the one the window takes its
  // colour from. The app finds another if it has gone
  // (windows/mini_wren/as_tab.rs), which the button does not name.
  const target = miniWren.space !== null && space.id === miniWren.space ? space.name : strings.common.app.name;

  return (
    <div data-scheme="system" inert={blocked} className="relative flex h-full flex-col">
      {!fullScreen && (
        <MiniWrenToolbar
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
      <WindowOmnibox omnibox={omnibox} />
    </div>
  );
}
