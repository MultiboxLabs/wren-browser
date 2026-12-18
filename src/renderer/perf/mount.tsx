// Starts the run the app says this is, if it is one: the sidebar's
// performance run (run.tsx), or an E2E test run (src/renderer/e2e/runner.tsx).
// Each runner loads lazily through dynamic import() only when its run config is
// active, and release channel builds (__PERF_RUNS__ === false) drop both
// dynamic imports so no perf or E2E chunk is emitted into dist/renderer/.

import { lazy, Suspense, useEffect, useState } from "react";
import { hasApp, perf, type RunConfig } from "@/ipc";

declare const __PERF_RUNS__: boolean;

const PerfRun = __PERF_RUNS__ ? lazy(() => import("./run").then((run) => ({ default: run.PerfRun }))) : null;
const E2ERun = __PERF_RUNS__ ? lazy(() => import("@/e2e/runner").then((e2e) => ({ default: e2e.E2ERun }))) : null;

/** Inside the BrowserProvider, whose state the run watches. */
export function Perf() {
  const [config, setConfig] = useState<RunConfig | null>(null);
  useEffect(() => {
    if (__PERF_RUNS__ && hasApp) perf.config().then(setConfig, () => {});
  }, []);
  if (!__PERF_RUNS__ || !config) return null;
  if (config.run === "e2e") return E2ERun && <Suspense>{<E2ERun config={config} />}</Suspense>;
  return PerfRun && <Suspense>{<PerfRun config={config} />}</Suspense>;
}
