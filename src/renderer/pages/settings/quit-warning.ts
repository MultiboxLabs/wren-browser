import { useEffect, useState } from "react";
import { follow, hasApp, type QuitWarning, settings } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";

export type QuitWarningState = ReturnType<typeof useQuitWarning>;

const UNSUPPORTED_QUIT_WARNING: QuitWarning = { supported: false, on: false, managed: false };

/** The same warning the app menu toggles and Always Quit turns off. */
export function useQuitWarning() {
  const [state, show] = useState<QuitWarning | null>(hasApp ? null : { supported: true, on: true, managed: false });
  useEffect(() => {
    if (!hasApp) return;
    // A failed lookup must not leave the Settings window waiting to open.
    return follow(
      () => settings.quitWarning().catch(logFailureThen(() => UNSUPPORTED_QUIT_WARNING)),
      settings.onQuitWarningChanged,
      show
    );
  }, []);
  const set = (on: boolean) => {
    if (hasApp) settings.setQuitWarning(on).catch(logFailure);
    else show({ supported: true, on, managed: false });
  };
  return { state, set };
}
