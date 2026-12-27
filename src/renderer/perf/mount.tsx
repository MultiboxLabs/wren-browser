// Starts the run the app says this is, if it is one: the sidebar's
// performance run (run.tsx), an E2E test run (src/renderer/e2e/runner.tsx),
// or one of the website's screenshots (src/renderer/e2e/shots/run.tsx).
// Each runner loads lazily through dynamic import() only when its run config is
// active, and release channel builds (__PERF_RUNS__ === false) drop the
// dynamic imports so no perf or E2E chunk is emitted into dist/renderer/.

import { lazy, Suspense, useEffect, useState } from "react";
import { hasApp } from "@/ipc";
import { runConfig, type RunConfig } from "./run-data";

declare const __PERF_RUNS__: boolean;

const PerfRun = __PERF_RUNS__ ? lazy(() => import("./run").then((run) => ({ default: run.PerfRun }))) : null;
const E2ERun = __PERF_RUNS__ ? lazy(() => import("@/e2e/runner").then((e2e) => ({ default: e2e.E2ERun }))) : null;
const ShotRun = __PERF_RUNS__
  ? lazy(() => import("@/e2e/shots/run").then((shot) => ({ default: shot.ShotRun })))
  : null;
const SettingsShot = __PERF_RUNS__
  ? lazy(() => import("@/e2e/shots/settings").then((shot) => ({ default: shot.SettingsShot })))
  : null;

/** Inside the BrowserProvider, whose state the run watches. */
export function Perf() {
  const config = useRunConfig();
  if (!__PERF_RUNS__ || !config) return null;
  if (config.run === "e2e") return E2ERun && <Suspense>{<E2ERun config={config} />}</Suspense>;
  if (config.run === "shot") return ShotRun && <Suspense>{<ShotRun config={config} />}</Suspense>;
  return PerfRun && <Suspense>{<PerfRun config={config} />}</Suspense>;
}

/** The Settings window's part in a run, which is a screenshot's alone. */
export function SettingsPerf() {
  const config = useRunConfig();
  if (config?.run !== "shot") return null;
  return SettingsShot && <Suspense>{<SettingsShot config={config} />}</Suspense>;
}

/** The settings of the run this is; null for none, and until the app has said. */
function useRunConfig() {
  const [config, setConfig] = useState<RunConfig | null>(null);
  useEffect(() => {
    if (__PERF_RUNS__ && hasApp) runConfig().then(setConfig, () => {});
  }, []);
  return config;
}
