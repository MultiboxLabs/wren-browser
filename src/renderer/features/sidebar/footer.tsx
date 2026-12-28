// The sidebar's footer: the Library, the spaces, and New Space. While a space
// is made, only the spaces: the form is left by its own buttons, or by
// another space.

import { useRef } from "react";
import { LibraryIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { DownloadFlights } from "@/features/downloads/flight";
import { Indicator } from "@/features/downloads/indicator";
import type { ShelfState } from "@/features/downloads/shelf";
import { useMakingSpace } from "@/features/space/space-provider";
import type { SpaceEntry } from "@/ipc";
import { useDownloadIndicator } from "@/stores/downloads";
import { useSpaceList } from "@/stores/window-space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { FOOTER_BUTTON, FooterPlus } from "./footer-button";
import { SpaceSwitcher } from "./spaces/space-switcher";

export function Footer({
  shelf,
  onOpenLibrary,
  onManageSpaces,
  onEditTheme
}: {
  /** The downloads' shelf, which the Library's button shows as it is hovered, and which goes as the Library opens. */
  shelf: ShelfState;
  onOpenLibrary: () => void;
  /** Opens the Library at the spaces. */
  onManageSpaces: () => void;
  /** Opens the picker of a space's theme. */
  onEditTheme: (space: SpaceEntry) => void;
}) {
  const { profile } = useSpaceList();
  const { newSpace, startNewSpace } = useMakingSpace();
  return (
    <div className={cn("flex h-12.5 shrink-0 items-center", newSpace && "no-drag")}>
      {!newSpace && <LibraryButton shelf={shelf} onOpen={onOpenLibrary} />}
      <div className="flex min-w-0 flex-1 justify-center px-1">
        <SpaceSwitcher
          onEditTheme={onEditTheme}
          onManage={() => {
            shelf.hide();
            onManageSpaces();
          }}
        />
      </div>
      {/* A window on a profile never switches, so makes no space. */}
      {!profile && !newSpace && (
        <Button
          variant="quiet"
          icon={<FooterPlus />}
          className={FOOTER_BUTTON}
          label={strings.sidebar.buttons.newSpace}
          onClick={() => startNewSpace()}
        />
      )}
    </div>
  );
}

function LibraryButton({ shelf, onOpen }: { shelf: ShelfState; onOpen: () => void }) {
  const indicator = useDownloadIndicator();
  // Where a download that starts flies to.
  const target = useRef<HTMLDivElement>(null);
  return (
    <div ref={target} className="relative shrink-0" {...shelf.button}>
      <Button
        variant="quiet"
        icon={<LibraryIcon />}
        label={strings.sidebar.buttons.library}
        className={FOOTER_BUTTON}
        onClick={() => {
          shelf.hide();
          onOpen();
        }}
      />
      <Indicator indicator={indicator} />
      <DownloadFlights target={target} />
    </div>
  );
}
