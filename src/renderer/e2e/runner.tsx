// Runs E2E scenarios sequentially inside a real Dev Wren.app window
// (`scripts/e2e.ts`). Dynamically imported by `src/renderer/perf/mount.tsx`
// only when `runConfig()` returns `{ run: "e2e", ... }`.

import { useEffect } from "react";
import { appWindow, perf } from "@/ipc";
import { type E2EConfig, report } from "@/perf/run-data";
import type { ScenarioName } from "./catalog";
import { addSpace, hasHeard } from "./run-spaces";
import { shieldFromPointer } from "./dragging";
import { until } from "./wait";
import { type E2EScenario, type E2EStep, everyTabHasRow, noPinOpenTwice, resetWindow } from "./harness";
import { HearsSpaces } from "./hears";
import { downloadsScenario } from "./scenarios/downloads";
import { layoutsScenario } from "./scenarios/layouts";
import { omniboxFindScenario } from "./scenarios/omnibox-find";
import { peeksScenario } from "./scenarios/peeks";
import { sidebarDragsScenario } from "./scenarios/sidebar-drags";
import { spacesScenario } from "./scenarios/spaces";
import { windowScenario } from "./scenarios/window";

/** How long a single E2E step may take before it fails. */
const STEP_TIMEOUT_MS = 20_000;

const REGISTRY: Record<ScenarioName, E2EScenario> = {
  "sidebar-drags": sidebarDragsScenario,
  peeks: peeksScenario,
  spaces: spacesScenario,
  "omnibox-find": omniboxFindScenario,
  downloads: downloadsScenario,
  window: windowScenario,
  layouts: layoutsScenario
};

/** Inside the BrowserProvider, whose tabs the run reads. */
export function E2ERun({ config }: { config: E2EConfig }) {
  useEffect(() => {
    run(config)
      .catch((error) => report({ kind: "failed", error: String(error) }))
      .finally(perf.done);
  }, []);
  return <HearsSpaces />;
}

async function run(config: E2EConfig) {
  shieldFromPointer();
  const primarySpace = await until(
    async () => {
      const space = await appWindow.space();
      return space?.kind === "space" ? space.id : null;
    },
    () => "The window is on no space."
  );
  addSpace(primarySpace);
  await until(
    () => hasHeard(primarySpace),
    () => "The page has no tabs of the window's space."
  );

  for (const name of config.scenarios) {
    const scenario = REGISTRY[name as ScenarioName];
    if (!scenario) throw new Error(`Unknown E2E scenario: ${name}`);

    await resetWindow(primarySpace, config.url);

    const scenes = scenario({ url: config.url, otherOrigin: config.otherOrigin, primarySpace });
    for (const scene of scenes) {
      for (const [at, step] of scene.steps.entries()) {
        const failed = await wrongWith(step);
        // A step known to fail must: one that passes has had its mark left on.
        const wrong = step.fails && failed === null ? "It is marked as failing, and passes." : failed;
        const known = step.fails && failed !== null ? step.fails : null;
        const untried = wrong === null ? [] : scene.steps.slice(at + 1).map((next) => next.name);
        await report({ kind: "e2e", scenario: name, scene: scene.name, name: step.name, wrong, known, untried });
        if (wrong !== null) break;
      }
    }
  }
}

/** What went wrong with a step: its error, or a broken invariant; null for nothing. */
async function wrongWith(step: E2EStep) {
  let timer = 0;
  const late = new Promise<never>((_, reject) => {
    timer = window.setTimeout(() => reject(new Error("It took too long.")), STEP_TIMEOUT_MS);
  });
  const check = async () => {
    await step.does();
    if (step.checkInvariants !== false) {
      await everyTabHasRow();
      noPinOpenTwice();
    }
  };
  try {
    await Promise.race([check(), late]);
    return null;
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  } finally {
    window.clearTimeout(timer);
  }
}
