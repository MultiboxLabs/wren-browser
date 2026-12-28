// The `sidebar-drags` E2E scenario: ports the sidebar drag, menu, multi-select,
// folder, favourite and cross-space checks from `drag-scenes.ts` cleanly into
// the scenario-based runner, preserving `tabWithoutRow`, `pinOpenTwice` and
// `Step.fails` invariants.

import { browser } from "@/ipc";
import { scenes } from "@/e2e/drag-scenes";
import { shows } from "@/e2e/drag-steps";
import { closeOmnibox } from "@/e2e/dragging";
import { shownOn, spaces } from "@/e2e/run-spaces";
import { emptied, type E2EScenario } from "@/e2e/harness";

// A sidebar of `count` new tabs, as `fresh` leaves it, after which each space
// a scene made has nothing.
const numbered = (count: number) =>
  [`tabs ${[...Array(count).keys()].join(" ")}`, ...spaces.slice(1).map(() => "nothing")].join(" / ");

/**
 * Leaves the window on its first space, with no pins, and `count` new tabs
 * in its list, numbered from the top. The spaces a scene made stay, with
 * nothing in them.
 */
async function fresh(url: string, count: number) {
  const [first, ...made] = spaces;
  for (const space of made) {
    await shownOn(space);
    await emptied(space);
  }
  await shownOn(first);
  await emptied(first, async () => {
    // A new tab opens at the top.
    for (let number = count - 1; number >= 0; number--) await browser.open(`${url}/tab/${number}`);
  });
  closeOmnibox();
}

export const sidebarDragsScenario: E2EScenario = ({ url }) =>
  scenes(url).map((scene) => ({
    name: scene.name,
    steps: [
      {
        name: "a sidebar of new tabs",
        does: async () => {
          await fresh(url, scene.tabs);
          await shows(numbered(scene.tabs));
        }
      },
      ...scene.steps.map((step) => ({
        name: step.name,
        fails: step.fails,
        does: async () => {
          await step.does();
          await shows(step.shows);
        }
      }))
    ]
  }));
