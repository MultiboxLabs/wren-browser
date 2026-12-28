// The sidebar: the toolbar beside the window's buttons (toolbar.tsx), and what
// it shows of the space (space-content.tsx), in the strip that slides from
// one space to another (spaces/space-strip.tsx). At the bottom, what plays in
// tabs out of sight (features/media/player.tsx), a new version of Wren, if
// there is one (update.tsx), and the footer (footer.tsx).

import { motion } from "motion/react";
import { type RefObject, useLayoutEffect, useRef } from "react";
import { Shelf, useShelf } from "@/features/downloads/shelf";
import { MediaPlayer } from "@/features/media/player";
import type { OmniboxState } from "@/features/omnibox/shown";
import { useMakingSpace, useShownSpace, useSlide, useSwitchSpace } from "@/features/space/space-provider";
import { BlendedColours } from "@/features/space/blended-colours";
import type { SpaceBlend } from "@/features/space/space-blend";
import { spacing } from "@/features/space/space-slide";
import { useNoneSelected } from "@/stores/browser";
import { useSpaceList } from "@/stores/window-space";
import { cn } from "@/utils/cn";
import { useEdgeSwitch } from "./drag/edge-switch";
import { Footer } from "./footer";
import { ListHairline, useListCover } from "./list-edge";
import { useClearMarksOnPress } from "./marking";
import type { SidebarPresentation } from "./presentation";
import { SpaceStrip } from "./spaces/space-strip";
import { useSpaceSwipe } from "./spaces/space-swipe";
import { useSpaceThemeEditor } from "./spaces/space-theme";
import { Toolbar, type ToolbarProps } from "./toolbar";
import { UpdateCard } from "./update";

export type SidebarProps = ToolbarProps & {
  /** The colours mixed in as the content moves to another space. */
  blend: SpaceBlend;
  /** The omnibox, which the address and the New Tab row open. */
  omnibox: OmniboxState;
  /** For the address field, whose box the omnibox for the active tab opens over. */
  address: RefObject<HTMLDivElement | null>;
  /** The Library, which opens in its place, and which a swipe past the first space moves. */
  library: SidebarPresentation["library"];
  /** The box of the sidebar and the Library, which swipes are heard on. */
  swipeArea: RefObject<HTMLElement | null>;
  /** It is out, and not the Library in its place: the downloads' shelf may show by itself. */
  visible: boolean;
};

export function Sidebar({ open, onToggle, blend, omnibox, address, library, swipeArea, visible }: SidebarProps) {
  const space = useShownSpace();
  const { spaces } = useSpaceList();
  const { newSpace } = useMakingSpace();
  const { show, showNow } = useSwitchSpace();
  const { slide } = useSlide();
  // While the omnibox for a new tab is open, the New Tab row is the selected
  // one, and no tab's is.
  useNoneSelected(omnibox.shown?.target === "new-tab");
  useClearMarksOnPress();
  // A swipe across the sidebar goes to the next space or the previous one;
  // the space being made is after the last, and the Library before the first.
  const area = useRef<HTMLDivElement>(null);
  // How far apart the spaces' content is side by side, as the sidebar is wide.
  const { pitch } = slide;
  useLayoutEffect(() => {
    const element = area.current;
    if (!element) return;
    const observer = new ResizeObserver(() => pitch.set(spacing(element)));
    observer.observe(element);
    pitch.set(spacing(element));
    return () => observer.disconnect();
  }, []);
  const at = newSpace ? spaces.length : spaces.findIndex(({ id }) => id === space.id);
  const neighbour = (by: 1 | -1) => (at < 0 ? undefined : spaces[at + by]);
  // Not while a space is made, whose form is left by its own buttons or by another space.
  const canOpenLibrary = !newSpace;
  useSpaceSwipe(swipeArea, slide, library.motion.swipe, {
    canOpenLibrary,
    go: showNow,
    step: (by) => {
      if (library.open) {
        if (by === 1) library.setOpen(false);
        return;
      }
      const next = neighbour(by);
      if (next) show(next.id);
      else if (by === -1 && canOpenLibrary) library.setOpen(true);
    }
  });
  // A drag held at either side of the sidebar goes to the space that way too.
  useEdgeSwitch(area, neighbour);
  // The latest downloads, over the bottom of the content, which fades out under them.
  const shelf = useShelf(visible && !newSpace);
  const cover = useListCover(shelf.mask);
  const themeEditor = useSpaceThemeEditor(library.open);

  return (
    <div ref={area} className="relative flex h-full flex-col">
      <Toolbar open={open} onToggle={onToggle} />

      {/* What slides with a swipe: the space's, below the toolbar. It is
          clipped at the sidebar's sides, with room for the rows' outlines.
          While a space is made, below the toolbar is the form's, not a
          handle for the window: a press that misses a field is no drag. */}
      <motion.div
        style={{ maskImage: cover.mask, maskComposite: "intersect" }}
        className={cn("-mx-2 flex min-h-0 flex-1 flex-col overflow-x-clip px-2", newSpace && "no-drag")}
      >
        <SpaceStrip omnibox={omnibox} address={address} below={cover.below} />
      </motion.div>

      {/* Above the footer: the update, if there is one, the media player above
          it, if anything plays out of sight, and the shelf over
          the bottom of the content, above it; over them, where the list is
          cut off, its hairline, which the shelf takes the place of while it
          is up, as it sits right above the footer. */}
      <BlendedColours space={space} blend={blend}>
        <div className="relative shrink-0">
          <ListHairline shown={cover.cutOff && !shelf.shown} y={cover.edge} />
          <Shelf shelf={shelf} />
          {!newSpace && <MediaPlayer cover={cover.media} room={cover.mediaRoom} />}
          {!newSpace && <UpdateCard cover={cover.update} />}
        </div>

        <Footer
          shelf={shelf}
          onOpenLibrary={() => library.setOpen(true)}
          onManageSpaces={() => library.openAt({ section: "spaces" })}
          onEditTheme={themeEditor.edit}
        />
      </BlendedColours>
      {themeEditor.popover}
    </div>
  );
}
