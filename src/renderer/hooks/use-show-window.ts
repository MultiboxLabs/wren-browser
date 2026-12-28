import { useEffect } from "react";
import { appWindow, hasApp } from "@/ipc";
import { logFailure } from "@/utils/log";

/**
 * Shows the window once what the page has drawn is on screen: the first
 * frame after the page is `ready` to be seen has painted by the second
 * animation frame. Until then the app keeps the window hidden, so it never
 * opens empty, or as it is not to be.
 */
export function useShowWindow(ready = true) {
  useEffect(() => {
    if (!hasApp || !ready) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => void appWindow.show().catch(logFailure));
    });
    return () => cancelAnimationFrame(frame);
  }, [ready]);
}
