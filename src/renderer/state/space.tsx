// The space the window shows: the app's, with its name, icon and colour, and
// the spaces it can switch to. Its tabs are the Browser's (browser.tsx), its
// favourites and pins the app's (pins.ts). The space drawn before the window
// knows its own, and outside the app, is made up here. A window on a profile
// shows a space made up for the profile, and has none to switch to.
// A window on no space, while the user makes one, shows that one as it is so
// far (new-space.ts). A Mini Wren is on its profile, and takes the colour
// of the space it was opened from, if it was from one.

import {
  createContext,
  type Dispatch,
  type ReactNode,
  type SetStateAction,
  startTransition,
  useContext,
  useEffect,
  useEffectEvent,
  useMemo,
  useState
} from "react";
import { DEFAULT_ICON, OFF_THE_RECORD_ICON, PROFILE_ICON } from "@/components/space/space-icon";
import {
  appWindow,
  follow,
  hasApp,
  type NewSpace,
  type ProfileEntry,
  type SpaceEntry,
  type SpaceTheme,
  type WindowMiniWren,
  type WindowProfile,
  type WindowSpace
} from "@/ipc";
import { strings } from "@/strings";
import { logFailureThen } from "@/utils/log";
import { contentScheme, defaultTheme, primaryHex } from "@/utils/theme/theme";
import { useProfiles, useSpaces } from "./library";
import { NO_PROFILE_COLOR, type NewSpaceState, type SpaceDraft, useNewSpace } from "./new-space";
import { type SpaceSlide, useSpaceSlide } from "./space-slide";

/** A tab of the Browser. */
export type Tab = {
  id: number;
  title: string;
  url: string;
  favicon?: string | null;
  /** A tab of the Browser's group's ID. */
  group?: string | null;
  /** A tab of the Browser's split's ID. */
  split?: string | null;
  /** Its page captures a window or a screen. */
  capturingScreen?: boolean;
  /** Something captures its page, such as a call it is shared to. */
  beingCaptured?: boolean;
  /** Its page records from the camera. */
  camera?: boolean;
  /** Its page records from the microphone. */
  microphone?: boolean;
  /** Its page plays sound, or just did, muted or not. */
  audible?: boolean;
  /** Its sound is muted. */
  muted?: boolean;
};
export type Space = {
  /** Its ID in the app's database; 0 for a made-up one, and `NEW_SPACE` for the one being made. */
  id: number;
  name: string;
  /** `lucide:` and an icon's name, or an emoji. */
  icon: string;
  /** What the window is drawn with while the space is shown (components/space/space-background.tsx). */
  theme: SpaceTheme;
  /**
   * The theme's primary colour, which the text and fills are made from:
   * #rrggbb, in Display P3, as macOS's colour picker gives it.
   */
  color: string;
  /**
   * The window's scheme while the space is shown, as its theme's appearance
   * makes it: its blur, its buttons, and the text and fills on it. What is
   * over the window (menus, popovers, the omnibox) takes the system's.
   */
  scheme: "light" | "dark";
  /** Its theme is one the user is picking for it, not yet saved. */
  picking?: boolean;
};

/** A theme being picked for a space, which its window draws it with until it is saved or let go. */
export type PickedTheme = { id: number; theme: SpaceTheme };

/** The ID the space being made is drawn with, and has its place by, after the last space. */
export const NEW_SPACE = -1;

/**
 * What the window's colours tween with as it changes: its theme, as another
 * space's is shown or the shown one's is changed. The space being made keeps
 * one, and so does one whose theme is being picked, as the colours are drawn
 * at once as the user picks them.
 */
export const themeKey = ({ id, theme, picking }: Space) =>
  id === NEW_SPACE ? "new-space" : picking ? `picking ${id}` : JSON.stringify(theme);

export const personal: Space = {
  id: 0,
  name: strings.sidebar.spaces.personal,
  icon: DEFAULT_ICON,
  theme: defaultTheme("#6f00ff"),
  color: "#6f00ff",
  scheme: "dark"
};

/** A grey with no hue, so the text and fills made from it are neutral. */
const NEUTRAL = "#8e8e93";

