// Onboarding's steps, and which come next for what the user has chosen.

import type { Choices, Step } from "./step";
import { AdBlock } from "./steps/ad-block";
import { Bring } from "./steps/bring";
import { Colour } from "./steps/colour";
import { DefaultBrowser } from "./steps/default-browser";
import { GetStarted } from "./steps/get-started";
import { Icon } from "./steps/icon";
import { Import } from "./steps/import";
import { Migrating } from "./steps/migrating";
import { PasswordManager } from "./steps/password-manager";

// What comes over, and its run, only from a browser.
const importing = ({ importFrom }: Choices) => !!importFrom;

// The first space's icon and colour, unless spaces came over with their own.
const making = ({ spaces }: Choices) => !spaces;

// From the colour on, drawn in the space's theme, if the user chose one.
export const STEPS: Step[] = [
  { Content: GetStarted, painted: false },
  { Content: Import, painted: false },
  { Content: Bring, painted: false, shown: importing },
  { Content: Migrating, painted: false, shown: importing },
  { Content: Icon, painted: false, shown: making },
  { Content: Colour, painted: true, shown: making },
  { Content: AdBlock, painted: making },
  { Content: PasswordManager, painted: making },
  { Content: DefaultBrowser, painted: making }
];

/** Whether `step` is drawn in the chosen theme, with what the user chose. */
export const paintedFor = (step: Step, choices: Choices) =>
  typeof step.painted === "function" ? step.painted(choices) : step.painted;

/** The steps for the user, with what they have chosen. */
export const stepsFor = (choices: Choices) => STEPS.filter(({ shown }) => shown?.(choices) ?? true);

/**
 * Where the step after `step` is among those for the user, once they have
 * `chosen`; null after the last. What a step chose decides the steps after it,
 * so it is the first after `step` in `STEPS` that is for them, whether `step`
 * itself still is or not (Skip leaves the run's behind).
 */
export function nextIndex(step: Step, chosen: Choices): number | null {
  const here = STEPS.indexOf(step);
  const after = stepsFor(chosen);
  const index = after.filter((each) => STEPS.indexOf(each) <= here).length;
  return index < after.length ? index : null;
}
