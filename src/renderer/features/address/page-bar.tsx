// The address bar atop a page, in its card, as a toolbar: back, forward and
// reload at its left, the page's host in its middle, which a click edits in
// the omnibox, and at its right the extensions pinned to it, then page info,
// then, atop one of several pages side by side, a button that closes its tab.
// On a canvas, a grip at its very left drags the page (canvas/lift.ts). A
// hairline parts it from the page, whose top's colour it takes unless Match
// Page Colour is off, with text and icons that read on it
// (features/address/ink.ts). It shows while the Address Bar setting puts the
// address atop the page, atop each side of a split, or each page of a canvas
// (tab-slot.tsx). Only the active tab's bar carries Chromium's marks
// (field.tsx). The omnibox it opens is the one in the middle of the window,
// not one over the bar. Where the window has no top bar, this is its title
// bar, and the window's buttons are over its end (window/page-controls.tsx).

import { GripVertical, Search } from "lucide-react";
import { useRef } from "react";
import { CloseIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import type { Grip } from "@/features/tab-view/placement";
import { ControlsRoom } from "@/features/window/page-controls";
import { onTitleBarContextMenu } from "@/features/window/window-controls";
import { browser, type BrowserTab } from "@/ipc";
import { useExtensionActions, useShowing } from "@/stores/browser";
import { useButtonPlaces } from "@/features/window/window-buttons";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { address, isNewTab } from "@/utils/url";
import { barInk } from "./bar-ink";
import { PinnedAction } from "./field";
import { Navigation } from "./navigation";
import { PageInfoButton } from "./page-info";

export function PageAddressBar({
  tab,
  active,
  closable,
  grip,
  topColour,
  underButtons,
  onOpenCommandBar
}: {
  tab: BrowserTab;
  /** Its tab is the active one, which page info, the extensions and the omnibox act on, and its bar carries Chromium's marks. */
  active: boolean;
  /** Its tab is one of several side by side, a split's or a canvas's, and has a button that closes it alone. */
  closable: boolean;
  /** With it, the tab is dragged by a grip on the bar. */
  grip?: Grip;
  /** The colour along its page's top, as "#rrggbb"; null while it has none, and the bar follows the space. */
  topColour: string | null;
  /** The window's buttons are over its end. */
  underButtons: boolean;
  /** A click on the address, once its tab is the active one: the omnibox for it. */
  onOpenCommandBar: () => void;
}) {
  const actions = useExtensionActions();
  // A button is pressed while one of Chromium's bubbles hangs off its mark.
  const showing = useShowing();
  const shown = actions.filter((action) => action.pinned || (active && action.poppedOut));
  const url = isNewTab(tab.url) ? "" : tab.url;
  // A press anywhere on it makes its tab the active one of those shown first,
  // as a press on its page does, so its buttons act on its own tab. All but
  // the close button, which names its tab and needs no tab made active.
  const close = useRef<HTMLButtonElement>(null);
  const activate = () => (active ? Promise.resolve(null) : browser.activate(tab.id));
  const titleBar = useButtonPlaces().windows === "page";
  return (
    // A handle for the window, as a toolbar is, where a press misses its
    // buttons and its address.
    <header
      onPointerDownCapture={(event) => {
        if (!(event.target instanceof Node && close.current?.contains(event.target))) void activate().catch(logFailure);
      }}
      onContextMenu={titleBar ? onTitleBarContextMenu : undefined}
      {...barInk(topColour)}
      className="page-bar drag flex h-page-bar shrink-0 items-center gap-1 border-b border-page-bar-edge bg-page-bar px-1.5"
    >
      {/* Its two sides as wide, so the host is in the bar's middle while
          both have room. */}
      <div className="flex flex-1 basis-0">
        {grip && (
          <span {...grip} className="no-drag flex touch-none">
            <Button
              icon={GripVertical}
              iconSize={14}
              shape="none"
              label={strings.address.field.moveTab}
              className="grid h-7 w-4 cursor-grab place-items-center active:cursor-grabbing rounded-control"
            />
          </span>
        )}
        <Navigation tab={tab} className="gap-1" />
      </div>
      {/* The host alone, the whole address in its tooltip; lit while hovered or pressed. */}
      <div
        role="button"
        tabIndex={-1}
        aria-label={strings.address.field.openCommandBar}
        title={url || undefined}
        onClick={() => activate().then(onOpenCommandBar, logFailure)}
        className="no-drag flex h-7 min-w-0 items-center rounded-control px-3 text-fg-2 hover:bg-hover active:bg-pressed"
      >
        {url ? (
          <span className="truncate">{address(url)}</span>
        ) : (
          <>
            <Glyph icon={Search} size={12} className="shrink-0 glyph-2" />
            <span className="truncate pl-2 text-fg-3">{strings.address.field.placeholder}</span>
          </>
        )}
      </div>
      <div className="flex flex-1 basis-0 justify-end gap-0.5">
        {shown.map((action) => (
          <PinnedAction
            key={action.id}
            action={action}
            marked={active}
            showing={active && showing.includes(`extension:${action.id}`)}
          />
        ))}
        <PageInfoButton tab={tab} actions={actions} marked={active} />
        {closable && (
          <Button
            ref={close}
            icon={CloseIcon}
            iconSize={18}
            label={strings.address.field.closeTab}
            onClick={() => void browser.close(tab.id)}
          />
        )}
        {underButtons && <ControlsRoom />}
      </div>
    </header>
  );
}
