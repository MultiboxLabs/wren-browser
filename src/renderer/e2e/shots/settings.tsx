// The Settings window's part in a shot of it (`archiveSetting` in catalog.ts):
// it opens the pane and the menu itself, as the browser window's page can't
// reach into it.

import { useEffect } from "react";
import { appWindow } from "@/ipc";
import { report, type ShotConfig } from "@/perf/run-data";
import { shieldFromPointer } from "@/e2e/dragging";
import { until } from "@/e2e/wait";
import { sleep } from "@/perf/frames";
import { strings } from "@/strings";
import { SHOTS } from "./catalog";
import { place, startOnce } from "./pages";

export function SettingsShot({ config }: { config: ShotConfig }) {
  useEffect(() => startOnce(() => open(config)), []);
  return null;
}

async function open(config: ShotConfig) {
  const state = SHOTS.find((shot) => shot.name === config.shot)?.state;
  if (state?.kind !== "archiveSetting") return;
  shieldFromPointer();
  await place(state.size, config);
  const pane = await until(
    () => [...document.querySelectorAll("button")].find((button) => button.textContent === strings.settings.panes.tabs),
    () => "Settings has no Tabs pane."
  );
  pane.click();
  const menu = await until(
    // The pane before it has a menu too.
    () =>
      document.body.textContent?.includes(strings.settings.archiveTabsAfter.about)
        ? document.querySelector(".settings-pop-up, .settings-combo")
        : null,
    () => "The Tabs pane has no menu."
  );
  // Once the window has come in, as a menu closes when its window goes out of use.
  await sleep(500);
  menu.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0 }));
  await until(
    () => document.querySelector("[role=menuitemradio]"),
    () => "Archive Tabs After's menu did not open."
  );
  await until(appWindow.active, () => "Settings went out of use.");
  await report({ kind: "ready" });
}
