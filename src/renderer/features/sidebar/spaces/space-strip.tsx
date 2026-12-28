// The spaces' content side by side, which slides as the window goes from one
// to another: the space shown, in its place; those beside it as it moves; and
// those near it, drawn ahead, out of sight (strip-pages.ts). While the window
// is on no space, the form for a new one is in its place.

import { motion, type MotionValue, useMotionValue, useTransform } from "motion/react";
import { type ReactNode, type RefObject, useLayoutEffect, useRef, useState } from "react";
import type { OmniboxState } from "@/features/omnibox/shown";
import { ListBelowContext } from "@/features/sidebar/list-edge";
import { SpaceContent } from "@/features/sidebar/space-content";
import { useMakingSpace, useShownSpace, useSlide } from "@/features/space/space-provider";
import { SLIDE } from "@/features/space/space-slide";
import { BrowserOfSpace } from "@/stores/browser";
import { useSettings } from "@/stores/settings";
import { useSpaceList } from "@/stores/window-space";
import { cn } from "@/utils/cn";
import { NewSpaceForm } from "./new-space";
import { SpaceColours } from "./space-colours";
import { type Page, stripPages } from "./strip-pages";

/** Marks the page of a space drawn ahead, out of sight, as the drag checks leave it out. */
export const AHEAD_MARK = "data-space-ahead";

/** The most a space's content fades as it slides out with nothing beside it. */
const FADED = 0.85;

/**
 * How far from showing, in spaces, a space's content has faded out by as the
 * strip glides to a space chosen: the space left is mostly gone by the time
 * the one chosen shows, so the two are seldom seen over each other.
 */
const CROSSFADE = 0.6;

/**
 * How near to showing, in spaces, it is whole again: the one chosen is in
 * full before the glide's long tail, which moves it too little to be seen.
 */
const WHOLE = 0.075;

/**
 * A space's content at `page`, a sidebar's width and a gap from the
 * window's for each page, drawn at the strip's `travel`, over the pages of
 * a lower `layer`. One beside the window's takes no pointer, focus or
 * VoiceOver. As the strip glides to a space chosen, each fades by how far it
 * is from showing. Otherwise the window's fades only as it slides the short
 * way a press makes, with nothing beside it; beside another, each stays
 * whole, as fingers move them. One drawn `ahead` is out of sight, and its
 * style and layout are skipped until it shows, but kept, with where its list
 * is scrolled to.
 */
function SpacePage({
  page,
  layer,
  ahead,
  x,
  pitch,
  travel,
  fades,
  children
}: {
  page: Page;
  layer: number;
  ahead: boolean;
  x: MotionValue<number>;
  /** How far apart the pages are, in points. */
  pitch: MotionValue<number>;
  /** How much of `x` and `pitch` the pages are drawn at (features/space/space-slide.ts). */
  travel: MotionValue<number>;
  /** Whether it fades as it moves, read as it moves. */
  fades: () => boolean;
  children: ReactNode;
}) {
  // Set once the page has changed, not as it is drawn: Motion measures its
  // tiles and rows before the change, taking out the offset it has then,
  // which must still be the one on the page.
  const offset = useMotionValue(page * pitch.get());
  useLayoutEffect(() => {
    const place = () => offset.set(page * pitch.get());
    place();
    return pitch.on("change", place);
  }, [page]);
  const shifted = useTransform(() => offset.get() * travel.get());
  const opacity = useTransform(() => {
    const at = x.get();
    const apart = pitch.get();
    if (travel.get() < 1 && apart > 0) {
      const away = Math.abs(at + offset.get()) / apart;
      return Math.min(1, Math.max(0, (CROSSFADE - away) / (CROSSFADE - WHOLE)));
    }
    return fades() ? 1 - Math.min(Math.abs(at) / SLIDE, 1) * FADED : 1;
  });
  return (
    // Every page is laid out in the same place, and moved beside by a
    // transform in points, which Motion takes out as it measures (it can't
    // take out a `calc()`). So as the window switches to a page beside, nothing in it
    // is laid out anywhere new, and its tiles and rows don't slide as if
    // they had moved.
    <motion.div
      inert={page !== 0 || ahead}
      aria-hidden={page !== 0 || ahead || undefined}
      {...(ahead && { [AHEAD_MARK]: "" })}
      style={{ opacity, x: shifted, zIndex: layer }}
      // One not shown is no drag region. A page beside is drawn past the
      // sidebar, over the page's left, and the window counts an area by its
      // element's box, clipped or not (index.css): it would move the window
      // from a press on the page.
      className={cn(
        "absolute inset-0 flex min-h-0 flex-col",
        (page !== 0 || ahead) && "no-drag",
        ahead && "pointer-events-none [content-visibility:hidden]"
      )}
    >
      {children}
    </motion.div>
  );
}

export function SpaceStrip({
  omnibox,
  address,
  below
}: {
  omnibox: OmniboxState;
  /** For the address field of the window's space, whose box the omnibox for the active tab opens over. */
  address: RefObject<HTMLDivElement | null>;
  /** Kept to how far the list of the window's space goes on below its bottom edge (list-edge.tsx). */
  below: MotionValue<number>;
}) {
  const window = useShownSpace();
  const { spaces } = useSpaceList();
  const { newSpace } = useMakingSpace();
  const { slide, beside, ahead } = useSlide();
  const { pitch, travel } = slide;
  // Where the strip is drawn: as far as it has moved, at its `travel`.
  const x = useTransform(() => slide.x.get() * travel.get());
  // Read as the content moves, not as it was drawn.
  const fades = () => !slide.besideNow();
  // Read once for every space's content, not again as each comes in.
  const settings = useSettings();
  // The spaces whose pinned tabs are folded up, as long as the window is
  // open: here, as a space's page goes once the window is far enough from it.
  const [folded, setFolded] = useState<ReadonlySet<number>>(new Set());
  const togglePinned = (id: number) =>
    setFolded((folded) => {
      const next = new Set(folded);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  // The address field of a space beside the window's, which nothing opens over.
  const addressBeside = useRef<HTMLDivElement>(null);
  const pages = stripPages(
    spaces.map(({ id }) => id),
    newSpace ? null : window,
    beside,
    ahead
  );
  return (
    // Keyed by space, so a space's content drawn beside or ahead stays as it
    // is as the window switches to it, and only moves to the middle.
    <motion.div style={{ x }} className="relative isolate flex min-h-0 flex-1 flex-col">
      {pages.map(({ key, space, page, layer, ahead }) => (
        <SpacePage
          key={key}
          page={page}
          layer={layer}
          ahead={ahead}
          x={slide.x}
          pitch={pitch}
          travel={travel}
          fades={fades}
        >
          {space ? (
            // Each space's own, so one's tabs never leave or arrive in another's.
            <SpaceColours space={space}>
              <BrowserOfSpace space={space.id}>
                <ListBelowContext value={page === 0 ? below : null}>
                  <SpaceContent
                    omnibox={omnibox}
                    address={page === 0 ? address : addressBeside}
                    settings={settings}
                    pinnedOpen={!folded.has(space.id)}
                    onTogglePinned={() => togglePinned(space.id)}
                    shown={!ahead}
                    marked={page === 0}
                  />
                </ListBelowContext>
              </BrowserOfSpace>
            </SpaceColours>
          ) : (
            newSpace && <NewSpaceForm state={newSpace} />
          )}
        </SpacePage>
      ))}
    </motion.div>
  );
}
