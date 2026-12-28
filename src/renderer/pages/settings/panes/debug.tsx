// A long form for trying the Settings window in Dev. Each sample keeps
// its own values so a press here never changes a browser setting.

import { type Ref, useRef, useState } from "react";
import { KeyIcon, LaterIcon, ShieldIcon } from "@/components/icons/option-icons";
import { PreviewChoices, PushButton } from "@/pages/settings/controls";
import { ChoiceRow, Group, Row, SwitchRow } from "@/pages/settings/group";
import type { PaneSetting } from "@/pages/settings/pane";
import { TextField } from "@/components/ui/text-field";
import type { AddressBar, ArchiveAfter, LinksFromApps } from "@/ipc";
import { DebugIcon, TabsIcon } from "@/pages/settings/pane-icons";
import { addressBarOptions, archiveAfterOptions, linksFromAppsOptions } from "@/pages/settings/options";
import { strings } from "@/strings";
import { WindowPreview } from "./window-preview";

const lengths = [4, 12, 32].map((count) => ({
  id: String(count),
  label: strings.settings.debug.profiles({ count })
}));

function jump(target: HTMLElement | null) {
  target?.focus({ preventScroll: true });
  target?.scrollIntoView({ block: "center" });
}

/** Its rows, for the search. */
export const debugSettings: PaneSetting[] = [
  { name: strings.settings.debug.title },
  { name: strings.settings.debug.length },
  { name: strings.settings.debug.descriptions },
  { name: strings.settings.debug.icons },
  { name: strings.settings.debug.preview },
  { name: strings.settings.debug.name }
];

export function DebugPane() {
  const [length, setLength] = useState("12");
  const [descriptions, setDescriptions] = useState(true);
  const [icons, setIcons] = useState(true);
  const [revision, setRevision] = useState(0);
  const top = useRef<HTMLButtonElement>(null);
  const middle = useRef<HTMLInputElement>(null);
  const bottom = useRef<HTMLButtonElement>(null);
  const count = Number(length);

  const reset = () => {
    setLength("12");
    setDescriptions(true);
    setIcons(true);
    setRevision((value) => value + 1);
    jump(top.current);
  };

  return (
    <>
      <Group>
        <Row
          icon={<DebugIcon size={36} />}
          label={strings.settings.debug.title}
          description={strings.settings.debug.about}
          control={() => (
            <PushButton ref={top} onClick={reset}>
              {strings.settings.debug.reset}
            </PushButton>
          )}
        />
        <ChoiceRow label={strings.settings.debug.length} options={lengths} chosen={length} onChoose={setLength} />
        <SwitchRow label={strings.settings.debug.descriptions} checked={descriptions} onChange={setDescriptions} />
        <SwitchRow label={strings.settings.debug.icons} checked={icons} onChange={setIcons} />
        <Row
          label={strings.settings.debug.jump}
          control={() => (
            <>
              <PushButton onClick={() => jump(middle.current)}>{strings.settings.debug.middle}</PushButton>
              <PushButton onClick={() => jump(bottom.current)}>{strings.settings.debug.bottom}</PushButton>
            </>
          )}
        />
      </Group>
      <SampleWindow key={revision} />
      {Array.from({ length: count }, (_, index) => (
        <SampleProfile
          key={`${revision}-${index}`}
          number={index + 1}
          total={count}
          nameRef={index === count / 2 ? middle : undefined}
          descriptions={descriptions}
          icons={icons}
        />
      ))}
      <Group>
        <Row
          label={strings.settings.debug.end}
          control={() => (
            <PushButton ref={bottom} onClick={() => jump(top.current)}>
              {strings.settings.debug.top}
            </PushButton>
          )}
        />
      </Group>
    </>
  );
}

function SampleWindow() {
  const [address, setAddress] = useState<AddressBar>("sidebar");
  const [margins, setMargins] = useState(true);
  return (
    <Group title={strings.settings.debug.preview}>
      <PreviewChoices
        label={strings.settings.addressBar.name}
        options={addressBarOptions}
        chosen={address}
        onChoose={setAddress}
        preview={(position) => <WindowPreview address={position} margins={margins} />}
      />
      <SwitchRow label={strings.settings.windowMargins.name} checked={margins} onChange={setMargins} />
    </Group>
  );
}

function SampleProfile({
  number,
  total,
  nameRef,
  descriptions,
  icons
}: {
  number: number;
  total: number;
  nameRef?: Ref<HTMLInputElement>;
  descriptions: boolean;
  icons: boolean;
}) {
  const [links, setLinks] = useState<LinksFromApps>(number % 2 ? "miniWren" : "tab");
  const [archive, setArchive] = useState<ArchiveAfter>(
    archiveAfterOptions[(number - 1) % archiveAfterOptions.length].id
  );
  const [ask, setAsk] = useState(number % 2 === 1);
  const [passwords, setPasswords] = useState(number % 3 !== 0);
  const [autofill, setAutofill] = useState(false);

  return (
    <Group title={strings.settings.debug.profile({ number, total })}>
      <Row
        label={strings.settings.debug.name}
        control={({ labelId }) => (
          <TextField
            ref={nameRef}
            aria-labelledby={labelId}
            className="settings-control w-40"
            defaultValue={strings.settings.debug.sample({ number })}
          />
        )}
      />
      <ChoiceRow
        label={strings.settings.openUrlsIn.name}
        options={linksFromAppsOptions}
        chosen={links}
        onChoose={setLinks}
      />
      <ChoiceRow
        icon={icons && <LaterIcon size={24} />}
        label={strings.settings.archiveTabsAfter.name}
        description={descriptions ? strings.settings.archiveTabsAfter.about : undefined}
        options={archiveAfterOptions}
        chosen={archive}
        onChoose={setArchive}
      />
      <SwitchRow
        icon={icons && <TabsIcon size={24} />}
        label={strings.settings.askBeforeMovingTabs.name}
        description={descriptions ? strings.settings.askBeforeMovingTabs.about : undefined}
        checked={ask}
        onChange={setAsk}
      />
      <SwitchRow
        icon={icons && <KeyIcon size={24} />}
        label={strings.settings.passwordManager.name}
        description={descriptions ? strings.settings.passwordManager.about : undefined}
        checked={passwords}
        onChange={setPasswords}
      />
      <SwitchRow
        icon={icons && <ShieldIcon size={24} />}
        label={strings.settings.formAutofill.name}
        description={descriptions ? strings.settings.formAutofill.about : undefined}
        checked={autofill}
        onChange={setAutofill}
      />
    </Group>
  );
}
