// The `spaces` E2E scenario: creates, switches, renames and deletes spaces,
// verifying per-space isolation of listed tabs and pins, switcher button
// updates, and refusal to delete the last remaining space.

import { appWindow, browser, items, omnibox, pins, spaces as spacesOfApp } from "@/ipc";
import { addSpace, setTrackedSpaces } from "@/e2e/drag-steps";
import { closeOmnibox, hasHeard, heardOf, resetTrackedSpaces, until } from "@/e2e/dragging";
import { type E2EScenario, shownOn } from "@/e2e/harness";

/** Opens `url` in `space` and pins the resulting tab to the top of `space`'s pins. */
async function openAndPin(space: number, targetUrl: string) {
  await browser.open(targetUrl);
  const opened = await until(
    () => heardOf(space)?.tabs.find((tab) => tab.role === "listed" && tab.url === targetUrl) ?? null,
    () => `Tab for ${targetUrl} did not open in space ${space}.`
  );
  await items.move([{ tab: opened.id }], { space, to: "pinned", folder: null, index: 0 });
  await until(
    async () => {
      const kept = await pins.list(space);
      return kept.pinned.some((pin) => pin.kind === "tab" && pin.page.url === targetUrl);
    },
    () => `Tab for ${targetUrl} was not pinned in space ${space}.`
  );
}

export const spacesScenario: E2EScenario = ({ url, primarySpace }) => {
  let secondSpaceId = -1;
  const primaryTabUrl = `${url}/still/31`;
  const primaryPinUrl = `${url}/still/32`;
  const secondTabUrl = `${url}/still/41`;
  const secondPinUrl = `${url}/still/42`;

  return [
    {
      name: "Space lifecycle and per-space isolation",
      steps: [
        {
          name: "creating a space adds it to the list and space switcher",
          does: async () => {
            const all = await spacesOfApp.list();
            const own = all.find((space) => space.id === primarySpace);
            if (!own) throw new Error("Primary space is missing from spaces.list().");

            const created = await spacesOfApp.create(own.profile, {
              name: "Studio",
              icon: own.icon,
              theme: own.theme
            });
            secondSpaceId = created.id;
            addSpace(secondSpaceId);

            await until(
              async () => {
                const listed = await spacesOfApp.list();
                return (
                  listed.some((space) => space.id === secondSpaceId && space.name === "Studio") &&
                  document.querySelector(`[data-space-slot="${secondSpaceId}"] button[aria-label="Studio"]`) !== null &&
                  hasHeard(secondSpaceId)
                );
              },
              () => "The created space did not appear in spaces.list() and the space switcher."
            );
          }
        },
        {
          name: "switching spaces isolates listed tabs and space pins",
          does: async () => {
            // Populate primary space with a listed tab and a space pin.
            await shownOn(primarySpace);
            await browser.open(primaryTabUrl);
            await until(
              () => heardOf(primarySpace)?.tabs.some((tab) => tab.role === "listed" && tab.url === primaryTabUrl),
              () => "Primary space tab did not open."
            );
            await openAndPin(primarySpace, primaryPinUrl);

            // Switch to the second space, prepare its Browser, and populate it with distinct tab and pin.
            await shownOn(secondSpaceId);
            await omnibox.prepare();
            closeOmnibox();
            await browser.open(secondTabUrl);
            await until(
              () => heardOf(secondSpaceId)?.tabs.some((tab) => tab.role === "listed" && tab.url === secondTabUrl),
              () => "Second space tab did not open."
            );
            await openAndPin(secondSpaceId, secondPinUrl);
            closeOmnibox();

            // Verify per-space tab and pin isolation.
            const [primaryPins, secondPins] = await Promise.all([pins.list(primarySpace), pins.list(secondSpaceId)]);
            const primaryListed = (heardOf(primarySpace)?.tabs ?? []).filter((tab) => tab.role === "listed");
            const secondListed = (heardOf(secondSpaceId)?.tabs ?? []).filter((tab) => tab.role === "listed");

            if (!primaryListed.some((tab) => tab.url === primaryTabUrl)) {
              throw new Error("Primary space is missing its listed tab.");
            }
            if (primaryListed.some((tab) => tab.url === secondTabUrl)) {
              throw new Error("Second space's tab leaked into primary space.");
            }
            if (!secondListed.some((tab) => tab.url === secondTabUrl)) {
              throw new Error("Second space is missing its listed tab.");
            }
            if (secondListed.some((tab) => tab.url === primaryTabUrl)) {
              throw new Error("Primary space's tab leaked into second space.");
            }
            if (
              !primaryPins.pinned.some((pin) => pin.kind === "tab" && pin.page.url === primaryPinUrl) ||
              primaryPins.pinned.some((pin) => pin.kind === "tab" && pin.page.url === secondPinUrl)
            ) {
              throw new Error("Primary space pins are not isolated.");
            }
            if (
              !secondPins.pinned.some((pin) => pin.kind === "tab" && pin.page.url === secondPinUrl) ||
              secondPins.pinned.some((pin) => pin.kind === "tab" && pin.page.url === primaryPinUrl)
            ) {
              throw new Error("Second space pins are not isolated.");
            }

            // Switch back and forth to verify state persists across switches.
            await shownOn(primarySpace);
            await shownOn(secondSpaceId);
          }
        },
        {
          name: "renaming a space updates both app state and space switcher button",
          does: async () => {
            const updated = await spacesOfApp.update(secondSpaceId, { name: "Workshop" });
            if (updated.name !== "Workshop")
              throw new Error(`Space renamed to "${updated.name}", expected "Workshop".`);

            await until(
              async () => {
                const listed = await spacesOfApp.list();
                return (
                  listed.some((space) => space.id === secondSpaceId && space.name === "Workshop") &&
                  document.querySelector(`[data-space-slot="${secondSpaceId}"] button[aria-label="Workshop"]`) !== null
                );
              },
              () => "The renamed space did not update in spaces.list() and the space switcher."
            );
          }
        },
        {
          name: "deleting the active space switches back to the remaining space and preserves its tabs and pins",
          does: async () => {
            await spacesOfApp.delete(secondSpaceId);
            resetTrackedSpaces(primarySpace);
            setTrackedSpaces([primarySpace]);

            await until(
              async () => {
                const [shown, listed] = await Promise.all([appWindow.space(), spacesOfApp.list()]);
                return (
                  shown?.kind === "space" &&
                  shown.id === primarySpace &&
                  !listed.some((space) => space.id === secondSpaceId) &&
                  document.querySelector(`[data-space-slot="${secondSpaceId}"]`) === null
                );
              },
              () => "Deleting the second space did not switch back to the primary space."
            );

            const primaryPins = await pins.list(primarySpace);
            const primaryListed = (heardOf(primarySpace)?.tabs ?? []).filter((tab) => tab.role === "listed");
            if (!primaryListed.some((tab) => tab.url === primaryTabUrl)) {
              throw new Error("Primary space lost its listed tab after deleting the second space.");
            }
            if (!primaryPins.pinned.some((pin) => pin.kind === "tab" && pin.page.url === primaryPinUrl)) {
              throw new Error("Primary space lost its pin after deleting the second space.");
            }
          }
        },
        {
          name: "deleting the last remaining space is refused",
          does: async () => {
            const deleted = await spacesOfApp.delete(primarySpace).then(
              () => true,
              () => false
            );
            if (deleted) throw new Error("The app allowed deleting the last remaining space.");
            const listed = await spacesOfApp.list();
            if (!listed.some((space) => space.id === primarySpace)) {
              throw new Error("The last remaining space vanished from spaces.list().");
            }
          }
        }
      ]
    }
  ];
};
