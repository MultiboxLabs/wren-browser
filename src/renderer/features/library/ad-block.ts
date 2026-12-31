import { useEffect, useRef, useState } from "react";
import { type AdBlock, adBlock, hasApp } from "@/ipc";
import { logFailureThen } from "@/utils/log";

/**
 * The selected profile's ad blocker, read as it is selected and followed as it
 * changes, here, in another window or on Chromium's extensions page.
 * `adBlock` is undefined until it is read, and null while there is nothing to
 * turn on or off: while the profile has none (it installs as the profile first
 * loads), or once the app could not read it. `toggle` turns it on or off at
 * once; if the app can't, it is read again.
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
  // With no app there is nothing to wait for.
  const unread = hasApp ? undefined : null;
  const shown = read?.profileId === profileId ? read.adBlock : unread;
  const toggle = () => {
    if (!profileId || !shown?.canChange) return;
    const enabled = !shown.enabled;
    show(profileId, { ...shown, enabled });
    showAnswer(profileId, adBlock.set(profileId, enabled).catch(logFailureThen(() => adBlock.get(profileId))));
  };
  return { adBlock: shown, toggle };
}
