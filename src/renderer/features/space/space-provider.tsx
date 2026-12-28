// The space the window shows, and how it goes from one to another: each of
// them as it is drawn, with a theme the user is picking for it; the slide of
// the sidebar's content between them; and the one being made. Each is a
// context of its own, so what reads one isn't drawn again as another changes.
//
// The space drawn before the window knows its own, and outside the app, is
// made up. A window on a profile shows a space made up for the profile, and
// has none to switch to. One on no space, while the user makes one, shows that
// one as it is so far (new-space.ts). A Mini Wren is on its profile, and takes
// the colour of the space it was opened from, if it was from one.

import {
  createContext,
  type Dispatch,
  type ReactNode,
  type SetStateAction,
  startTransition,
  useEffect,
  useMemo,
  useState
} from "react";
import { useStableCallback } from "@/hooks/use-stable-callback";
import { appWindow, hasApp, type SpaceTheme } from "@/ipc";
import { useProfiles } from "@/stores/profiles";
import { useProvided } from "@/stores/provided";
import { NEW_SPACE, shownSpace, type Space, spaceOf } from "@/stores/space-look";
import { updateSpace, useSpaces } from "@/stores/spaces";
import { useWindowMiniWren } from "@/stores/window";
import { useSpaceList, useWindowSpace } from "@/stores/window-space";
import { logFailureThen } from "@/utils/log";
import { type NewSpaceState, useNewSpace } from "./new-space";
import { type SpaceSlide, useSpaceSlide } from "./space-slide";

/** The space shown in the window. */
export const useShownSpace = () => useProvided(ShownSpaceContext, "a SpaceProvider");
const ShownSpaceContext = createContext<Space | null>(null);

type Switching = {
  /** Brings a space forward in the window, the content gliding to it, drawn beside the old one's. */
  show: (id: number) => void;
  /** Brings a space forward at once: a swipe, whose fingers slid the old one out. */
  showNow: (id: number) => void;
};

/** What brings another space forward, the same each time. */
export const useSwitchSpace = () => useProvided(SwitchingContext, "a SpaceProvider");
const SwitchingContext = createContext<Switching | null>(null);

/** A space drawn beside the window's, in its slot: how many spaces over, negative before. */
export type DrawnBeside = { slot: number; space: Space };

type Sliding = {
  /** How the sidebar's content moves as the space changes. */
  slide: SpaceSlide;
  /** The spaces drawn beside the window's while the content moves between spaces (`slide.strip`). */
  beside: DrawnBeside[];
  /**
   * The spaces the sidebar draws ahead, out of sight, so a glide to one
   * shows it as it is rather than drawing it as the glide starts: the space
   * the content last came to rest on and those either side of it, but the
   * window's. Chosen again once the content has come to rest, as a
   * transition, so drawing them, and letting go of those no longer near,
   * takes no frames from a glide, and the space left stays drawn meanwhile.
   */
  ahead: Space[];
};

/** The slide of the content between spaces, and what is drawn for it: what reads it is drawn again as one starts and ends. */
export const useSlide = () => useProvided(SlidingContext, "a SpaceProvider");
const SlidingContext = createContext<Sliding | null>(null);

/** A theme being picked for a space, which its window draws it with until it is saved or let go. */
export type PickedTheme = { id: number; theme: SpaceTheme };

type ThemePicking = {
  /** The theme being picked for one of the spaces, which this window alone draws it with; null for none. */
  pickedTheme: PickedTheme | null;
  /** Draws a space with a theme as it is picked, or with null, each as it is saved. */
  pickTheme: Dispatch<SetStateAction<PickedTheme | null>>;
  /** Saves the theme being picked, which is then the space's own; rejects if the app can't, and it is still being picked. */
  savePickedTheme: () => Promise<void>;
};

export const useThemePicking = () => useProvided(ThemePickingContext, "a SpaceProvider");
const ThemePickingContext = createContext<ThemePicking | null>(null);

type Making = {
  /** The space being made, while the window is on none. */
  newSpace: NewSpaceState | null;
  /** Puts the window on no space, to make one in `profile`, or else in the current space's profile. */
  startNewSpace: (profile?: string) => void;
};

export const useMakingSpace = () => useProvided(MakingContext, "a SpaceProvider");
const MakingContext = createContext<Making | null>(null);

