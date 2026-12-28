// What comes over from the browser the import step chose, as wren://migrate
// asks: its profiles, if it has more than one, and each thing they have,
// each with a switch, and which extensions. Import starts the run at once,
// and the next step shows it (migrating.tsx). Each profile comes into a new
// one of its name, and the empty profile Wren started on goes
// (src/main/onboarding.rs).

import { useState } from "react";
import { ExtensionsDialog } from "@/features/migrate/extensions-dialog";
import { ProfileAvatar } from "@/features/migrate/profile-avatar";
import { ThingIcon } from "@/features/migrate/thing-icons";
import { detail, NAMES } from "@/features/migrate/thing-text";
import { Loading } from "@/components/ui/loading";
import { Button } from "@/components/ui/button/button";
import { Switch } from "@/components/ui/switch/switch";
import { migrate as migrateIpc } from "@/ipc";
import { Group, GroupRow } from "@/pages/onboarding/group";
import { Split } from "@/pages/onboarding/split";
import type { StepProps } from "@/pages/onboarding/step";
import { strings } from "@/strings";

export function Bring({ migrate, next, back, finishing, last }: StepProps) {
  const [choosing, setChoosing] = useState(false);
  const { source } = migrate;
  const name = source?.name ?? strings.onboarding.import.yourBrowser;
  const go = () => {
    void migrate.start();
    next({ spaces: migrate.things.includes("spaces") });
  };
  return (
    <Split
      title={strings.onboarding.bring.title}
      body={strings.onboarding.bring.body({ browser: name })}
      back={back}
      go={go}
      goLabel={strings.onboarding.bring.go}
      canGo={migrate.canStart}
      last={last}
      finishing={finishing}
    >
      <div className="-mx-2 flex max-h-full flex-col gap-4 overflow-y-auto px-2 py-6 scrollbar-none">
        {migrate.access && (
          <Group>
            <div className="flex items-center gap-3 px-3.5 py-2.5 text-onboarding-option-body">
              <span className="flex-1 text-fg-2">
                {migrate.access === "browserOpen"
                  ? strings.onboarding.bring.browserOpen({ browser: name })
                  : strings.onboarding.bring.needsAccess({ browser: name })}
              </span>
              {migrate.access === "browserOpen" ? (
                <Button variant="raised" onClick={migrate.retry}>
                  {strings.import.things.tryAgain}
                </Button>
              ) : (
                <Button variant="raised" onClick={() => void migrateIpc.openAccessSettings()}>
                  {strings.import.things.openSettings}
                </Button>
              )}
            </div>
          </Group>
        )}
        {source && source.profiles.length > 1 && (
          <Group title={strings.onboarding.bring.profiles}>
            {source.profiles.map((profile) => {
              const choice = migrate.profiles[profile.id];
              if (!choice) return null;
              return (
                <GroupRow
                  key={profile.id}
                  icon={
                    <ProfileAvatar
                      name={profile.name}
                      picture={profile.picture}
                      className="bg-inverse text-on-inverse"
                    />
                  }
                  name={profile.name}
                >
                  <Switch
                    label={profile.name}
                    checked={choice.on}
                    onCheckedChange={(on) => migrate.setProfile(profile.id, { on })}
                  />
                </GroupRow>
              );
            })}
          </Group>
        )}
        {migrate.summaries.length > 0 && (
          <Group title={strings.onboarding.bring.things}>
            {migrate.summaries.map((summary) => (
              <GroupRow
                key={summary.thing}
                icon={<ThingIcon thing={summary.thing} size={26} />}
                name={NAMES[summary.thing]}
              >
                {summary.thing === "extensions" ? (
                  <button
                    className="text-subtitle text-fg-3 tabular-nums hover:underline"
                    onClick={() => setChoosing(true)}
                  >
                    {strings.import.things.chooseExtensions({
                      chosen: migrate.chosenExtensions.size,
                      total: migrate.storeExtensions.length
                    })}
                  </button>
                ) : (
                  <span className="text-subtitle text-fg-3 tabular-nums">{detail(summary)}</span>
                )}
                <Switch
                  label={NAMES[summary.thing]}
                  checked={migrate.isOn(summary.thing)}
                  onCheckedChange={(on) => migrate.setOn(summary.thing, on)}
                />
              </GroupRow>
            ))}
          </Group>
        )}
        {!migrate.surveyed && !migrate.access && <Loading />}
        {migrate.surveyed && !migrate.access && migrate.summaries.length === 0 && (
          <p className="py-3 text-center text-subtitle text-fg-3">
            {strings.onboarding.bring.nothing({ browser: name })}
          </p>
        )}
      </div>
      <ExtensionsDialog
        open={choosing}
        onOpenChange={setChoosing}
        extensions={migrate.storeExtensions}
        chosen={migrate.chosenExtensions}
        onChoose={migrate.setExtensions}
      />
    </Split>
  );
}
