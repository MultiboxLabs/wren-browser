// Whether Wren blocks ads and trackers, as it does unless the user says
// not. The choice goes to the app as onboarding finishes, which turns the
// ad blocker on or off in every profile there is, and keeps it as the
// setting a new profile's starts as (onboarding.rs).

import { useState } from "react";
import { AdsIcon, ShieldIcon } from "@/components/icons/option-icons";
import { RadioGroup } from "@/components/ui/radio-group";
import { OptionCard } from "@/components/ui/option";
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
      <RadioGroup
        label={strings.onboarding.adBlock.choices}
        value={on ? "block" : "show"}
        onChange={(chosen) => setOn(chosen === "block")}
        className="flex flex-col gap-3"
      >
        <OptionCard
          icon={<ShieldIcon />}
          title={strings.onboarding.adBlock.block}
          note={strings.onboarding.adBlock.recommended}
          body={strings.onboarding.adBlock.blockBody}
          value="block"
        />
        <OptionCard
          icon={<AdsIcon />}
          title={strings.onboarding.adBlock.show}
          body={strings.onboarding.adBlock.showBody}
          value="show"
        />
      </RadioGroup>
    </Split>
  );
}
