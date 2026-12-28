// How a space is drawn: one of the app's, or one made up for a window that
// shows none, such as one on a profile, one that makes a space, or one of
// Wren's own.

import type { NewSpace, ProfileEntry, SpaceEntry, SpaceTheme, WindowProfile } from "@/ipc";
import { strings } from "@/strings";
import { contentScheme, defaultTheme, primaryHex } from "@/utils/theme/theme";

/** What a new space has: a dot, as the space switcher shows one being made. */
export const DEFAULT_ICON = "lucide:dot";

// The icons of a window on a profile, and of its off-the-record side, which a
// space can't have (features/space/space-icon.tsx).
const PROFILE_ICON = "lucide:circle-user-round";
const OFF_THE_RECORD_ICON = "lucide:hat-glasses";

/** What is coloured by a profile while its colour is not known: the profiles are not read yet. */
const NO_PROFILE_COLOR = "#8e8e93";

export type Space = {
  /** Its ID in the app's database; 0 for a made-up one, and `NEW_SPACE` for the one being made. */
  id: number;
  name: string;
  /** `lucide:` and an icon's name, or an emoji. */
  icon: string;
  /** What the window is drawn with while the space is shown (features/space/space-background.tsx). */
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
const profileSpace = ({ id, offTheRecord }: WindowProfile, entry: ProfileEntry | undefined): Space =>
  drawn(0, {
    name: offTheRecord ? strings.sidebar.spaces.incognito : (entry?.name ?? id),
    icon: offTheRecord ? OFF_THE_RECORD_ICON : PROFILE_ICON,
    theme: offTheRecord ? OFF_THE_RECORD_THEME : defaultTheme(entry?.color ?? NO_PROFILE_COLOR)
  });

/**
 * A space being made, as it is so far: drawn at once in each colour the user
 * picks, not tweened to it (`themeKey`). So is what stands for one not made
 * yet, as onboarding does for the first.
 */
export const draftSpace = (
  theme: SpaceTheme,
  { name, icon }: Omit<NewSpace, "theme"> = { name: personal.name, icon: DEFAULT_ICON }
): Space => drawn(NEW_SPACE, { name: name.trim() || strings.sidebar.spaces.newSpace, icon, theme });

/**
 * The space a window shows: the one a Mini Wren was opened from, one made up
 * for its profile, the one it makes (`draft`), or the app's it is on
 * (`listed`), drawn already. Until the spaces are read, a made-up one stands
 * in for the app's, by its ID (`current`).
 */
export function shownSpace({
  openedFrom,
  profile,
  profileEntry,
  draft,
  listed,
  current
}: {
  openedFrom?: SpaceEntry;
  profile: WindowProfile | null;
  profileEntry?: ProfileEntry;
  draft?: NewSpace;
  listed?: Space;
  current: number | null;
}): Space {
  if (openedFrom) return spaceOf(openedFrom);
  if (profile) return profileSpace(profile, profileEntry);
  if (draft) return draftSpace(draft.theme, draft);
  return listed ?? (current === null ? personal : { ...personal, id: current });
}
