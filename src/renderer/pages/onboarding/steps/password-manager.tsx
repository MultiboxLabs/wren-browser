// Whether the user keeps their passwords in Wren's password manager, on
// unless they say not, or in another of their own. The choice goes to the
// app as onboarding finishes, which keeps it as the Password Manager setting
// and turns it on or off in every profile (onboarding.rs).

import { useState } from "react";
import { KeyIcon, NoKeyIcon } from "@/components/icons/option-icons";
import { RadioGroup } from "@/components/ui/radio-group";
import { OptionCard } from "@/components/ui/option";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { strings } from "@/strings";

export function PasswordManager({ choices, next, back, finishing, last }: StepProps) {
  const [on, setOn] = useState(choices.passwordManager);
  return (
    <Split
      title={strings.onboarding.passwordManager.title}
      body={strings.onboarding.passwordManager.body}
      back={back}
      go={() => next({ passwordManager: on })}
      last={last}
      finishing={finishing}
    >
      <RadioGroup
        label={strings.onboarding.passwordManager.choices}
        value={on ? "wren" : "another"}
        onChange={(chosen) => setOn(chosen === "wren")}
        className="flex flex-col gap-3"
      >
        <OptionCard
          icon={<KeyIcon />}
          title={strings.onboarding.passwordManager.save}
          body={strings.onboarding.passwordManager.saveBody}
          value="wren"
        />
        <OptionCard
          icon={<NoKeyIcon />}
          title={strings.onboarding.passwordManager.another}
          body={strings.onboarding.passwordManager.anotherBody}
          value="another"
        />
      </RadioGroup>
    </Split>
  );
}
