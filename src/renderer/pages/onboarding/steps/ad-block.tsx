// Whether Wren blocks ads and trackers, as it does unless the user says
// not. The choice goes to the app as onboarding finishes, which turns the
// ad blocker on or off in every profile there is, and keeps it as the
// setting a new profile's starts as (onboarding.rs).

import { useState } from "react";
import { Choice } from "@/pages/onboarding/choice";
import { AdsIcon, ShieldIcon } from "@/pages/onboarding/option-icons";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { strings } from "@/strings";

export function AdBlock({ choices, next, back, finishing, last }: StepProps) {
  const [on, setOn] = useState(choices.adBlock);
  return (
    <Split
      title={strings.onboarding.adBlock.title}
      body={strings.onboarding.adBlock.body}
      back={back}
      go={() => next({ adBlock: on })}
      last={last}
      finishing={finishing}
    >
      <div role="radiogroup" aria-label={strings.onboarding.adBlock.choices} className="flex flex-col gap-3">
        <Choice
          icon={<ShieldIcon />}
          title={strings.onboarding.adBlock.block}
          note={strings.onboarding.adBlock.recommended}
          body={strings.onboarding.adBlock.blockBody}
          chosen={on}
          onChoose={() => setOn(true)}
        />
        <Choice
          icon={<AdsIcon />}
          title={strings.onboarding.adBlock.show}
          body={strings.onboarding.adBlock.showBody}
          chosen={!on}
          onChoose={() => setOn(false)}
        />
      </div>
    </Split>
  );
}
