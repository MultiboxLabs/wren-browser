// Autofill & Passwords: Chromium's password manager and its autofill, in
// every profile.

import { Group, SwitchRow } from "@/pages/settings/group";
import { strings } from "@/strings";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";

/** Its rows, for the search. */
export const autofillSettings: PaneSetting[] = [strings.settings.passwordManager, strings.settings.formAutofill];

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
