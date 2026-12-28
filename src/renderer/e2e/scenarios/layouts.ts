// The `layouts` E2E scenario: changes Layout Mode with tabs open, and checks
// that no page is taken out or loads again as it does, and that a stack lays its
// pages out in rows, moves them among those, resizes them, closes them and keeps
// its margins.

import { browser, canvas, type LayoutMode, omnibox, settings } from "@/ipc";
import { tabsOf } from "@/e2e/dragging";
import { until } from "@/e2e/wait";
import { type E2EScenario } from "@/e2e/harness";
import { rowsOf } from "@/stores/rows";

const viewOf = (tab: number) => document.querySelector<HTMLElement>(`wren-view[data-id="tab-${tab}"]`);
const slotOf = (tab: number) => viewOf(tab)?.closest<HTMLElement>(".tab-slot") ?? null;
const has = (zone: string) => document.getElementById(zone) !== null;
const drawn = (tab: number) => viewOf(tab)?.hidden === false;

export const layoutsScenario: E2EScenario = ({ url, primarySpace }) => {
  const tabs = () => tabsOf(primarySpace);

  // `beside` the active tab, as the omnibox opens one; otherwise at the top, in a
  // row of its own.
  const open = async (path: number, beside = false) => {
    const page = `${url}/still/${path}`;
    await (beside ? omnibox.navigate(page, "new-tab") : browser.open(page));
    return until(
      () => tabs().find((tab) => tab.url === page && !tab.loading),
      () => `Tab ${path} did not open and load.`
    );
  };

  // Lays the window out as `layout`, and fails if a page's element goes, or
  // moves in the document, or its tab loads, on the way.
  const laidOut = async (layout: LayoutMode) => {
    const views = new Map(tabs().map(({ id }) => [id, viewOf(id)]));
    if ([...views.values()].includes(null)) throw new Error("A tab has no <wren-view> before the change.");
    let removed = 0;
    const watching = new MutationObserver((changes) => {
      const gone = changes.flatMap((change) => [...change.removedNodes]);
      removed += gone.filter(
        (node) => node instanceof Element && (node.matches("wren-view") || node.querySelector("wren-view"))
      ).length;
    });
    watching.observe(document.body, { childList: true, subtree: true });
    try {
      await settings.update({ layoutMode: layout });
      const stack = layout === "stack";
      await until(
        () => {
          const loading = tabs().find((tab) => tab.loading);
          if (loading) throw new Error(`${loading.url} loaded again.`);
          return has("strip") === stack && has("sidebar") !== stack;
        },
        () => `The window was not laid out as ${layout}: strip ${has("strip")}, sidebar ${has("sidebar")}.`
      );
    } finally {
      watching.disconnect();
    }
    if (removed > 0) throw new Error(`${removed} pages were taken out of the document.`);
    for (const [id, view] of views) if (viewOf(id) !== view) throw new Error(`Tab ${id} has another <wren-view>.`);
  };

  // The share of the pages' room a tab's card takes, gap and all.
  const share = (tab: number) => {
    const slot = slotOf(tab);
    const room = slot?.parentElement;
    return slot && room ? (slot.offsetWidth + 10) / (room.offsetWidth + 10) : 0;
  };
  const takes = (tab: number, width: number) =>
    until(
      () => Math.abs(share(tab) - width) < 0.01,
      () => `Tab ${tab} should take ${width} of the room, and takes ${share(tab)}.`
    );

  // The rows as the page draws them, the first two tabs' alone.
  const rowsAre = (expected: number[][]) => {
    const rows = () =>
      rowsOf(tabs())
        .map((row) => row.tabs.filter((tab) => tab === first || tab === second))
        .filter((row) => row.length > 0);
    return until(
      () => JSON.stringify(rows()) === JSON.stringify(expected),
      () => `The rows should be ${JSON.stringify(expected)}, and are ${JSON.stringify(rows())}.`
    );
  };

  let first = 0;
  let second = 0;

  return [
    {
      name: "Changing Layout Mode",
      steps: [
        {
          name: "a stack takes the sidebar's place, and no page is made again",
          does: async () => {
            await open(1);
            first = (await open(2)).id;
            await laidOut("stack");
            await until(
              () => drawn(first),
              () => "The active tab's page is not drawn."
            );
          }
        },
        {
          name: "a tab opened in it goes beside the active one, in its row",
          does: async () => {
            second = (await open(3, true)).id;
            const [one, two] = [first, second].map((id) => tabs().find((tab) => tab.id === id));
            if (one?.row !== two?.row) throw new Error(`Their rows are ${one?.row} and ${two?.row}.`);
            await until(
              () => drawn(first) && drawn(second),
              () => "The row's two pages are not both drawn."
            );
            await takes(first, 0.5);
            await takes(second, 0.5);
          }
        },
        {
          name: "a tab moves along its row, to one of its own, and back",
          does: async () => {
            await rowsAre([[first, second]]);
            await canvas.move(second, { beside: first, after: false, alone: false });
            await rowsAre([[second, first]]);
            // The one that started the row leaves it, and the other stays.
            await canvas.move(first, { beside: second, after: false, alone: true });
            await rowsAre([[first], [second]]);
            await canvas.move(first, { beside: second, after: true, alone: true });
            await rowsAre([[second], [first]]);
            await canvas.move(second, { beside: first, after: true, alone: false });
            await rowsAre([[first, second]]);
          }
        },
        {
          name: "a page takes the width it is given",
          does: async () => {
            await canvas.setWidth(second, 0.75);
            await takes(second, 0.75);
            await takes(first, 0.5);
          }
        },
        {
          name: "a closed page leaves, and the one beside it takes the row",
          does: async () => {
            await browser.close(second);
            await until(
              () => viewOf(second) === null,
              () => "The closed tab's slot is still there."
            );
            await takes(first, 1);
          }
        },
        {
          name: "it has its margins with Window Margins off",
          does: async () => {
            await settings.update({ windowMargins: false });
            // Heard by this window too, before the app answers the next call.
            await settings.get();
            const area = document.getElementById("view-area");
            if (!area?.hasAttribute("data-cards-apart")) throw new Error("The pages have no gap round them.");
          }
        }
      ]
    },
    {
      // A scene of its own, so it is put back whatever failed above.
      name: "Back to the sidebar",
      steps: [
        {
          name: "the sidebar comes back, and no page is made again",
          does: async () => {
            await settings.update({ windowMargins: true });
            await laidOut("vertical");
          }
        }
      ]
    }
  ];
};
