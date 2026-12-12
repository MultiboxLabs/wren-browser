// Autofill & Passwords: Chromium's password manager and its autofill, in
// every profile.

import { Group, SwitchRow } from "@/components/settings/group";
import { strings } from "@/strings";
import type { PaneProps } from "@/pages/settings/pane";

export function AutofillPane({ settings: { values, update } }: PaneProps) {
  return (
    <Group>
      <SwitchRow
        label={strings.settings.passwordManager.name}
        description={strings.settings.passwordManager.about}
        checked={values.passwordManager}
        onChange={(passwordManager) => update({ passwordManager })}
      />
      <SwitchRow
        label={strings.settings.formAutofill.name}
        description={strings.settings.formAutofill.about}
        checked={values.autofill}
        onChange={(autofill) => update({ autofill })}
      />
    </Group>
  );
}
