// Whether Wren opens the links of other apps: mail, messages, documents.
// Going on with Yes asks the system, which asks the user to confirm in a
// dialog of its own, before the next step. Once Wren is the default
// already, or where policy keeps the user from making it so, there is nothing
// to ask. The step shows the same status as Settings.

import { Building2, CircleCheck } from "lucide-react";
import { useEffect, useState } from "react";
import { LaterIcon } from "@/components/icons/option-icons";
import { WrenTile } from "@/components/icons/tile-icon";
import { Glyph } from "@/components/ui/glyph";
import { defaultBrowser, type DefaultBrowser as State, hasApp } from "@/ipc";
import { Choice } from "@/pages/onboarding/choice";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { isMac } from "@/utils/platform";

export function DefaultBrowser({ next, back, finishing, last }: StepProps) {
  const [make, setMake] = useState(true);
  // Until the app says otherwise, one the user may make the default.
  const [state, setState] = useState<State>({ isDefault: false, canSet: true });
  const already = state.isDefault === true;
  const [asking, setAsking] = useState(false);
  useEffect(() => {
    if (!hasApp) return;
    defaultBrowser.get().then(setState, logFailure);
  }, []);
  const go = () => {
    if (asking) return;
    if (!make || already || !state.canSet || !hasApp) return next();
    setAsking(true);
    // On, whether the user kept their browser or not: they were asked.
    defaultBrowser
      .set()
      .then(setState, logFailure)
      .finally(() => {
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
          <p className="text-onboarding-body text-fg-2">
            {already ? strings.onboarding.defaultBrowser.already : strings.settings.defaultBrowser.managed}
          </p>
        </div>
      ) : (
        <div role="radiogroup" aria-label={strings.onboarding.defaultBrowser.choices} className="flex flex-col gap-3">
          <Choice
            icon={<WrenTile size={44} />}
            title={strings.onboarding.defaultBrowser.make}
            body={
              isMac() ? strings.onboarding.defaultBrowser.makeBody : strings.onboarding.defaultBrowser.makeBodyWindows
            }
            chosen={make}
            onChoose={() => setMake(true)}
          />
          <Choice
            icon={<LaterIcon />}
            title={strings.onboarding.defaultBrowser.later}
            body={strings.onboarding.defaultBrowser.laterBody}
            chosen={!make}
            onChoose={() => setMake(false)}
          />
        </div>
      )}
    </Split>
  );
}
