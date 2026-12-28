// The address field at the top of the sidebar, while the Address Bar setting
// puts it there (features/address/address-bar.ts; atop the page, it is
// page-bar.tsx's): the page's address, which a click edits in the omnibox
// (omnibox.tsx), the extensions pinned to it (or popped out for its popup),
// and the page info button, which opens the page info popover. Each button
// carries the mark Chromium hangs its bubbles off
// (BrowserWindow::name_anchors): a shown extension's popup opens below its
// own button, and the site's bubbles and the rest below page info's. One
// thing hangs off the page info button at a time: Chromium's bubble or the
// popover. The sidebar draws the spaces beside the window's too
// (sidebar.tsx), and only the window's field is `marked`.

import { Search } from "lucide-react";
import type { Ref } from "react";
import { type ExtensionAction, extensions } from "@/ipc";
import { Anchor } from "./anchor";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import { cn } from "@/utils/cn";
import { address, isNewTab } from "@/utils/url";
import { useExtensionActions, useShowing } from "@/stores/browser";
import { useButtonPlaces } from "@/features/window/window-buttons";
import { strings } from "@/strings";
import { ExtensionIcon, PageInfoButton } from "./page-info";
import type { Tab } from "@/stores/space";

export function AddressField({
  tab,
  ref,
  marked,
  onOpenCommandBar
}: {
  tab?: Tab;
  /** Its box, which the omnibox opens over. */
  ref: Ref<HTMLDivElement>;
  /**
   * It carries the marks and the permission prompt: false for the copy on a
   * space beside the window's, or every copy would show the window's prompt.
   */
  marked: boolean;
  /** A click on the address: the omnibox, on it. */
  onOpenCommandBar: () => void;
}) {
  const actions = useExtensionActions();
  // A button is pressed while what it opens is open: one of Chromium's
  // bubbles hanging off its mark.
  const showing = useShowing();
  const { windows } = useButtonPlaces();
  return (
    // Lit while its address is hovered or pressed, as a favourite is; its own
    // buttons light themselves.
    <div
      ref={ref}
      className={cn(
        "no-drag flex h-9 shrink-0 items-center rounded-field bg-fill pr-1 text-fg-2 has-[>[role=button]:hover]:bg-hover has-[>[role=button]:active]:bg-pressed",
        // Off the row the platform's own window buttons are in. Under Wren's
        // bar or, as that hides, the sidebar's row in its place, it starts at
        // the same height, so nothing moves as the setting changes.
        windows === "sidebar" && "mt-0.5"
      )}
    >
      <div
        role="button"
        tabIndex={-1}
        aria-label={strings.address.field.openCommandBar}
        onClick={onOpenCommandBar}
        className="flex min-w-0 flex-1 items-center self-stretch"
      >
        {tab && !isNewTab(tab.url) ? (
          <span className="flex-1 truncate pl-3.25">{address(tab.url)}</span>
        ) : (
          <>
            <Glyph icon={Search} size={12} className="ml-3 shrink-0 glyph-2" />
            <span className="flex-1 truncate pl-2.5 text-fg-3">{strings.address.field.placeholder}</span>
          </>
        )}
      </div>
      {actions
        .filter((action) => action.pinned || action.poppedOut)
        .map((action) => (
          <PinnedAction
            key={action.id}
            action={action}
            marked={marked}
            showing={marked && showing.includes(`extension:${action.id}`)}
          />
        ))}
      <PageInfoButton tab={tab} actions={actions} marked={marked} />
    </div>
  );
}

// A shown extension's button, here and atop the page (page-bar.tsx): a click
// runs it, as in Chrome's toolbar, and a right click is Chromium's menu for
// it, where it is unpinned. One only popped out leaves as its popup closes.
// `marked`: it carries the mark its popup hangs off.
export function PinnedAction({
  action,
  marked,
  showing
}: {
  action: ExtensionAction;
  marked: boolean;
  showing: boolean;
}) {
  return (
    <Anchor name={marked ? `extension:${action.id}` : null}>
      <Button
        label={action.name}
        shape="square"
        pressed={showing}
        onClick={() => extensions.click(action.id)}
        onContextMenu={(event) => {
          event.preventDefault();
          extensions.menu(action.id);
        }}
      >
        <ExtensionIcon action={action} />
      </Button>
    </Anchor>
  );
}
