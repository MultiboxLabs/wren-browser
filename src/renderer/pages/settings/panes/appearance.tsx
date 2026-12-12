// Appearance shows both positions of the address bar. Each preview
// (window-preview.tsx) also shows what Window Margins does.

import { PreviewChoices } from "@/components/settings/controls";
import { Group, SwitchRow } from "@/components/settings/group";
import type { PaneProps } from "@/pages/settings/pane";
import { addressBarOptions } from "@/state/settings";
import { strings } from "@/strings";
import { WindowPreview } from "./window-preview";

export function AppearancePane({ settings: { values, update } }: PaneProps) {
  return (
    <Group>
      <PreviewChoices
        label={strings.settings.addressBar.name}
        options={addressBarOptions}
        chosen={values.addressBar}
        onChoose={(addressBar) => update({ addressBar })}
        preview={(address) => <WindowPreview address={address} margins={values.windowMargins} />}
      />
      <SwitchRow
        label={strings.settings.windowMargins.name}
        description={strings.settings.windowMargins.about}
        checked={values.windowMargins}
        onChange={(windowMargins) => update({ windowMargins })}
      />
    </Group>
  );
}