/**
 * A made-up space in no colour, light or dark as `scheme` says: for a window
 * of Wren's own that shows no space, such as the Settings window, or
 * onboarding before a theme is picked.
 */
export const neutralSpace = (scheme: "light" | "dark"): Space => ({
  ...personal,
  theme: defaultTheme(NEUTRAL),
  color: NEUTRAL,
  scheme
});

/** A space as the window draws it, by its ID, or 0 for a made-up one. */
const drawn = (id: number, { name, icon, theme }: NewSpace): Space => ({
  id,
  name,
  icon,
  theme,
  color: primaryHex(theme),
  scheme: contentScheme(theme)
});

/** One of the spaces, as the window draws it. */
export const spaceOf = (entry: SpaceEntry): Space => drawn(entry.id, entry);

/** A profile's off-the-record side is drawn all but black, whatever the profile's colour. */
const OFF_THE_RECORD_THEME: SpaceTheme = { ...defaultTheme("#0c0c0d"), appearance: "dark", intensity: 1 };

/** The space made up for a window on a profile, named for it, in its colour. */
const ofProfile = ({ id, offTheRecord }: WindowProfile, entry: ProfileEntry | undefined): Space =>
  drawn(0, {
    name: offTheRecord ? strings.sidebar.spaces.incognito : (entry?.name ?? id),
    icon: offTheRecord ? OFF_THE_RECORD_ICON : PROFILE_ICON,
    theme: offTheRecord ? OFF_THE_RECORD_THEME : defaultTheme(entry?.color ?? NO_PROFILE_COLOR)
  });

/** The space being made, as it is so far. */
const ofDraft = (draft: SpaceDraft): Space =>
  drawn(NEW_SPACE, {
    name: draft.name.trim() || strings.sidebar.spaces.newSpace,
    icon: draft.icon,
    theme: draft.theme
  });

