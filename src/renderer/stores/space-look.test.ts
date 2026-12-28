import { describe, expect, test } from "bun:test";
import type { SpaceEntry, WindowProfile } from "@/ipc";
import { strings } from "@/strings";
import { defaultTheme, primaryHex } from "@/utils/theme/theme";
import { DEFAULT_ICON, draftSpace, NEW_SPACE, personal, shownSpace, spaceOf, themeKey } from "./space-look";

const entry = (id: number, name: string): SpaceEntry => ({
  id,
  profile: "p",
  name,
  icon: "lucide:star",
  theme: defaultTheme("#ff0000")
});
const profile = (offTheRecord: boolean): WindowProfile => ({ id: "p", offTheRecord });
const nothing = { profile: null, current: null };

describe("shownSpace", () => {
  const listed = spaceOf(entry(3, "Work"));

  test("is the app's space, the object it was drawn as already", () => {
    expect(shownSpace({ ...nothing, listed, current: 3 })).toBe(listed);
  });

  test("is made up until the app has said, under the space's ID once that is known", () => {
    expect(shownSpace(nothing)).toBe(personal);
    expect(shownSpace({ ...nothing, current: 3 })).toEqual({ ...personal, id: 3 });
  });

  test("is made up for a profile, in its colour and under its name, or as incognito", () => {
    const shown = shownSpace({
      ...nothing,
      profile: profile(false),
      profileEntry: { id: "p", name: "Main", color: "#00ff00" }
    });
    expect(shown).toMatchObject({ id: 0, name: "Main", color: primaryHex(defaultTheme("#00ff00")) });
    expect(shownSpace({ ...nothing, profile: profile(false) }).name).toBe("p");
    const incognito = shownSpace({ ...nothing, profile: profile(true) });
    expect(incognito).toMatchObject({ name: strings.sidebar.spaces.incognito, scheme: "dark" });
    expect(incognito.icon).not.toBe(shown.icon);
  });

  test("is the space being made, before the one the window left", () => {
    const draft = { name: "  ", icon: "lucide:star", theme: defaultTheme("#0000ff") };
    const shown = shownSpace({ ...nothing, draft, listed });
    expect(shown).toMatchObject({ id: NEW_SPACE, name: strings.sidebar.spaces.newSpace, icon: "lucide:star" });
    expect(shownSpace({ ...nothing, draft: { ...draft, name: " Home " } }).name).toBe("Home");
  });

  test("is the space a Mini Wren was opened from, before its profile's", () => {
    const shown = shownSpace({ ...nothing, openedFrom: entry(4, "Home"), profile: profile(false) });
    expect(shown).toMatchObject({ id: 4, name: "Home" });
  });
});

test("a theme tweens to the next, but not while one is picked or a space is made", () => {
  const [red, blue] = [defaultTheme("#ff0000"), defaultTheme("#0000ff")];
  const space = { ...personal, id: 3, theme: red };
  expect(themeKey(space)).not.toBe(themeKey({ ...space, theme: blue }));
  expect(themeKey({ ...space, picking: true })).toBe(themeKey({ ...space, theme: blue, picking: true }));
  expect(themeKey(draftSpace(red))).toBe(themeKey(draftSpace(blue)));
});

test("a space not made yet has the first space's name and a new one's icon", () => {
  expect(draftSpace(defaultTheme())).toMatchObject({ id: NEW_SPACE, name: personal.name, icon: DEFAULT_ICON });
});
