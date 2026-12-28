// General shows what the updater is doing, including checks and downloads
// that don't show in the browser window. The channel choice determines
// which versions Wren accepts. About shows the build already installed.

import { useEffect, useState } from "react";
import { PushButton } from "@/pages/settings/controls";
import { ChoiceRow, Group, Row, SwitchRow } from "@/pages/settings/group";
import { type Channel, follow, hasApp, type UpdateInfo, updates } from "@/ipc";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";
import { updateChannels } from "@/pages/settings/options";
import { strings } from "@/strings";
import { logFailureThen } from "@/utils/log";

/** Its rows, for General's search. */
export const updateSettings: PaneSetting[] = [
  { name: strings.settings.updates.title },
  { name: strings.menus.app.checkForUpdates },
  { name: strings.settings.updateChannel.name, options: updateChannels },
  strings.settings.automaticUpdates
];

export function UpdateGroup({ settings: { values, ready, update } }: Pick<PaneProps, "settings">) {
  const [info, setInfo] = useState<UpdateInfo | null>();
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (!hasApp) return;
    return follow(
      () => updates.info().catch(logFailureThen(() => null)),
      updates.onInfoChanged,
      (next) => {
        setFailed(false);
        setInfo(next);
      }
    );
  }, []);
  const unavailable = info !== undefined && !info?.status;
  const leavingBeta = values.channel === "beta" && !values.betaUpdates;
  return (
    <Group title={strings.settings.updates.title}>
      <UpdateRow info={info} failed={failed} setFailed={setFailed} channel={values.channel} />
      <ChoiceRow
        label={strings.settings.updateChannel.name}
        description={leavingBeta ? strings.settings.updateChannel.leavingBeta : undefined}
        options={updateChannels}
        chosen={values.betaUpdates ? "beta" : "stable"}
        disabled={unavailable}
        onChoose={(channel) => update({ betaUpdates: channel === "beta" })}
      />
      <SwitchRow
        label={strings.settings.automaticUpdates.name}
        checked={ready ? values.automaticUpdates : undefined}
        disabled={unavailable}
        onChange={(automaticUpdates) => update({ automaticUpdates })}
      />
    </Group>
  );
}

function UpdateRow({
  info,
  failed,
  setFailed,
  channel
}: {
  info: UpdateInfo | null | undefined;
  failed: boolean;
  setFailed: (failed: boolean) => void;
  channel: Channel;
}) {
  const { label, button, action } = updateControl(info, channel);
  const run = () => {
    if (!action) return;
    setFailed(false);
    action().catch(logFailureThen(() => setFailed(true)));
  };
  return (
    <Row
      label={failed ? strings.settings.updates.failed : label}
      control={({ labelId }) => (
        <PushButton disabled={!action} aria-describedby={labelId} onClick={run}>
          {button}
        </PushButton>
      )}
    />
  );
}

type UpdateControl = { label: string; button: string; action?: () => Promise<null> };

// Keep the status, button and action together as the update progresses.
function updateControl(info: UpdateInfo | null | undefined, channel: Channel): UpdateControl {
  const check = strings.menus.app.checkForUpdates;
  if (info === undefined) return { label: strings.common.app.name, button: check };
  if (!info?.status) {
    const label = channel === "dev" ? strings.settings.updates.development : strings.settings.updates.unavailable;
    return { label, button: check };
  }
  const { status } = info;
  switch (status.phase) {
    case "idle":
      return {
        label: strings.settings.updates.version({ version: info.current }),
        button: check,
        action: updates.check
      };
    case "checking":
      return { button: check, label: strings.settings.updates.checking };
    case "upToDate":
      return { button: check, action: updates.check, label: strings.toasts.own.upToDate };
    case "failed":
      return { button: check, action: updates.check, label: strings.settings.updates.failed };
    case "available":
      return {
        button: strings.updates.card.downloadUpdate,
        action: updates.download,
        label: strings.settings.updates.available({ version: status.version })
      };
    case "ready":
      return {
        button: strings.updates.card.restartAndUpdate,
        action: updates.restart,
        label: strings.settings.updates.ready({ version: status.version })
      };
    case "downloading":
      return {
        button: strings.updates.card.downloading,
        label:
          status.progress === null
            ? strings.settings.updates.version({ version: status.version })
            : strings.settings.updates.progress({ version: status.version, percent: Math.round(status.progress * 100) })
      };
  }
}
