// Back, forward, and reload, which turns into stop while the page loads: in
// the sidebar's toolbar, or in the address bar atop the page while the
// Address Bar setting puts it there (page-bar.tsx). A Mini Wren's toolbar
// has back and forward with icons of its own, and reload in its field
// (features/mini-wren/toolbar.tsx). Each acts on the active tab, as the main menu's do.
// Back and forward, held or right-clicked, list the pages they lead to.

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { Favicon } from "@/components/icons/favicon";
import { BackIcon, ForwardIcon, ReloadIcon, StopIcon } from "@/components/icons/icons";
import { openHowOf } from "@/features/omnibox/items";
import { Button } from "@/components/ui/button/button";
import type { Icon } from "@/components/ui/glyph";
import { type Choice, PopoverMenu, type PopoverMenuItem } from "@/components/ui/popover-menu/popover-menu";
import { browser, type BrowserTab, type HistoryPage, type OpenIn, type Way } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { scaleTo } from "@/utils/motion";
import { isNewTab, shownUrl } from "@/utils/url";

/** What the buttons show of the tab they act on. */
export type NavigationTab = Pick<BrowserTab, "id" | "canGoBack" | "canGoForward" | "loading">;

export function Navigation({ tab, className }: { tab?: NavigationTab; className?: string }) {
  return (
    <div className={cn("flex", className)}>
      <WayButton way="back" tab={tab} icon={BackIcon} iconSize={17} />
      <WayButton way="forward" tab={tab} icon={ForwardIcon} iconSize={17} />
      <ReloadButton loading={tab?.loading ?? false} />
    </div>
  );
}

/**
 * Back or forward. A click goes one page; held or right-clicked, it lists
 * every page that way, the nearest first, to go straight to one. A page chosen
 * with ⌘ (Ctrl on Windows) or the middle button opens in a new tab behind this
 * one, and in one in front with ⇧ too, as a suggestion of the omnibox does.
 */
export function WayButton({
  way,
  tab,
  icon,
  iconSize
}: {
  way: Way;
  tab?: NavigationTab;
  icon: Icon;
  iconSize: number;
}) {
  const back = way === "back";
  return (
    <PopoverMenu
      label={back ? strings.address.navigation.backPages : strings.address.navigation.forwardPages}
      load={async () => (tab ? (await browser.history(tab.id, way)).map(itemOf) : [])}
      onSelect={(id, choice) => {
        if (!tab) return;
        const going = id === OPENER ? browser.back() : browser.goTo(tab.id, id, openInOf(choice));
        going.catch(logFailure);
      }}
    >
      <Button
        icon={icon}
        label={back ? strings.address.navigation.back : strings.address.navigation.forward}
        iconSize={iconSize}
        disabled={!(back ? tab?.canGoBack : tab?.canGoForward)}
        onClick={() => (back ? browser.back() : browser.forward())}
      />
    </PopoverMenu>
  );
}

// The page of the tab that opened this one, which has no entry to go to: Back
// returns to it, however it is chosen, as it is open already.
const OPENER = "opener";

const itemOf = ({ entry, title, url, favicon }: HistoryPage): PopoverMenuItem => ({
  id: entry ?? OPENER,
  label: title || url,
  mark: <Favicon url={url} icon={favicon} />,
  detail: isNewTab(url) ? undefined : shownUrl(url)
});

// A history opens in no new window, so what asks for one gets a tab in front.
function openInOf(choice: Choice): OpenIn {
  if ("button" in choice && choice.button === 1) return choice.shiftKey ? "new-tab" : "background-tab";
  const how = openHowOf(choice);
  if (how === "default") return "current";
  return how === "background-tab" ? how : "new-tab";
}

// Stop's cross grows in quickly where reload's icon was, which goes at once,
// and shrinks away before reload's comes back; one is shown at a time. It
// scales alone, with no fade; with Reduced Motion, the two simply swap.
const stopMotion = (still: boolean | null) => ({
  initial: scaleTo(still, 0),
  animate: scaleTo(still, 1),
  exit: scaleTo(still, 0),
  transition: { duration: 0.12, ease: "easeOut" as const }
});

/** Reload, which turns into stop while the tab loads. */
export function ReloadButton({ loading, className }: { loading: boolean; className?: string }) {
  const still = useReducedMotion();
  return (
    <Button
      icon={
        <AnimatePresence mode="wait" initial={false}>
          {loading ? (
            <motion.span key="stop" className="grid" {...stopMotion(still)}>
              <StopIcon size={15} />
            </motion.span>
          ) : (
            <span key="reload" className="grid">
              <ReloadIcon size={15} />
            </span>
          )}
        </AnimatePresence>
      }
      label={loading ? strings.address.navigation.stop : strings.address.navigation.reload}
      className={className}
      onClick={() => (loading ? browser.stop() : browser.reload())}
    />
  );
}
