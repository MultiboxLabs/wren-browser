// General groups the default browser, links from other apps and the quit
// warning. Updates follow in a group of their own.

import { PushButton } from "@/pages/settings/controls";
import { ChoiceRow, Group, Row, SwitchRow } from "@/pages/settings/group";
import type { PaneProps } from "@/pages/settings/pane";
import { DEFAULT_SETTINGS, useDefaultBrowser } from "@/stores/settings";
import { linksFromAppsOptions } from "@/pages/settings/options";
import { strings } from "@/strings";
import { UpdateGroup } from "./updates";

export function GeneralPane({ settings, quitWarning }: PaneProps) {
  return (
    <>
      <Group>
        <DefaultBrowserRow />
        <ChoiceRow
          label={strings.settings.openUrlsIn.name}
          description={strings.settings.openUrlsIn.about}
          options={linksFromAppsOptions}
          chosen={settings.values.linksFromApps}
          byDefault={DEFAULT_SETTINGS.linksFromApps}
          onChoose={(linksFromApps) => settings.update({ linksFromApps })}
        />
        {quitWarning.state?.supported && (
          <SwitchRow
            label={strings.menus.app.warnBeforeQuitting}
            checked={quitWarning.state.on}
            disabled={quitWarning.state.managed}
            onChange={quitWarning.set}
          />
        )}
      </Group>
      <UpdateGroup settings={settings} />
    </>
  );
}

function DefaultBrowserRow() {
  const { state, set } = useDefaultBrowser();
  const managed = state && !state.isDefault && !state.canSet;
  return (
    <Row
      label={strings.settings.defaultBrowser.name}
      description={managed ? strings.settings.defaultBrowser.managed : undefined}
      control={({ labelId }) => {
        if (managed) return null;
        return state?.isDefault ? (
          <span role="status" className="flex h-(--settings-control-height) items-center text-(--settings-label-2)">
            {strings.common.app.name}
          </span>
        ) : (
          <PushButton disabled={!state} onClick={set} aria-describedby={labelId}>
            {strings.settings.defaultBrowser.makeDefault}
          </PushButton>
        );
      }}
    />
  );
}
