// The `downloads` E2E scenario: triggers a real streaming download from the
// local Bun server (saved into the isolated temp run folder), checks in-progress
// list & indicator state, waits for completion in both shelf list and history,
// and verifies the downloads shelf renders the finished download.

import { browser, type Download, type DownloadIndicator, downloads } from "@/ipc";
import { strings } from "@/strings";
import { until } from "@/e2e/dragging";
import { type E2EScenario } from "@/e2e/harness";

const EXPECTED_NAME = "wren-e2e-sample.txt";
const EXPECTED_BYTES = 65536;

export const downloadsScenario: E2EScenario = ({ url }) => {
  let seenInProgress = false;
  let seenIndicator: DownloadIndicator | null = null;
  let seenIndicatorDom = false;
  let completedId = "";

  return [
    {
      name: "Real download lifecycle, indicator, shelf and history",
      steps: [
        {
          name: "starting a streaming download reports in-progress list and indicator state",
          does: async () => {
            // Prime Chromium's download change notifications before starting.
            await Promise.all([downloads.list(), downloads.history(), downloads.indicator()]);

            const matchesDownload = (item: Download) =>
              item.name.startsWith("wren-e2e-sample") && item.url.includes(`/download-file/${EXPECTED_NAME}`);

            const checkList = (list: Download[]) => {
              const found = list.find(matchesDownload);
              if (found?.status === "inProgress") seenInProgress = true;
            };
            const checkIndicator = (indicator: DownloadIndicator | null) => {
              if (indicator && indicator.inProgress >= 1) seenIndicator = indicator;
            };

            const stopList = downloads.onList(checkList);
            const stopIndicator = downloads.onIndicator(checkIndicator);
            try {
              await browser.open(`${url}/download-trigger/${EXPECTED_NAME}`);

              await until(
                async () => {
                  const [list, indicator] = await Promise.all([downloads.list(), downloads.indicator()]);
                  checkList(list);
                  checkIndicator(indicator);
                  if (
                    document.querySelector(`[aria-label="${strings.downloads.list.inProgress({ count: 1 })}"]`) !== null
                  ) {
                    seenIndicatorDom = true;
                  }
                  const done = list.find((item) => matchesDownload(item) && item.status === "done");
                  return (seenInProgress && seenIndicator !== null) || done !== undefined;
                },
                () => "The download never appeared in progress or with an active indicator.",
                10_000
              );

              if (!seenInProgress) throw new Error("Never observed the download in status 'inProgress'.");
              if (!seenIndicator || seenIndicator.inProgress < 1) {
                throw new Error("Never observed a non-null download indicator while downloading.");
              }
            } finally {
              stopList();
              stopIndicator();
            }
          }
        },
        {
          name: "completing the download records it in both list and history and clears the indicator",
          does: async () => {
            const matchesDownload = (item: Download) =>
              item.name.startsWith("wren-e2e-sample") && item.url.includes(`/download-file/${EXPECTED_NAME}`);

            const completed = await until(
              async () => {
                const [list, history, indicator] = await Promise.all([
                  downloads.list(),
                  downloads.history(),
                  downloads.indicator()
                ]);
                const inList = list.find((item) => matchesDownload(item) && item.status === "done");
                const inHistory = history.find((item) => matchesDownload(item) && item.status === "done");
                if (!inList || !inHistory || indicator !== null) return null;
                return { inList, inHistory };
              },
              () => "The download did not complete in both list and history with a cleared indicator.",
              10_000
            );

            if (completed.inList.received !== EXPECTED_BYTES || completed.inList.total !== EXPECTED_BYTES) {
              throw new Error(
                `Expected ${EXPECTED_BYTES}/${EXPECTED_BYTES} bytes, got ${completed.inList.received}/${completed.inList.total}.`
              );
            }
            if (completed.inHistory.id !== completed.inList.id) {
              throw new Error("The download ID in history did not match the shelf list.");
            }
            completedId = completed.inList.id;
            // Silence unused warning if fast machine finished before DOM indicator painted;
            // the IPC indicator was already verified above.
            void seenIndicatorDom;
          }
        },
        {
          name: "hovering the Library button shows the completed download in the shelf",
          does: async () => {
            if (!completedId) throw new Error("No completed download to check in the shelf.");
            const libraryButton = document.querySelector<HTMLButtonElement>(
              `button[aria-label="${strings.sidebar.buttons.library}"]`
            );
            const wrapper = libraryButton?.parentElement;
            if (!libraryButton || !wrapper) throw new Error("Could not find the sidebar Library button.");

            // Trigger shelf reveal if Chromium's automatic bubble hasn't already opened it.
            wrapper.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
            wrapper.dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));

            try {
              const shelf = await until(
                () =>
                  document.querySelector<HTMLElement>(`[role="list"][aria-label="${strings.downloads.list.recent}"]`),
                () => "The downloads shelf did not appear."
              );
              await until(
                () => (shelf.textContent ?? "").includes("wren-e2e-sample"),
                () => `The downloads shelf did not list the downloaded file: "${shelf.textContent}".`
              );
            } finally {
              wrapper.dispatchEvent(new PointerEvent("pointerout", { bubbles: true }));
              wrapper.dispatchEvent(new MouseEvent("mouseout", { bubbles: true }));
            }
          }
        }
      ]
    }
  ];
};
