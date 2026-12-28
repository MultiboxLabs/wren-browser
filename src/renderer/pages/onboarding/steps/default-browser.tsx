// Whether Wren opens the links of other apps: mail, messages, documents.
// Going on with Yes asks the system, which asks the user to confirm in a
// dialog of its own, before the next step. Once Wren is the default
// already, or where policy keeps the user from making it so, there is nothing
// to ask. The step shows the same status as Settings.

import { Building2, CircleCheck } from "lucide-react";
import { useState } from "react";
import { LaterIcon } from "@/components/icons/option-icons";
import { WrenTile } from "@/components/icons/tile-icon";
import { Glyph } from "@/components/ui/glyph";
import { hasApp } from "@/ipc";
import { RadioGroup } from "@/components/ui/radio-group";
import { OptionCard } from "@/components/ui/option";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { useDefaultBrowser } from "@/stores/settings";
import { strings } from "@/strings";
import { isMac } from "@/utils/platform";

export function DefaultBrowser({ next, back, finishing, last }: StepProps) {
  const [make, setMake] = useState(true);
  const { state: said, set } = useDefaultBrowser();
  // Until the app says otherwise, one the user may make the default.
  const state = said ?? { isDefault: false, canSet: true };
  const already = state.isDefault === true;
  const [asking, setAsking] = useState(false);
  const go = () => {
    if (asking) return;
    if (!make || already || !state.canSet || !hasApp) return next();
    setAsking(true);
    // On, whether the user kept their browser or not: they were asked.
    void set().finally(() => {
      setAsking(false);
      next();
    });
  };
  return (
    <Split
      title={strings.onboarding.defaultBrowser.title}
      body={strings.onboarding.defaultBrowser.body}
      back={back}
      go={go}
      last={last}
      finishing={finishing || asking}
    >
      {already || !state.canSet ? (
        <div className="flex flex-col items-center gap-3 text-center">
          {already ? (
            <Glyph icon={CircleCheck} size={40} weight="light" className="glyph-2" />
          ) : (
            <Glyph icon={Building2} size={40} weight="light" className="glyph-2" />
          )}
          <p className="text-page-body text-fg-2">
            {already ? strings.onboarding.defaultBrowser.already : strings.settings.defaultBrowser.managed}
          </p>
        </div>
      ) : (
        <RadioGroup
          label={strings.onboarding.defaultBrowser.choices}
          value={make ? "now" : "later"}
          onChange={(chosen) => setMake(chosen === "now")}
          className="flex flex-col gap-3"
        >
          <OptionCard
            icon={<WrenTile size={44} />}
            title={strings.onboarding.defaultBrowser.make}
            body={
              isMac() ? strings.onboarding.defaultBrowser.makeBody : strings.onboarding.defaultBrowser.makeBodyWindows
            }
            value="now"
          />
          <OptionCard
            icon={<LaterIcon />}
            title={strings.onboarding.defaultBrowser.later}
            body={strings.onboarding.defaultBrowser.laterBody}
            value="later"
          />
        </RadioGroup>
      )}
    </Split>
  );
}
