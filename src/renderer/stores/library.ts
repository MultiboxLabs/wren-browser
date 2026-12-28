// What the Library shows: the profiles, their spaces and the boosts. The
// profiles and the spaces are the app's; the boosts are not real yet, and
// are made up here.

import { useEffect, useRef, useState } from "react";
import { type AdBlock, adBlock, hasApp } from "@/ipc";
import { logFailureThen } from "@/utils/log";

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
