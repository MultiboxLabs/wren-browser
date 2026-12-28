// The `peeks` E2E scenario: opens peeks in front of pinned tabs, verifies
// back-tab state and keep-in-front behaviour, and checks closing, expanding to
// a listed tab, and splitting beside the back tab.

import { browser, peeks, perf, pins } from "@/ipc";
import { drop, heading, link, settled } from "@/e2e/dragging";
import { heardOf } from "@/e2e/run-spaces";
import { until } from "@/e2e/wait";
import { type E2EScenario } from "@/e2e/harness";
import { sleep } from "@/perf/frames";

type OpenedPeek = {
  pinId: number;
  backTabId: number;
  peekTabId: number;
};

/**
 * Pins `${url}/still/${index}` onto `space`, opens the pin, opens a cross-origin
 * peek to `${otherOrigin}/still/${index}` in front of it, and verifies both
 * Browser state and rendered peek DOM markers.
 */
async function openPeekFromPin(url: string, otherOrigin: string, space: number, index: number): Promise<OpenedPeek> {
  const sourceUrl = `${url}/still/${index}`;
  const targetUrl = `${otherOrigin}/still/${index}`;

  const taken = await drop(link(sourceUrl), heading);
  if (!taken) throw new Error("The space heading did not accept the dropped pin link.");

  const createdPin = await until(
    async () => {
      const kept = await pins.list(space);
      return kept.pinned.find((item) => item.kind === "tab" && item.page.url === sourceUrl) ?? null;
    },
    () => `The pinned tab for ${sourceUrl} did not appear.`
  );

  await pins.open(createdPin.id);

  const backTabId = await until(
    () => {
      const state = heardOf(space);
      if (!state) return null;
      const pinLink = state.links.find((entry) => entry.pin === createdPin.id);
      const id = pinLink?.tabs[0];
      if (id === undefined) return null;
      const tab = state.tabs.find((each) => each.id === id);
      return tab && tab.role === "pin" && tab.url === sourceUrl && !tab.loading ? id : null;
    },
    () => `Pin ${sourceUrl} did not open as a loaded pinned tab.`
  );

  await perf.openPeek(backTabId, targetUrl);

  const opened = await until(
    () => {
      const state = heardOf(space);
      if (!state) return null;
      const backTab = state.tabs.find((tab) => tab.id === backTabId);
      const peek = state.peeks.find((entry) => entry.behind === backTabId);
      if (!backTab || !peek) return null;
      const peekTab = state.tabs.find((tab) => tab.id === peek.tab);
      if (!peekTab || peekTab.role !== "peek" || peekTab.loading) return null;
      if (peekTab.url !== targetUrl || state.active !== peek.tab) return null;
      return { pinId: createdPin.id, backTabId, peekTabId: peek.tab, backUrl: backTab.url, backRole: backTab.role };
    },
    () => `No peek opened for ${targetUrl} in front of pin ${sourceUrl}.`,
    10_000
  );

  if (opened.backUrl !== sourceUrl) {
    throw new Error(`Back tab navigated to "${opened.backUrl}", expected "${sourceUrl}".`);
  }
  if (opened.backRole !== "pin") {
    throw new Error(`Back tab role is "${opened.backRole}", expected "pin".`);
  }

  // Verify the renderer draws the peek card and marks the tab behind it.
  await until(
    () =>
      document.querySelector("[data-peek]") !== null &&
      document.querySelector(`[data-behind-peek="${opened.peekTabId}"]`) !== null,
    () => "The peek card or its back-tab slot was not drawn."
  );

  return { pinId: opened.pinId, backTabId: opened.backTabId, peekTabId: opened.peekTabId };
}

export const peeksScenario: E2EScenario = ({ url, otherOrigin, primarySpace }) => {
  let closeCase: OpenedPeek | null = null;
  let expandCase: OpenedPeek | null = null;
  let splitCase: OpenedPeek | null = null;

  return [
    {
      name: "Peek from a pin and close",
      steps: [
        {
          name: "opening a peek from a pin keeps the back tab on its origin behind the peek",
          does: async () => {
            await settled();
            closeCase = await openPeekFromPin(url, otherOrigin, primarySpace, 51);
          }
        },
        {
          name: "activating the back tab keeps the peek in front",
          does: async () => {
            if (!closeCase) throw new Error("No open peek.");
            await browser.activate(closeCase.backTabId);
            await sleep(150);
            await until(
              () => heardOf(primarySpace)?.active === closeCase?.peekTabId,
              () => "The peek did not stay active over its back tab."
            );
          }
        },
        {
          name: "closing the peek returns focus to the back tab",
          does: async () => {
            if (!closeCase) throw new Error("No open peek.");
            const { backTabId, peekTabId } = closeCase;
            await peeks.close(peekTabId);
            await until(
              () => {
                const state = heardOf(primarySpace);
                if (!state) return false;
                return (
                  state.peeks.length === 0 &&
                  !state.tabs.some((tab) => tab.id === peekTabId) &&
                  state.active === backTabId
                );
              },
              () => "Closing the peek did not return focus to the back tab."
            );
          }
        }
      ]
    },
    {
      name: "Expanding a peek to a tab",
      steps: [
        {
          name: "a peek opens from a second pin",
          does: async () => {
            await settled();
            expandCase = await openPeekFromPin(url, otherOrigin, primarySpace, 52);
          }
        },
        {
          name: "expanding the peek moves it to the top of the tab list while keeping the pin open",
          does: async () => {
            if (!expandCase) throw new Error("No open peek.");
            const { pinId, backTabId, peekTabId } = expandCase;
            await peeks.expand(peekTabId);
            await until(
              () => {
                const state = heardOf(primarySpace);
                if (!state) return false;
                const listed = state.tabs.filter((tab) => tab.role === "listed");
                const back = state.tabs.find((tab) => tab.id === backTabId);
                return (
                  state.peeks.length === 0 &&
                  state.active === peekTabId &&
                  listed[0]?.id === peekTabId &&
                  back?.role === "pin" &&
                  state.links.some((entry) => entry.pin === pinId && entry.tabs.includes(backTabId))
                );
              },
              () => "Expanding the peek did not turn it into the top listed tab."
            );
          }
        }
      ]
    },
    {
      name: "Splitting a peek beside its back tab",
      steps: [
        {
          name: "a peek opens from a third pin",
          does: async () => {
            await settled();
            splitCase = await openPeekFromPin(url, otherOrigin, primarySpace, 53);
          }
        },
        {
          name: "splitting the peek unlinks the pin and creates a side-by-side split",
          does: async () => {
            if (!splitCase) throw new Error("No open peek.");
            const { pinId, backTabId, peekTabId } = splitCase;
            await peeks.split(peekTabId);
            await until(
              () => {
                const state = heardOf(primarySpace);
                if (!state) return false;
                const split = state.splits.find(
                  (entry) => entry.first === backTabId && entry.second === peekTabId && !entry.stacked
                );
                const back = state.tabs.find((tab) => tab.id === backTabId);
                const front = state.tabs.find((tab) => tab.id === peekTabId);
                return (
                  state.peeks.length === 0 &&
                  split !== undefined &&
                  back?.role === "listed" &&
                  front?.role === "listed" &&
                  state.active === peekTabId &&
                  !state.links.some((entry) => entry.pin === pinId)
                );
              },
              () => "Splitting the peek did not create a side-by-side split beside its back tab."
            );
          }
        }
      ]
    }
  ];
};