export function SpaceProvider({ children }: { children: ReactNode }) {
  const miniWren = useWindowMiniWren();
  const { list: entries } = useSpaces();
  const { list: listed } = useProfiles();
  const { spaces, profile } = useSpaceList();
  // Where the window is among the spaces: the one being made is after the last.
  const at = useWindowSpace();
  const making = at === NEW_SPACE;
  const current = making ? null : at;
  const order = (id: number) => (id === NEW_SPACE ? spaces.length : spaces.findIndex((space) => space.id === id));
  const ids = useMemo(() => spaces.map(({ id }) => id), [spaces]);
  const slide = useSpaceSlide(at, ids, order);
  const newSpace = useNewSpace(making, listed, slide);
  const draft = newSpace.state?.draft;
  // Each space as the window draws it, the same object as long as the space
  // is, so what draws a space's content isn't drawn again as the content
  // moves between spaces.
  const savedSpaces = useMemo(() => new Map(spaces.map((entry) => [entry.id, spaceOf(entry)])), [spaces]);
  const [pickedTheme, pickTheme] = useState<PickedTheme | null>(null);
  const drawnSpaces = useMemo(() => {
    const picked = pickedTheme && spaces.find(({ id }) => id === pickedTheme.id);
    if (!picked) return savedSpaces;
    const space = { ...spaceOf({ ...picked, theme: pickedTheme.theme }), picking: true };
    return new Map(savedSpaces).set(picked.id, space);
  }, [savedSpaces, spaces, pickedTheme]);
  const savePickedTheme = useStableCallback(async () => {
    if (!pickedTheme) return;
    await updateSpace(pickedTheme.id, { theme: pickedTheme.theme });
    pickTheme(null);
  });
  const entry = spaces.find(({ id }) => id === current);
  const listedSpace = entry && drawnSpaces.get(entry.id);
  const profileEntry = profile ? listed?.find(({ id }) => id === profile.id) : undefined;
  const openedFrom = miniWren?.space != null ? entries?.find(({ id }) => id === miniWren.space) : undefined;
  const space = useMemo(
    () => shownSpace({ openedFrom, profile, profileEntry, draft, listed: listedSpace, current }),
    [openedFrom, profile, profileEntry, draft, listedSpace, current]
  );
  // The spaces the strip draws beside the window's, as the window draws them.
  const { strip } = slide;
  const beside = useMemo(
    () =>
      strip.flatMap(({ slot, id }) => {
        const found = id === at ? undefined : drawnSpaces.get(id);
        return found ? [{ slot, space: found }] : [];
      }),
    [strip, drawnSpaces, at]
  );
  // The space the window was on as the content last came to rest; none
  // before it first does, so nothing is drawn ahead of the window's first frame.
  const [rested, setRested] = useState<number | null>(null);
  useEffect(() => {
    if (!slide.beside && rested !== at) startTransition(() => setRested(at));
  }, [slide.beside, at, rested]);
  const ahead = useMemo(() => {
    const place = rested === null ? -1 : rested === NEW_SPACE ? ids.length : ids.indexOf(rested);
    if (place < 0) return [];
    return [ids[place - 1], rested, ids[place + 1]].flatMap((id) => {
      const found = id == null || id === at ? undefined : drawnSpaces.get(id);
      return found ? [found] : [];
    });
  }, [rested, ids, at, drawnSpaces]);

  // Which way `to` is from the window's space, by their order: 1 after, -1
  // before; null if either has no place.
  const sideOf = (to: number) => {
    const [from, next] = [at === null ? -1 : order(at), order(to)];
    return from < 0 || next < 0 ? null : next > from ? 1 : -1;
  };
  // A switch that fails leaves the content where it was.
  const showNow = useStableCallback((id: number) => {
    if (hasApp) appWindow.showSpace(id).catch(logFailureThen(slide.settle));
  });
  // While the content moves, the window's space may be chosen again, to go
  // back to it.
  const show = useStableCallback((id: number) => {
    if (id === at && !slide.beside) return;
    if (sideOf(id) === null) return showNow(id);
    slide.glideTo(id, () => showNow(id));
  });
  // The main menu's ⌃1 to ⌃9 come here, to glide as a press does.
  useEffect(() => (hasApp ? appWindow.onChooseSpace(show) : undefined), [show]);
  const startNewSpace = useStableCallback((profile?: string) => {
    if (making) return;
    const start = () => newSpace.start(profile ?? entry?.profile);
    // The form has nothing to draw before it starts: the content slides out
    // the short way, and the form in.
    const side = sideOf(NEW_SPACE);
    if (side === null) start();
    else slide.leave(side, start);
  });

  return (
    <ShownSpaceContext value={space}>
      <SwitchingContext value={{ show, showNow }}>
        <SlidingContext value={{ slide, beside, ahead }}>
          <ThemePickingContext value={{ pickedTheme, pickTheme, savePickedTheme }}>
            <MakingContext value={{ newSpace: newSpace.state, startNewSpace }}>
              <DrawnSpaceContext value={space}>{children}</DrawnSpaceContext>
            </MakingContext>
          </ThemePickingContext>
        </SlidingContext>
      </SwitchingContext>
    </ShownSpaceContext>
  );
}

const DrawnSpaceContext = createContext<Space | null>(null);

/**
 * Says which space what is under it draws: a space's content in the
 * sidebar, which may be a space beside the window's.
 */
export function DrawnSpace({ space, children }: { space: Space; children: ReactNode }) {
  return <DrawnSpaceContext value={space}>{children}</DrawnSpaceContext>;
}

/**
 * The space the content around it draws (`DrawnSpace`), or else the
 * window's. Content reads its space from here, not from `useShownSpace`, as
 * the sidebar draws the spaces beside the window's too.
 */
export function useDrawnSpace() {
  return useProvided(DrawnSpaceContext, "a SpaceProvider");
}
