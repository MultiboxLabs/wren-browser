// The Library's settings, in groups under their names: a row for each, its
// name with what it does in a tooltip, and its control at the row's end, as
// the system's settings are laid out. A search keeps the rows it matches, or
// a whole group whose name it matches.

import { ChevronsUpDown, Info } from "lucide-react";
import type { ReactNode } from "react";
import type { AddressBar, LinksFromApps } from "@/ipc";
import {
  archiveAfterOptions,
  DEFAULT_ARCHIVE_AFTER,
  DEFAULT_LINKS_FROM_APPS,
  type LibrarySettings
} from "@/state/library";
import { Button } from "@/components/ui/button";
import { Menu } from "@/components/ui/menu";
import { Switch } from "@/components/ui/switch";
import { Tooltip } from "@/components/ui/tooltip";
import { Glyph } from "@/components/ui/glyph";
import { strings } from "@/strings";
import { Empty, matches } from "./rows";

/** Where the page's address can show, as the Address Bar menu names each place. */
const addressBarOptions: { id: AddressBar; label: string }[] = [
  { id: "sidebar", label: strings.settings.addressBar.sidebar },
  { id: "top", label: strings.settings.addressBar.abovePage }
];

/** Where a link from another app can open, as the menu names each place. */
const linksFromAppsOptions: { id: LinksFromApps; label: string }[] = [
  { id: "miniWren", label: strings.settings.openUrlsIn.miniWren },
  { id: "tab", label: strings.settings.openUrlsIn.newTab }
];

type Setting = { name: string; about: string; control: ReactNode };
type Group = { name: string; settings: Setting[] };

