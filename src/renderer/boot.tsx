// First, so a run that counts renders hooks into React before it loads.
import "./perf/renders";
import { type ComponentType, StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { appWindow, hasApp } from "./ipc";
import { drawsGlass } from "@/utils/glass";
import { logFailure } from "@/utils/log";
import { chosenPlatform } from "@/utils/platform";

// What every page starts with: pages/<name>/main.tsx shows its page with
// `boot`. Each page is an entry of its own (pages/<name>/index.html), so its
// HTML preloads all of its code, and the page draws once, complete.

// Styles that differ by platform key off this.
const agent = navigator.userAgent;
document.documentElement.dataset.platform =
  chosenPlatform ?? (agent.includes("Mac") ? "mac" : agent.includes("Windows") ? "windows" : "linux");
// Drawn as Windows', the page draws its window's buttons, so the Mac's own go.
if (hasApp && chosenPlatform === "windows") appWindow.setButtons(null).catch(logFailure);
if (drawsGlass) document.documentElement.dataset.glass = "";

// The system's appearance, light or dark, which what is over the window
// takes, where the window takes its space's (index.css).
const systemDark = matchMedia("(prefers-color-scheme: dark)");
const showSystemScheme = () => {
  document.documentElement.dataset.systemScheme = systemDark.matches ? "dark" : "light";
};
showSystemScheme();
systemDark.addEventListener("change", showSystemScheme);

// A window's page keeps it hidden until it shows it (useShowWindow). One that
// fails to render shows it anyway, as it is. A page that is not a window's
// has nothing to show, and the call fails.
const showAnyway = (error: unknown) => {
  if (hasApp) appWindow.show().catch(logFailure);
  reportError(error);
};

export function boot(Page: ComponentType) {
  createRoot(document.getElementById("root")!, { onUncaughtError: showAnyway }).render(
    <StrictMode>
      <Page />
    </StrictMode>
  );
}
