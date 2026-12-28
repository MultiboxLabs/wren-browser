// The sidebar: the toolbar beside the window's buttons, the address, the
// favourites, and the space's tabs (tab-list.tsx); or, while the window is
// on no space, the form for a new one (spaces/new-space.tsx). At the bottom,
// what plays in tabs out of sight (features/media/player.tsx), and a new
// version of Wren, if there is one (update.tsx).

import { motion, type MotionValue, useMotionValue, useMotionValueEvent, useTransform } from "motion/react";
import { type ReactNode, type RefObject, useEffect, useLayoutEffect, useRef, useState } from "react";
import { AddressField } from "@/features/address/field";
import { Navigation } from "@/features/address/navigation";
import { DownloadFlights } from "@/features/downloads/flight";
import { Indicator } from "@/features/downloads/indicator";
import { Shelf, useShelf } from "@/features/downloads/shelf";
import { LibraryIcon, SidebarIcon } from "@/components/icons/icons";
import type { LibraryPull } from "@/features/library/motion";
import { MediaPlayer } from "@/features/media/player";
import type { OmniboxState } from "@/features/omnibox/shown";
import { Button } from "@/components/ui/button/button";
import { BarButtons } from "@/features/window/window-caption";
import { onTitleBarContextMenu } from "@/features/window/window-controls";
import { useAddressBar } from "@/features/address/address-bar";
import { BrowserOfSpace, useClearMarks, useNoneSelected, useTab, useTabShape } from "@/stores/browser";
import { useDownloadIndicator } from "@/stores/downloads";
import { useItems } from "./items";
import { usePinsOf } from "@/stores/pins";
import { type SettingsState, useSettings } from "@/stores/settings";
import { useShortcut } from "@/stores/shortcuts";
import {
  type DrawnBeside,
  useDrawnSpace,
  useMakingSpace,
  useShownSpace,
  useSlide,
  useSwitchSpace
} from "@/features/space/space-provider";
import { SLIDE, spacing } from "@/features/space/space-slide";
import { NEW_SPACE, type Space } from "@/stores/space-look";
import { useSpaceList } from "@/stores/window-space";
import { useButtonPlaces } from "@/features/window/window-buttons";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { withKeys } from "@/utils/shortcut";
import { useEdgeSwitch } from "./drag/edge-switch";
import { MARKS_MARK } from "./drag/item-drag";
import { Favorites } from "./favorites";
import { FOOTER_BUTTON, FooterPlus } from "./footer-button";
import { useItemActions } from "./item-actions";
import { ListBelowContext } from "./list-edge";
import { MarkingProvider, useSpaceMarking } from "./marking";
import { ArrivalScope } from "./rows/arrival";
import { NewSpaceForm } from "./spaces/new-space";
import { SpaceColours } from "./spaces/space-colours";
import { useSpaceSwipe } from "./spaces/space-swipe";
import { SpaceSwitcher } from "./spaces/space-switcher";
import { useSpaceThemeEditor } from "./spaces/space-theme";
import { TabList } from "./tab-list";
import { UpdateCard } from "./update";

export type SidebarProps = {
  /** Docked beside the page: its button hides it, rather than keeps it. */
  open: boolean;
  onToggle: () => void;
  /** The omnibox, which the address and the New Tab row open. */
  omnibox: OmniboxState;
  /** For the address field, whose box the omnibox for the active tab opens over. */
  address: RefObject<HTMLDivElement | null>;
  onOpenLibrary: () => void;
  /** Opens the Library at the spaces. */
  onManageSpaces: () => void;
  onCloseLibrary: () => void;
  /** The Library is open in its place. */
  libraryOpen: boolean;
  /** The Library, as a swipe past the first space moves it. */
  librarySwipe: LibraryPull;
  /** The box of the sidebar and the Library, which swipes are heard on. */
  swipeArea: RefObject<HTMLElement | null>;
  /** It is out, and not the Library in its place: the downloads' shelf may show by itself. */
  visible: boolean;
};

/** Marks the page of a space drawn ahead, out of sight, as the drag checks leave it out. */
export const AHEAD_MARK = "data-space-ahead";

/** Where a space's content is drawn: the window's (0), or a slot beside it, how many spaces over (negative before). */
type Page = number;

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
 * A page of the strip: a space's content at `page`, in front of the pages
 * of a lower `layer`, or the form for a new space in the window's (`space`
 * null); out of sight if drawn `ahead`.
 */
type StripPage = { key: number | "new-space"; space: Space | null; page: Page; layer: number; ahead: boolean };

/**
 * The strip's pages: the window's, `window`, or the new space's form for
 * null, `beside` it as the strip draws them, each over the window's and the
 * last chosen on top, and those drawn `ahead` that are neither. In the
 * spaces' `order`, a new one last, as each stays where it is in the page as
 * the window switches between them: moved, it would be laid out anew, and
 * its list scrolled back to the top.
 */