type SpaceState = {
  /** The space shown in the window. */
  space: Space;
  /** Every space, of any profile, in the user's order; none in a window on a profile, but a Mini Wren, whose page can go to any. */
  spaces: SpaceEntry[];
  /** The profile the window shows, rather than spaces; null for a window of spaces. */
  profile: WindowProfile | null;
  /** The space being made, while the window is on none. */
  newSpace: NewSpaceState | null;
  /** Puts the window on no space, to make one in `profile`, or else in the current space's profile. */
  startNewSpace: (profile?: string) => void;
  /** Moves a space to `index` among every space; rejects if the app can't. */
  moveSpace: (id: number, index: number) => Promise<void>;
  /** The theme being picked for one of the spaces, which this window alone draws it with; null for none. */
  pickedTheme: PickedTheme | null;
  /** Draws a space with a theme as it is picked, or with null, each as it is saved. */
  pickTheme: Dispatch<SetStateAction<PickedTheme | null>>;
  /** Saves the theme being picked, which is then the space's own; rejects if the app can't, and it is still being picked. */
  savePickedTheme: () => Promise<void>;
  /** Brings a space forward in the window, the content gliding to it, drawn beside the old one's. */
  show: (id: number) => void;
  /** Brings a space forward at once: a swipe, whose fingers slid the old one out. */
  showNow: (id: number) => void;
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

/** The spaces the window can show, and the profile it is on: what changes seldom, unlike the rest of `SpaceState`. */
type SpaceList = Pick<SpaceState, "spaces" | "profile">;

/** A space drawn beside the window's, in its slot: how many spaces over, negative before. */
export type DrawnBeside = { slot: number; space: Space };

const SpaceContext = createContext<SpaceState | null>(null);
const SpaceListContext = createContext<SpaceList | null>(null);

export function SpaceProvider({
  miniWren = null,
  children
}: {
  miniWren?: WindowMiniWren | null;
  children: ReactNode;
}) {
  const { spaces: entries, move: moveSpace, update: updateSpace } = useSpaces(true);
  const { profiles: listed } = useProfiles(true);
  const [onSpace, setOnSpace] = useState<WindowSpace | null>(null);
  useEffect(() => (hasApp ? follow(appWindow.space, appWindow.onSpace, setOnSpace) : undefined), []);
  const current = onSpace?.kind === "space" ? onSpace.id : null;
  const making = onSpace?.kind === "newSpace";
  const [profile, setProfile] = useState<WindowProfile | null>(null);
  useEffect(() => (hasApp ? follow(appWindow.profile, appWindow.onProfile, setProfile) : undefined), []);
  const spaces = useMemo(() => (profile && !miniWren ? [] : (entries ?? [])), [entries, profile, miniWren]);
  // Where the window is among the spaces: the one being made is after the last.
  const at = making ? NEW_SPACE : current;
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
  const savePickedTheme = async () => {
    if (!pickedTheme) return;
    await updateSpace(pickedTheme.id, { theme: pickedTheme.theme });
    pickTheme(null);
  };
  const entry = spaces.find(({ id }) => id === current);
  const listedSpace = entry && drawnSpaces.get(entry.id);
  const profileEntry = profile ? listed?.find(({ id }) => id === profile.id) : undefined;
  const openedFrom = miniWren?.space != null ? entries?.find(({ id }) => id === miniWren.space) : undefined;
  // Until the spaces are read, the made-up one stands in, as the window's.
  const space = useMemo(
    () =>
      openedFrom
        ? drawn(openedFrom.id, openedFrom)
        : profile
          ? ofProfile(profile, profileEntry)
          : draft
            ? ofDraft(draft)
            : (listedSpace ?? (current === null ? personal : { ...personal, id: current })),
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
  const list = useMemo(() => ({ spaces, profile }), [spaces, profile]);

  // Which way `to` is from the window's space, by their order: 1 after, -1
  // before; null if either has no place.
  const sideOf = (to: number) => {
    const [from, next] = [at === null ? -1 : order(at), order(to)];
    return from < 0 || next < 0 ? null : next > from ? 1 : -1;
  };
  // A switch that fails leaves the content where it was.
  const showNow = (id: number) => {
    if (hasApp) appWindow.showSpace(id).catch(logFailureThen(slide.settle));
  };
  // While the content moves, the window's space may be chosen again, to go
  // back to it.
  const show = (id: number) => {
    if (id === at && !slide.beside) return;
    if (sideOf(id) === null) return showNow(id);
    slide.glideTo(id, () => showNow(id));
  };
  // The main menu's ⌃1 to ⌃9 come here, to glide as a press does.
  const chosen = useEffectEvent((id: number) => show(id));
  useEffect(() => (hasApp ? appWindow.onChooseSpace(chosen) : undefined), []);
  const startNewSpace = (profile?: string) => {
    if (making) return;
    const start = () => newSpace.start(profile ?? entry?.profile);
    // The form has nothing to draw before it starts: the content slides out
    // the short way, and the form in.
    const side = sideOf(NEW_SPACE);
    if (side === null) start();
    else slide.leave(side, start);
  };

  return (
    <SpaceContext
      value={{
        space,
        spaces,
        profile,
        newSpace: newSpace.state,
        startNewSpace,
        moveSpace,
        pickedTheme,
        pickTheme,
        savePickedTheme,
        show,
        showNow,
        slide,
        beside,
        ahead
      }}
    >
      <SpaceListContext value={list}>
        <DrawnSpaceContext value={space}>{children}</DrawnSpaceContext>
      </SpaceListContext>
    </SpaceContext>
  );
}

/** The space shown in the window, from the SpaceProvider around it. */
export function useSpace() {
  const state = useContext(SpaceContext);
  if (!state) throw new Error("useSpace is used outside a SpaceProvider");
  return state;
}

/**
 * The spaces the window can show, and the profile it is on, from the
 * SpaceProvider around it: for what is drawn of every row, which
 * `useSpace` would draw again each time the content moves.
 */
export function useSpaceList() {
  const list = useContext(SpaceListContext);
  if (!list) throw new Error("useSpaceList is used outside a SpaceProvider");
  return list;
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
 * window's. Content reads its space from here, not `useSpace().space`, as
 * the sidebar draws the spaces beside the window's too.
 */
export function useDrawnSpace() {
  const drawnSpace = useContext(DrawnSpaceContext);
  if (!drawnSpace) throw new Error("useDrawnSpace is used outside a SpaceProvider");
  return drawnSpace;
}