export function Settings({ query, settings }: { query: string; settings: LibrarySettings }) {
  const { values, update } = settings;
  // A switch named as its row is, for VoiceOver.
  const toggle = (name: string, checked: boolean, onChange: (on: boolean) => void) => (
    <Switch label={name} checked={checked} onCheckedChange={onChange} />
  );
  const groups: Group[] = [
    {
      name: strings.settings.groups.appearance,
      settings: [
        {
          name: strings.settings.windowMargins.name,
          about: strings.settings.windowMargins.about,
          control: toggle(strings.settings.windowMargins.name, values.windowMargins, (windowMargins) =>
            update({ windowMargins })
          )
        },
        {
          name: strings.settings.addressBar.name,
          about: strings.settings.addressBar.about,
          control: (
            <ChoiceMenu
              options={addressBarOptions}
              chosen={values.addressBar}
              onChoose={(addressBar) => update({ addressBar })}
            />
          )
        }
      ]
    },
    {
      name: strings.settings.groups.tabs,
      settings: [
        {
          name: strings.settings.openUrlsIn.name,
          about: strings.settings.openUrlsIn.about,
          control: (
            <ChoiceMenu
              options={linksFromAppsOptions}
              chosen={values.linksFromApps}
              byDefault={DEFAULT_LINKS_FROM_APPS}
              onChoose={(linksFromApps) => update({ linksFromApps })}
            />
          )
        },
        {
          name: strings.settings.archiveTabsAfter.name,
          about: strings.settings.archiveTabsAfter.about,
          control: (
            <ChoiceMenu
              options={archiveAfterOptions}
              chosen={values.archiveAfter}
              byDefault={DEFAULT_ARCHIVE_AFTER}
              onChoose={(archiveAfter) => update({ archiveAfter })}
            />
          )
        },
        {
          name: strings.settings.askBeforeMovingTabs.name,
          about: strings.settings.askBeforeMovingTabs.about,
          control: toggle(
            strings.settings.askBeforeMovingTabs.name,
            values.askBeforeProfileMove,
            (askBeforeProfileMove) => update({ askBeforeProfileMove })
          )
        }
      ]
    },
    {
      name: strings.settings.groups.privacy,
      settings: [
        {
          name: strings.settings.adBlockerInNewProfiles.name,
          about: strings.settings.adBlockerInNewProfiles.about,
          control: toggle(
            strings.settings.adBlockerInNewProfiles.name,
            values.blockAdsInNewProfiles,
            (blockAdsInNewProfiles) => update({ blockAdsInNewProfiles })
          )
        },
        {
          name: strings.settings.helpImproveWren.name,
          about: strings.settings.helpImproveWren.about,
          control: toggle(strings.settings.helpImproveWren.name, values.shareUsageData, (shareUsageData) =>
            update({ shareUsageData })
          )
        }
      ]
    },
    {
      name: strings.settings.groups.autofill,
      settings: [
        {
          name: strings.settings.passwordManager.name,
          about: strings.settings.passwordManager.about,
          control: toggle(strings.settings.passwordManager.name, values.passwordManager, (passwordManager) =>
            update({ passwordManager })
          )
        },
        {
          name: strings.settings.formAutofill.name,
          about: strings.settings.formAutofill.about,
          control: toggle(strings.settings.formAutofill.name, values.autofill, (autofill) => update({ autofill }))
        }
      ]
    },
    {
      name: strings.settings.groups.updates,
      settings: [
        {
          name: strings.settings.automaticUpdates.name,
          about: strings.settings.automaticUpdates.about,
          control: toggle(strings.settings.automaticUpdates.name, values.automaticUpdates, (automaticUpdates) =>
            update({ automaticUpdates })
          )
        },
        // A Dev build has nothing to update to.
        ...(values.channel === "dev"
          ? []
          : [
              {
                name: strings.settings.betaUpdates.name,
                // Never back to an older version: off, a beta stays until a release passes it.
                about:
                  values.channel === "beta"
                    ? strings.settings.betaUpdates.aboutOnBeta
                    : strings.settings.betaUpdates.about,
                control: toggle(strings.settings.betaUpdates.name, values.betaUpdates, (betaUpdates) =>
                  update({ betaUpdates })
                )
              }
            ])
      ]
    }
  ];
  const shown = groups
    .map((group) => ({
      ...group,
      settings: matches(query, group.name)
        ? group.settings
        : group.settings.filter(({ name, about }) => matches(query, name, about))
    }))
    .filter((group) => group.settings.length > 0);
  if (shown.length === 0) return <Empty>{strings.settings.search.noResults}</Empty>;
  return (
    <div className="no-drag flex flex-col gap-3 px-3">
      {shown.map((group) => (
        <section key={group.name} className="flex flex-col">
          <h3 className="flex h-6 items-center text-caption font-semibold text-fg-3">{group.name}</h3>
          {group.settings.map((setting) => (
            <SettingRow key={setting.name} {...setting} />
          ))}
        </section>
      ))}
    </div>
  );
}

function SettingRow({ name, about, control }: Setting) {
  return (
    <div className="flex min-h-11 items-center gap-2 py-1.5">
      <span className="flex min-w-0 flex-1 items-center gap-1.5">
        <span className="truncate">{name}</span>
        <Tooltip label={about}>
          <span role="img" aria-label={about} className="grid shrink-0 glyph-2">
            <Glyph icon={Info} size={14} />
          </span>
        </Tooltip>
      </span>
      {control}
    </div>
  );
}

/**
 * A setting with a few choices: a button that says the one chosen, and a menu
 * of them all. `byDefault`: the menu marks it "(default)"; the button says
 * only what is chosen.
 */
function ChoiceMenu<Id extends string>({
  options,
  chosen,
  byDefault,
  onChoose
}: {
  options: { id: Id; label: string }[];
  chosen: Id;
  byDefault?: Id;
  onChoose: (id: Id) => void;
}) {
  return (
    <Menu
      checked={chosen}
      onSelect={onChoose}
      items={options.map(({ id, label }) => ({
        id,
        label: id === byDefault ? strings.settings.choices.byDefault({ choice: label }) : label
      }))}
      trigger={
        <Button variant="filled" className="gap-1 pr-1.5 font-medium">
          {options.find(({ id }) => id === chosen)?.label}
          <Glyph icon={ChevronsUpDown} size={13} className="shrink-0 glyph-2" />
        </Button>
      }
    />
  );
}
