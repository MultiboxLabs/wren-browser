// The `omnibox-find` E2E scenario: opens the omnibox, queries open tabs and
// bangs, goes through a list of more tabs than it draws, checks closing on a
// New Tab page without reopening (`give_back_keyboard`), and verifies
// find-in-page match counting, stepping and closing on a real local server
// page.

import { browser, find, omnibox, perf } from "@/ipc";
import { strings } from "@/strings";
import { heardOf } from "@/e2e/run-spaces";
import { pressNewTab } from "@/e2e/dragging";
import { until } from "@/e2e/wait";
import { dispatchKey, type E2EScenario, omniboxRows, openOmnibox, setInputValue } from "@/e2e/harness";
import { sleep } from "@/perf/frames";

const omniboxDialog = () =>
  document.querySelector<HTMLElement>(
    `[role="dialog"][aria-label="${strings.address.omnibox.newTab}"], [role="dialog"][aria-label="${strings.address.omnibox.commandBar}"]`
  );

// Far more tabs than the omnibox shows at once.
const MANY = 30;

const findInput = () => document.querySelector<HTMLInputElement>(`input[aria-label="${strings.address.find.label}"]`);

export const omniboxFindScenario: E2EScenario = ({ url, primarySpace }) => {
  const firstUrl = `${url}/still/10`;
  const secondUrl = `${url}/still/11`;
  const findUrl = `${url}/find`;

  return [
    {
      name: "Omnibox open tabs, bangs and New Tab close",
      steps: [
        {
          name: "opening the omnibox lists open tabs and switching to one activates it",
          does: async () => {
            await browser.open(firstUrl);
            await browser.open(secondUrl);
            await until(
              () => {
                const state = heardOf(primarySpace);
                if (!state) return false;
                const first = state.tabs.find(
                  (tab) => tab.url === firstUrl && !tab.loading && tab.title === "Still 10"
                );
                const second = state.tabs.find(
                  (tab) => tab.url === secondUrl && !tab.loading && tab.title === "Still 11"
                );
                return first !== undefined && second !== undefined && state.active === second.id;
              },
              () => "The two test tabs did not finish loading."
            );

            pressNewTab();
            const listbox = await until(
              () => document.querySelector<HTMLElement>("#omnibox-list"),
              () => "The omnibox listbox did not appear."
            );
            await until(
              () => {
                const text = listbox.textContent ?? "";
                return text.includes("Still 10") && text.includes("Still 11");
              },
              () => `The omnibox list did not show both open tabs: "${listbox.textContent}".`
            );

            // Click the "Still 10" row to switch to that open tab and close the omnibox.
            const targetRow = [...listbox.querySelectorAll<HTMLElement>('[role="option"]')].find((row) =>
              row.textContent?.includes("Still 10")
            );
            if (!targetRow) throw new Error('Could not find the "Still 10" row in the omnibox list.');
            targetRow.click();

            await until(
              () => {
                const state = heardOf(primarySpace);
                const first = state?.tabs.find((tab) => tab.url === firstUrl);
                return omniboxDialog() === null && first !== undefined && state?.active === first.id;
              },
              () => "Choosing an open tab in the omnibox did not activate it and close the dialog."
            );
          }
        },
        {
          name: "a long list draws only the rows in sight, and the keys reach both its ends",
          does: async () => {
            const urls = Array.from({ length: MANY }, (_, index) => `${url}/still/${100 + index}`);
            for (const each of urls) await browser.open(each);
            const opened = () => heardOf(primarySpace)?.tabs.filter((tab) => urls.includes(tab.url)) ?? [];
            await until(
              () => opened().length === MANY,
              () => `Only ${opened().length} of ${MANY} tabs opened.`
            );
            const input = await openOmnibox();
            await until(
              () => Number(omniboxRows()[0]?.ariaSetSize) >= MANY,
              () => `The list has ${omniboxRows()[0]?.ariaSetSize ?? "no"} rows, fewer than the tabs.`
            );
            // The selected row's place in the list, once it is whole in sight.
            const selected = () => {
              const list = document.querySelector("#omnibox-list")?.getBoundingClientRect();
              const row = omniboxRows().find((row) => row.ariaSelected === "true");
              const box = row?.getBoundingClientRect();
              return list && box && box.top >= list.top && box.bottom <= list.bottom ? Number(row?.ariaPosInSet) : null;
            };
            if (omniboxRows().length >= MANY) throw new Error(`The list drew all ${omniboxRows().length} of its rows.`);
            dispatchKey(input, "ArrowUp");
            await until(
              () => selected() !== null && selected() === Number(omniboxRows()[0]?.ariaSetSize),
              () => `Up from the first row did not show the last one selected, but ${selected()}.`
            );
            if (omniboxRows().length >= MANY)
              throw new Error(`At its end, the list drew all ${omniboxRows().length} of its rows.`);
            dispatchKey(input, "ArrowDown");
            await until(
              () => selected() === 1,
              () => `Down from the last row did not show the first one selected, but ${selected()}.`
            );
            dispatchKey(input, "Escape");
            await until(
              () => omniboxDialog() === null,
              () => "Escape did not close the omnibox."
            );
            for (const { id } of opened()) await browser.close(id);
            await until(
              () => opened().length === 0,
              () => "The tabs of the long list did not close."
            );
          }
        },
        {
          name: "typing a query returns Chromium suggestions and typing a bang shows the bang row",
          does: async () => {
            const input = await openOmnibox();

            // Query Chromium directly for an open-tab URL fragment.
            const initial = await omnibox.query({
              text: "Still 11",
              cursor: 8,
              keyword: null,
              noInline: true,
              onFocus: false
            });
            if (initial === null) throw new Error("omnibox.query returned null with an active Browser.");

            // Type a Kagi bang into the live input and wait for `bangs.json` to load and render the bang row.
            setInputValue(input, "!gh wren");
            await until(
              () => {
                const firstText = omniboxRows()[0]?.textContent ?? "";
                return firstText.includes("GitHub") && firstText.includes("wren");
              },
              () =>
                `Typing "!gh wren" did not render a GitHub bang row (saw: "${
                  omniboxRows()[0]?.textContent ?? "none"
                }").`
            );

            dispatchKey(input, "Escape");
            await until(
              () => omniboxDialog() === null,
              () => "Escape did not close the omnibox."
            );
          }
        },
        {
          name: "closing the omnibox on a New Tab page does not reopen it",
          does: async () => {
            await browser.open("chrome://newtab/");
            await until(
              () => {
                const state = heardOf(primarySpace);
                const active = state?.tabs.find((tab) => tab.id === state.active);
                return active?.url.startsWith("chrome://newtab") && !active.loading;
              },
              () => "The New Tab page did not open."
            );

            const input = await openOmnibox();

            let reopened = 0;
            const stop = omnibox.onShow(() => reopened++);
            try {
              dispatchKey(input, "Escape");
              await until(
                () => omniboxDialog() === null,
                () => "The omnibox did not close on the New Tab page."
              );
              // Give Chromium time to fire focus_location_bar if give_back_keyboard regressed.
              await sleep(500);
              if (reopened > 0 || omniboxDialog() !== null) {
                throw new Error("Closing the omnibox on a New Tab page immediately reopened it.");
              }
            } finally {
              stop();
            }
          }
        }
      ]
    },
    {
      name: "Find in page",
      steps: [
        {
          name: "opening find on a local page counts matches accurately and steps between them",
          does: async () => {
            await browser.open(findUrl);
            await until(
              () => {
                const state = heardOf(primarySpace);
                const active = state?.tabs.find((tab) => tab.id === state.active);
                return active?.url === findUrl && !active.loading && active.title === "Find Target";
              },
              () => "The find target page did not finish loading."
            );

            await perf.openFind();
            const input = await until(
              () => findInput(),
              () => "The find bar input did not appear."
            );

            setInputValue(input, "kestrel");
            await until(
              async () => {
                const state = await find.state();
                const tally = document.querySelector('[role="search"] [aria-live="polite"]')?.textContent?.trim();
                return state !== null && !state.counting && state.count === 3 && state.active === 1 && tally === "1/3";
              },
              () => 'Find did not settle at "1/3" for "kestrel".'
            );

            await find.step(false);
            await until(
              async () => {
                const state = await find.state();
                const tally = document.querySelector('[role="search"] [aria-live="polite"]')?.textContent?.trim();
                return state !== null && !state.counting && state.count === 3 && state.active === 2 && tally === "2/3";
              },
              () => 'Stepping forward did not reach "2/3".'
            );

            await find.step(true);
            await until(
              async () => {
                const state = await find.state();
                const tally = document.querySelector('[role="search"] [aria-live="polite"]')?.textContent?.trim();
                return state !== null && !state.counting && state.count === 3 && state.active === 1 && tally === "1/3";
              },
              () => 'Stepping backward did not return to "1/3".'
            );
          }
        },
        {
          name: "zero-match queries report 0/0 and ending find closes the bar",
          does: async () => {
            const input = findInput();
            if (!input) throw new Error("The find bar is not open.");

            setInputValue(input, "albatross");
            await until(
              async () => {
                const state = await find.state();
                const tally = document.querySelector('[role="search"] [aria-live="polite"]')?.textContent?.trim();
                return state !== null && !state.counting && state.count === 0 && state.active === 0 && tally === "0/0";
              },
              () => 'Zero-match query did not report "0/0".'
            );

            await find.end(false);
            await until(
              async () => (await find.state()) === null && findInput() === null,
              () => "Ending find did not close the find bar."
            );
          }
        }
      ]
    }
  ];
};
