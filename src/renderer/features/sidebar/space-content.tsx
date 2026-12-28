// What the sidebar shows of a space, below its toolbar: the address, the
// favourites, the pins and the tabs.

import type { RefObject } from "react";
import { AddressField } from "@/features/address/field";
import { useAddressBar } from "@/features/address/address-bar";
import type { OmniboxState } from "@/features/omnibox/shown";
import { useDrawnSpace } from "@/features/space/space-provider";
import { useTab, useTabShape } from "@/stores/browser";
import { usePinsOf } from "@/stores/pins";
import type { SettingsState } from "@/stores/settings";
import { useSpaceList } from "@/stores/window-space";
import { Favorites } from "./favorites";
import { useItemActions } from "./item-actions";
import { useItems } from "./items";
import { MarkingProvider, useSpaceMarking } from "./marking";
import { ArrivalScope } from "./rows/arrival";
import { TabList } from "./tab-list";

type SpaceContentProps = {
  omnibox: OmniboxState;
  /** For its address field. */
  address: RefObject<HTMLDivElement | null>;
  settings: SettingsState;
  /** Whether its pins show, or are folded up into their heading. */
  pinnedOpen: boolean;
  onTogglePinned: () => void;
  /** Whether it shows, or is drawn ahead, out of sight. */
  shown: boolean;
  /**
   * It is the window's space, whose address field carries Chromium's marks
   * and the permission prompt, which are the window's: a page beside or
   * ahead has a copy of the field that marks nothing and shows no prompt.
   */
  marked: boolean;
};

export function SpaceContent({
  omnibox,
  address,
  settings,
  pinnedOpen,
  onTogglePinned,
  shown,
  marked
}: SpaceContentProps) {
  const { profile } = useSpaceList();
  const space = useDrawnSpace();
  const { active, ready } = useTabShape();
  const current = useTab(active);
  const addressBar = useAddressBar();
  const pins = usePinsOf(space, profile);
  const items = useItems(pins.favorites, pins.pinned);
  const marking = useSpaceMarking(items);
  const { actions, dialog } = useItemActions(pins.setFolderOpen, marking);
  // The space's pins and the settings are mostly read before it is shown
  // (stores/pins.tsx, and the sidebar's), but may not be yet, nor its tabs,
  // as it comes in. Once they are, what shows them is made anew, so what is
  // there from the start is simply there, rather than coming in as if new
  // (rows growing in, the pins unfolding); only what changes after moves.
  // Where its tabs and pins were is made anew with them (rows/arrival.ts): the
  // rows made anew are not ones moving from where they were drawn before,
  // which the pins and favourites, read, push down.
  const read = ready && pins.read && settings.read ? "read" : "reading";
  return (
    <>
      {/* Atop the page instead, as the setting may say (tab-slot.tsx). What
          comes first below leaves a gap for the field, so without it, the
          content is pulled up by as much. */}
      {addressBar === "sidebar" ? (
        <AddressField tab={current} ref={address} marked={marked} onOpenCommandBar={() => omnibox.toggle("current")} />
      ) : (
        <div aria-hidden className="-mt-2 shrink-0" />
      )}
      <MarkingProvider value={marking}>
        <ArrivalScope key={read}>
          <Favorites
            favorites={items.favorites}
            read={pins.read}
            settled={read === "read"}
            settings={settings}
            actions={actions}
          />
          <TabList
            omnibox={omnibox}
            pinned={items.pinned}
            tabs={items.tabs}
            actions={actions}
            pinnedOpen={pinnedOpen}
            onTogglePinned={onTogglePinned}
            shown={shown}
          />
        </ArrivalScope>
      </MarkingProvider>
      {dialog}
    </>
  );
}
