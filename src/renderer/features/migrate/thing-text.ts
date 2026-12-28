// What wren://migrate and onboarding call each thing they bring over, and
// how they say how much of it there is.

import type { Thing } from "@/ipc";
import type { ThingSummary } from "@/stores/migrate";
import { strings } from "@/strings";

export const NAMES: Record<Thing, string> = {
  spaces: strings.import.things.spaces,
  bookmarks: strings.import.things.bookmarks,
  history: strings.import.things.history,
  cookies: strings.import.things.cookies,
  extensions: strings.import.things.extensions
};

export const count = (n: number) => n.toLocaleString();

/** How much of a thing there is, as its row says it before it flies. */
export function detail({ thing, count: n, pins = 0, locked }: ThingSummary) {
  switch (thing) {
    case "spaces":
      return locked
        ? strings.import.things.everySpace
        : strings.import.things.spacesAndPins({
            spaces: strings.import.things.spaceCount({ count: n }),
            pins: strings.import.things.pinCount({ count: pins })
          });
    case "history":
      return strings.import.things.past90Days;
    case "cookies":
      return strings.import.things.signedIn({ count: n });
    default:
      return count(n);
  }
}

/** How much of a thing landed, `done` of it: a space's pins are what are counted. */
export const landedText = (thing: Thing, done: number) =>
  thing === "spaces"
    ? strings.import.things.pinsLanded({ count: done })
    : strings.import.things.landed({ count: done });
