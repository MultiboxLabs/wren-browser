// What the Library shows: the profiles, their spaces and the boosts. The
// profiles and the spaces are the app's; the boosts are not real yet, and
// are made up here.

import { useEffect, useRef, useState } from "react";
import {
  type AdBlock,
  adBlock,
  hasApp,
  type NewSpace,
  type ProfileEntry,
  profiles,
  type SpaceEntry,
  spaces
} from "@/ipc";
import { logFailureThen } from "@/utils/log";

/**
 * The user's profiles, as the app lists them, while `open`: read again each
 * time the Library opens, as another window may have made one since, and as
 * the spaces change while it is open. `profiles` is null until the first
 * reading, and `failed` if that one could not be made (a later one that
 * fails leaves the last list, which is still the best there is); `reload`
 * tries again. `create` makes a profile and answers with it,
 * `rename` and `remove` change one, and each rejects if the app can't;
 * `openWindow` opens a window for one.
 */
export function useProfiles(open: boolean) {
  // Outside the app (Vite in a browser) there is nothing to wait for.
  const [list, setList] = useState<ProfileEntry[] | null>(hasApp ? null : []);
  const [failed, setFailed] = useState(false);
  const refresh = () => {
    setFailed(false);
    return profiles.list().then(
      setList,
      logFailureThen(() => setFailed(true))
    );
  };
  useEffect(() => {
    if (open && hasApp) refresh();
  }, [open]);
  // A profile comes or goes with its spaces, in this window or another.
  useEffect(() => (open && hasApp ? spaces.onChanged(() => void refresh()) : undefined), [open]);
  const create = async (name: string) => {
    const entry = await profiles.create(name);
    setList((list) => {
      const known = list ?? [];
      return known.some(({ id }) => id === entry.id) ? known : [...known, entry];
    });
    return entry;
  };
  // The app's list says what changed, as it may have changed nothing.
  const rename = async (id: string, name: string) => {
    await profiles.rename(id, name);
    await refresh();
  };
  const remove = async (id: string) => {
    await profiles.delete(id);
    await refresh();
  };
  // One deleted in the meantime fails it: the list is read again, without it.
  const openWindow = (id: string) => void profiles.openWindow(id).catch(logFailureThen(refresh));
  return { profiles: list, failed, reload: refresh, create, rename, remove, openWindow };
}

/**
 * The user's spaces, as the app lists them, while `open`: read again each
 * time the Library opens, and whenever they change while it is open, here or
 * in another window. Shaped as `useProfiles` is: `spaces` is null until the
 * first reading, `failed` if it could not be made, and each of `update`,
 * `move` and `remove` rejects if the app can't. A space is made in the sidebar (new-space.ts).
 */
export function useSpaces(open: boolean) {
  const [list, setList] = useState<SpaceEntry[] | null>(hasApp ? null : []);
  const [failed, setFailed] = useState(false);
  const refresh = () => {
    setFailed(false);
    return spaces.list().then(
      setList,
      logFailureThen(() => setFailed(true))
    );
  };
  useEffect(() => {
    if (open && hasApp) refresh();
  }, [open]);
  useEffect(() => (open && hasApp ? spaces.onChanged(() => void refresh()) : undefined), [open]);
  // The app tells every window of a change, this one too, which reads it
  // again. An edit is in the list by the time it is done, so what previewed
  // it can go without the space showing as it was.
  const update = async (id: number, change: Partial<NewSpace>) => {
    const updated = await spaces.update(id, change);
    setList((list) => list && list.map((space) => (space.id === id ? updated : space)));
  };
  const move = async (id: number, index: number) => {
    await spaces.move(id, index);
  };
  const remove = async (id: number) => {
    await spaces.delete(id);
  };
  return { spaces: list, failed, reload: refresh, update, move, remove };
}

/**
 * The selected profile's ad blocker, read as it is selected and followed as it
 * changes, here, in another window or on Chromium's extensions page.
 * `adBlock` is null while there is nothing to turn on or off: until it is
 * read, while the profile has none (it installs as the profile first loads),
 * or once the app could not read it. `toggle` turns it on or off at once; if
 * the app can't, it is read again.
 */
export function useAdBlock(profileId: string | null) {
  // Whose it is, so a profile selected next never shows the last one's.
  const [read, setRead] = useState<{ profileId: string; adBlock: AdBlock | null } | null>(null);
  // Bumped with each profile selected and each state shown: a call's answer
  // is out of date once it was bumped since the call.
  const generation = useRef(0);
  const show = (profileId: string, state: AdBlock | null) => {
    generation.current++;
    setRead({ profileId, adBlock: state });
  };
  const showAnswer = (profileId: string, call: Promise<AdBlock | null>) => {
    const asked = generation.current;
    void call.catch(logFailureThen(() => null)).then((state) => {
      if (generation.current === asked) show(profileId, state);
    });
  };
  useEffect(() => {
    generation.current++;
    if (!profileId || !hasApp) return;
    showAnswer(profileId, adBlock.get(profileId));
    return adBlock.onChanged((change) => {
      if (change.profileId === profileId) show(profileId, change.adBlock);
    });
  }, [profileId]);
  const shown = read?.profileId === profileId ? read.adBlock : null;
  const toggle = () => {
    if (!profileId || !shown?.canChange) return;
    const enabled = !shown.enabled;
    show(profileId, { ...shown, enabled });
    showAnswer(profileId, adBlock.set(profileId, enabled).catch(logFailureThen(() => adBlock.get(profileId))));
  };
  return { adBlock: shown, toggle };
}

/** A site's own styles and scripts, made by the user. */
export type Boost = { id: string; name: string; host: string; on: boolean };

export const boosts: Boost[] = [
  { id: "slack-compact", name: "Compact Sidebar", host: "app.slack.com", on: true },
  { id: "slack-quiet", name: "Hide Huddles", host: "app.slack.com", on: false },
  { id: "wikipedia", name: "Wider Articles", host: "en.wikipedia.org", on: true },
  { id: "gemini", name: "My Boost", host: "gemini.google.com", on: true },
  { id: "mail", name: "Calm Inbox", host: "mail.google.com", on: true },
  { id: "youtube", name: "Hide Shorts", host: "music.youtube.com", on: false },
  { id: "x", name: "Focus Mode", host: "x.com", on: true },
  { id: "apple", name: "My Boost", host: "www.apple.com", on: false },
  { id: "disney", name: "Auto Login To Profile", host: "www.disneyplus.com", on: true },
  { id: "dark", name: "Dark Mode", host: "news.ycombinator.com", on: true },
  { id: "roblox", name: "My Roblox Boost", host: "www.roblox.com", on: true },
  { id: "github", name: "Bigger Diffs", host: "github.com", on: false }
];