function stripPages(order: number[], window: Space | null, beside: DrawnBeside[], ahead: Space[]): StripPage[] {
  const placeOf = (id: number) => (id === NEW_SPACE ? order.length : order.indexOf(id));
  const windowPlace = placeOf(window?.id ?? NEW_SPACE);
  const pages = [
    { key: window?.id ?? ("new-space" as const), space: window, page: 0, layer: 0, ahead: false },
    ...beside.map(({ slot, space }, index) => ({ key: space.id, space, page: slot, layer: index + 1, ahead: false })),
    ...ahead
      .filter(({ id }) => id !== window?.id && !beside.some((each) => each.space.id === id))
      .map((space) => ({ key: space.id, space, page: placeOf(space.id) < windowPlace ? -1 : 1, layer: 0, ahead: true }))
  ];
  return pages.sort((a, b) => placeOf(a.space?.id ?? NEW_SPACE) - placeOf(b.space?.id ?? NEW_SPACE));
}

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

export function Sidebar({
  open,
  onToggle,
  omnibox,
  address,
  onOpenLibrary,
  onManageSpaces,
  onCloseLibrary,
  libraryOpen,
  librarySwipe,
  swipeArea,
  visible
}: SidebarProps) {
  const space = useShownSpace();
  const { spaces, profile } = useSpaceList();
  const { newSpace, startNewSpace } = useMakingSpace();
  const { show, showNow } = useSwitchSpace();
  const { slide, beside: drawnBeside, ahead: drawnAhead } = useSlide();
  // While the omnibox for a new tab is open, the New Tab row is the selected
  // one, and no tab's is.
  useNoneSelected(omnibox.shown?.target === "new-tab");
  // Its button's label names Toggle Sidebar's key, as the user set it.
  const toggleKeys = useShortcut("toggle-sidebar")?.keys;
  // Escape, or a press on anything but a row that can be marked, leaves no
  // row marked: such a row decides for itself (item-actions.tsx).
  const clearMarks = useClearMarks();
  useEffect(() => {
    const over = new AbortController();
    const pressed = (event: PointerEvent) => {
      if (!(event.target as Element).closest(`[${MARKS_MARK}]`)) clearMarks();
    };
    window.addEventListener("pointerdown", pressed, { signal: over.signal, capture: true });
    window.addEventListener("keydown", (event) => event.key === "Escape" && clearMarks(), { signal: over.signal });
    return () => over.abort();
  }, []);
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
  useSpaceSwipe(swipeArea, slide, librarySwipe, {
    canOpenLibrary,
    go: showNow,
    step: (by) => {
      if (libraryOpen) {
        if (by === 1) onCloseLibrary();
        return;
      }
      const next = neighbour(by);
      if (next) show(next.id);
      else if (by === -1 && canOpenLibrary) onOpenLibrary();
    }
  });
  // A drag held at either side of the sidebar goes to the space that way too.
  useEdgeSwitch(area, neighbour);
  const swipe = slide.x;
  const { travel } = slide;
  // Where the strip is drawn: as far as it has moved, at its `travel`.
  const stripX = useTransform(() => swipe.get() * travel.get());
  // Read as the content moves, not as it was drawn.
  const fades = () => !slide.besideNow();
  const active = useTab(useTabShape().active);
  const addressBar = useAddressBar();
  // Read once for every space's content, not again as each comes in.
  const settings = useSettings();
  const indicator = useDownloadIndicator();
  // The latest downloads, over the bottom of the content, which fades out under them.
  const shelf = useShelf(visible && !newSpace);
  // How far what is at the bottom reaches up over the content as it opens; the
  // content is cut off there, as the shelf fades it. The media player is right
  // under the content, and the update's card is under the player, whose room it
  // covers first.
  const update = useMotionValue(0);
  const media = useMotionValue(0);
  const mediaRoom = useMotionValue(0);
  const cover = useTransform(() => Math.max(0, media.get(), update.get() - mediaRoom.get()));
  const mask = useTransform(() => {
    const height = cover.get();
    const layers = [
      shelf.mask.get(),
      height > 0 ? `linear-gradient(black calc(100% - ${height}px), transparent 0)` : "none"
    ];
    return layers.filter((layer) => layer !== "none").join(", ") || "none";
  });
  // Where the list is cut off, a hairline, while any of it goes on below:
  // at its bottom edge, or where a card reaches. Edge to edge: past the
  // content's padding on the left, and on the right, the floating sidebar's
  // padding or, docked, the gap to the page, as wide; but inside the
  // floating sidebar's 1px edge (`.floating-panel`), which it would otherwise cross.
  const below = useMotionValue(0);
  const edge = useTransform(cover, (height) => -height);
  const [cutOff, setCutOff] = useState(false);
  useMotionValueEvent(
    useTransform(() => below.get() + cover.get() > 1),
    "change",
    setCutOff
  );
  // Where a download that starts flies to.
  const library = useRef<HTMLDivElement>(null);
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
  const beside = useRef<HTMLDivElement>(null);

  const content = (drawn: Space, page: Page, shown: boolean) => (
    // Each space's own, so one's tabs never leave or arrive in another's.
    <SpaceColours space={drawn}>
      <BrowserOfSpace space={drawn.id}>
        <ListBelowContext value={page === 0 ? below : null}>
          <SpaceContent
            omnibox={omnibox}
            address={page === 0 ? address : beside}
            settings={settings}
            pinnedOpen={!folded.has(drawn.id)}
            onTogglePinned={() => togglePinned(drawn.id)}
            shown={shown}
            marked={page === 0}
          />
        </ListBelowContext>
      </BrowserOfSpace>
    </SpaceColours>
  );
  const pages = stripPages(
    spaces.map(({ id }) => id),
    newSpace ? null : space,
    drawnBeside,
    drawnAhead
  );

  const themeEditor = useSpaceThemeEditor(libraryOpen);

  const { windows, wrens } = useButtonPlaces();

  return (
    <div ref={area} className="relative flex h-full flex-col">
      {windows === "sidebar" && (
        <div className="flex h-10 shrink-0 items-center">
          <div className="w-[max(0px,calc(var(--window-buttons)-8px))] shrink-0" />
          <Button
            icon={SidebarIcon}
            label={withKeys(open ? strings.sidebar.buttons.hide : strings.sidebar.buttons.keep, toggleKeys)}
            iconSize={19}
            className="ml-1.75"
            onClick={onToggle}
          />
          <div className="flex-1" />
          {/* Atop the page with the address, as the setting may say (address/page-bar.tsx). */}
          {addressBar === "sidebar" && <Navigation tab={active} className="gap-1.5" />}
        </div>
      )}

      {windows !== "sidebar" && wrens === "sidebar" && (
        // As far in from the window's edge as in the caption bar.
        <div onContextMenu={onTitleBarContextMenu} className="-ml-0.5 flex h-10 shrink-0 items-center gap-1">
          <BarButtons open={open} onToggle={onToggle} />
        </div>
      )}

      {/* What slides with a swipe: the space's, below the toolbar. It is
          clipped at the sidebar's sides, with room for the rows' outlines.
          While a space is made, below the toolbar is the form's, not a
          handle for the window: a press that misses a field is no drag. */}
      <motion.div
        style={{ maskImage: mask, maskComposite: "intersect" }}
        className={cn("-mx-2 flex min-h-0 flex-1 flex-col overflow-x-clip px-2", newSpace && "no-drag")}
      >
        {/* Keyed by space, so a space's content drawn beside or ahead stays
            as it is as the window switches to it, and only moves to the middle. */}
        <motion.div style={{ x: stripX }} className="relative isolate flex min-h-0 flex-1 flex-col">
          {pages.map(({ key, space: drawn, page, layer, ahead }) => (
            <SpacePage
              key={key}
              page={page}
              layer={layer}
              ahead={ahead}
              x={swipe}
              pitch={pitch}
              travel={travel}
              fades={fades}
            >
              {drawn ? content(drawn, page, !ahead) : newSpace && <NewSpaceForm state={newSpace} />}
            </SpacePage>
          ))}
        </motion.div>
      </motion.div>

      {/* Above the buttons: the update, if there is one, the media player above
          it, if anything plays out of sight, and the shelf over
          the bottom of the content, above it; over them, where the list is
          cut off, its hairline, which the shelf takes the place of while it
          is up, as it sits right above the buttons. */}
      <div className="relative shrink-0">
        <motion.div
          style={{ y: edge }}
          className={cn(
            "pointer-events-none absolute -inset-x-[7px] top-0 h-px bg-(--list-edge) transition-opacity duration-150",
            cutOff && !shelf.shown ? "opacity-100" : "opacity-0"
          )}
        />
        <Shelf shelf={shelf} />
        {!newSpace && <MediaPlayer cover={media} room={mediaRoom} />}
        {!newSpace && <UpdateCard cover={update} />}
      </div>

      {/* While a space is made, only the switcher: the form is left by its own
          buttons, or by another space. */}
      <div className={cn("flex h-12.5 shrink-0 items-center", newSpace && "no-drag")}>
        {!newSpace && (
          <div ref={library} className="relative shrink-0" {...shelf.button}>
            <Button
              variant="quiet"
              icon={<LibraryIcon />}
              label={strings.sidebar.buttons.library}
              className={FOOTER_BUTTON}
              onClick={() => {
                shelf.hide();
                onOpenLibrary();
              }}
            />
            <Indicator indicator={indicator} />
            <DownloadFlights target={library} />
          </div>
        )}
        <div className="flex min-w-0 flex-1 justify-center px-1">
          <SpaceSwitcher
            onEditTheme={themeEditor.edit}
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
      {themeEditor.popover}
    </div>
  );
}

type SpaceContentProps = Pick<SidebarProps, "omnibox" | "address"> & {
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

/** What the sidebar shows of the space, below its toolbar: the address, the favourites, the pins and the tabs. */
function SpaceContent({ omnibox, address, settings, pinnedOpen, onTogglePinned, shown, marked }: SpaceContentProps) {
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
