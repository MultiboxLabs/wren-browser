// The run that brings the user's things over (src/main/features/import/run/), as it
// goes: each thing's progress, then what landed. Once it is done, Continue
// goes on to the rest of onboarding. If it stopped before bringing anything,
// as when the browser could not be read or a profile could not be made, the
// user may try again from the import step, or skip it and start fresh.

import { FlyingThingRows } from "@/features/migrate/things";
import { RisingGroup } from "@/pages/onboarding/rising-group";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { strings } from "@/strings";
import { Import } from "./import";

export function Migrating({ migrate, next, backTo, finishing, last }: StepProps) {
  const { phase, run, error } = migrate;
  const name = migrate.source?.name ?? strings.onboarding.import.yourBrowser;
  // The run shows once it has started; until then, and if it could not
  // start, there is none.
  const shown = phase === "flying" || phase === "landed" ? run : null;
  const stopped = !!error || !!shown?.stopped;
  const done = !stopped && !!shown?.finished;
  const failed = shown?.things.some(({ state }) => state === "failed");

  if (stopped) {
    const why = error ?? shown?.things.find(({ note }) => note)?.note;
    return (
      <Split
        title={strings.onboarding.migrating.stoppedTitle}
        body={
          why
            ? strings.onboarding.migrating.stoppedBecause({ browser: name, reason: why })
            : strings.onboarding.migrating.stopped({ browser: name })
        }
        back={() => next({ importFrom: null, spaces: false })}
        backLabel={strings.common.buttons.skip}
        go={() => backTo(Import)}
        goLabel={strings.common.buttons.tryAgain}
        last={last}
        finishing={finishing}
      >
        {shown && (
          <RisingGroup>
            <FlyingThingRows things={shown.things} />
          </RisingGroup>
        )}
      </Split>
    );
  }
  return (
    <Split
      title={
        done
          ? failed
            ? strings.onboarding.migrating.mostLanded
            : strings.onboarding.migrating.allLanded
          : strings.onboarding.migrating.flying
      }
      body={
        done
          ? strings.onboarding.migrating.landedBody({ browser: name })
          : strings.onboarding.migrating.flyingBody({ browser: name })
      }
      go={() => next()}
      canGo={done}
      last={last}
      finishing={finishing}
    >
      {shown && (
        <RisingGroup>
          <FlyingThingRows things={shown.things} />
        </RisingGroup>
      )}
    </Split>
  );
}
