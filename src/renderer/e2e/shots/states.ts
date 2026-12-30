// Opens what a shot shows over its page or beside it (`ShotState` in
// catalog.ts), by the controls a person would use.

import { appWindow, items, media, perf, settings } from "@/ipc";
import { heardOf } from "@/e2e/run-spaces";
import { pressNewTab, settled, tabsOf } from "@/e2e/dragging";
import { until } from "@/e2e/wait";
import { setInputValue } from "@/e2e/harness";
import { sleep } from "@/perf/frames";
import { strings } from "@/strings";
import { samePage, type ShotState } from "./catalog";
import { bringForward, playMedia, still } from "./pages";

type Shown = { space: number; front: string };

/** Loads what `state` needs, which a window behind the others can do. */
export async function prepareState(state: ShotState, { space, front }: Shown) {
  if (state.kind === "split") await split(space, front, state.beside);
  if (state.kind === "tabSwitcher") await pictureTabs(space, front);
  if (state.kind === "media") await prepareMedia(space, front, state.play, state.beside);
}

/** Opens `state` in a window in use that shows `front` in `space`. */
export async function openState(state: ShotState, { space, front }: Shown) {
  switch (state.kind) {
    case "profiles":
      (await labelled(strings.sidebar.buttons.library)).click();
      return pressDown(await withText("nav button", strings.library.profiles.name));
    case "folderSearch":
      return searchFolder(state.folder);
    case "split":
      return;
    case "newSpace":
      return newSpace(state.name, state.preset);
    case "tabSwitcher":
      return switchTabs();
    case "commandBar":
      return type(state.text);
    case "peek":
      await perf.openPeek(await bringForward(space, front), state.site.url);
      await until(
        () => document.querySelector("[data-peek]"),
        () => "The Peek Tab did not open."
      );
      return still([state.site.url]);
    case "media":
      if (state.fan !== false) await fanMedia();
      return;
    case "archiveSetting":
      return void (await settings.showWindow());
  }
}

async function searchFolder(folder: string) {
  const row = await withText("[data-item] *", folder);
  // The pointer rests on it, which is what opens the search.
  pointAt(row, 8);
  await until(
    () => document.querySelector(`input[aria-label="${strings.sidebar.folders.searchLabel({ folder })}"]`),
    () => `The search of ${folder} did not open.`
  );
}

async function split(space: number, front: string, beside: string) {
  const idOn = (url: string) => tabsOf(space).find((tab) => samePage(tab.url, url))?.id;
  const [first, second] = [idOn(front), idOn(beside)];
  if (first === undefined || second === undefined) throw new Error("A page of the split is not open.");
  await items.move([{ tab: second }], { space, to: "split", with: { tab: first }, side: "right" });
  await until(
    () => heardOf(space)?.splits.length === 1,
    () => "The tabs did not become a split."
  );
  await settled();
  await still([front, beside]);
}

async function newSpace(name: string, preset: string) {
  await appWindow.startNewSpace();
  const field = await until(
    () => document.querySelector<HTMLInputElement>(`input[aria-label="${strings.sidebar.newSpace.name}"]`),
    () => "The new space has no name field."
  );
  setInputValue(field, name);
  (await withText("form button", strings.sidebar.newSpace.theme)).click();
  // Each page of presets is drawn beside the last, so the one wanted is there already.
  const chosen = await labelled(preset);
  chosen.click();
  await until(
    () => chosen.getAttribute("aria-pressed") === "true",
    () => `${preset} was not chosen.`
  );
  if (chosen.getAttribute("aria-hidden") === "true") (await labelled(strings.pickers.theme.nextPresets)).click();
}

async function pictureTabs(space: number, front: string) {
  // Each is shown until it is still, the one in front last, so that the app
  // has a picture of it as it is.
  const others = tabsOf(space).filter((tab) => tab.role === "listed" && !samePage(tab.url, front));
  for (const { url } of others.toReversed()) {
    await bringForward(space, url);
    await still([url]);
  }
  await bringForward(space, front);
  await still([front]);
}

async function switchTabs() {
  await perf.stepTabSwitcher();
  await until(
    () => {
      const cards = [...document.querySelectorAll(".tab-switcher [role=option]")];
      return cards.length > 0 && cards.every((card) => card.querySelector("img"));
    },
    () => "The tab switcher did not show a picture of every tab.",
    10_000
  );
}

async function prepareMedia(space: number, front: string, playUrls: string[], beside?: string) {
  // Keep video tabs in the sidebar's media player instead of popping out to PiP.
  await settings.update({ autoPictureInPicture: false });
  if (beside) await split(space, front, beside);
  for (const url of playUrls) {
    await bringForward(space, url);
    await playMedia([url]);
  }
  await bringForward(space, front);
  // Wait for every background media tab to register its card in the sidebar.
  const goToPrefix = strings.media.player.goToTab({ title: "" });
  await until(
    () => {
      const box = mediaPlayer();
      if (!box) return false;
      const cards = box.querySelectorAll(`button[aria-label^="${goToPrefix}"]`);
      return cards.length >= playUrls.length;
    },
    () => `The media player did not show all ${playUrls.length} cards.`,
    10_000
  );
  // Pause each tab so the seek bar and floating notes are still for capture.
  const heard = await media.state();
  for (const entry of heard) {
    if (entry.playing) await media.control(entry.tab, "pause");
  }
  await sleep(400);
}

async function fanMedia() {
  const box = await until(mediaPlayer, () => "The media player is not shown.");
  pointAt(box, box.getBoundingClientRect().width / 2);
  await until(
    () => !box.querySelector("[inert]"),
    () => "The media player did not fan open."
  );
  // Wait for artwork images and the fan spring animation to come to rest.
  await until(
    () => [...box.querySelectorAll("img")].every((img) => img.complete && img.naturalWidth > 0),
    () => "Media card artwork did not finish loading.",
    10_000
  );
  await sleep(600);
}

async function type(text: string) {
  pressNewTab();
  const input = await until(
    () =>
      document.querySelector<HTMLInputElement>(`input[aria-label="${strings.address.omnibox.label}"]:not([readonly])`),
    () => "The Command Bar did not open."
  );
  setInputValue(input, text);
  // Its suggestions come a few at a time.
  await sleep(1500);
}

// Finding a control as a person does, by what it says.

const labelled = (label: string) =>
  until(
    () => document.querySelector<HTMLElement>(`button[aria-label="${label}"]`),
    () => `There is no ${label} button.`
  );

const withText = (selector: string, text: string) =>
  until(
    () =>
      [...document.querySelectorAll<HTMLElement>(selector)].findLast((element) => element.textContent?.includes(text)),
    () => `Nothing says ${text}.`
  );

const mediaPlayer = () => document.querySelector<HTMLElement>(`[aria-label="${strings.media.player.label}"]`);

const pointAt = (element: HTMLElement, offsetX: number) => {
  const { left, top, height } = element.getBoundingClientRect();
  const at = { bubbles: true, pointerType: "mouse", clientX: left + offsetX, clientY: top + height / 2 };
  element.dispatchEvent(new PointerEvent("pointerover", at));
  element.dispatchEvent(new PointerEvent("pointermove", at));
};

const pressDown = (element: HTMLElement) =>
  void element.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0 }));
