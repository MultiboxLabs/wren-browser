// The Settings window's panes, in the sidebar's order and sections: each
// with its icon (pane-icons.tsx), its name, what it shows (panes/), and the
// names, descriptions and choices that the sidebar searches.

import { KeyIcon, ShieldIcon } from "@/components/option-icons";
import type { Channel } from "@/ipc";
import { addressBarOptions, archiveAfterOptions, linksFromAppsOptions } from "@/state/settings";
import { strings } from "@/strings";
import type { Pane } from "./pane";
import { AppearanceIcon, DebugIcon, GeneralIcon, TabsIcon, UpdatesIcon } from "./pane-icons";
import { AppearancePane } from "./panes/appearance";
import { AutofillPane } from "./panes/autofill";
import { DebugPane } from "./panes/debug";
import { GeneralPane } from "./panes/general";
import { PrivacyPane } from "./panes/privacy";
import { TabsPane } from "./panes/tabs";
import { betaUpdatesSetting, UpdatesPane } from "./panes/updates";

const SECTIONS: { label?: string; panes: Pane[] }[] = [
  {
    panes: [
      {
        id: "general",
        name: strings.settings.panes.general,
        Icon: GeneralIcon,
        Content: GeneralPane,
        finds: () => [
          { name: strings.settings.defaultBrowser.make, about: strings.settings.defaultBrowser.makeAbout },
          { name: strings.settings.openUrlsIn.name, options: linksFromAppsOptions },
          strings.settings.moreSettings
        ]
      },
      {
        id: "appearance",
        name: strings.settings.panes.appearance,
        Icon: AppearanceIcon,
        Content: AppearancePane,
        finds: () => [
          strings.settings.windowMargins,
          { name: strings.settings.addressBar.name, options: addressBarOptions }
        ]
      },
      {
        id: "tabs",
        name: strings.settings.panes.tabs,
        Icon: TabsIcon,
        Content: TabsPane,
        finds: () => [
          { ...strings.settings.archiveTabsAfter, options: archiveAfterOptions },
          strings.settings.askBeforeMovingTabs
        ]
      }
    ]
  },
  {
    label: strings.settings.sections.browsing,
    panes: [
      {
        id: "privacy",
        name: strings.settings.panes.privacy,
        Icon: ShieldIcon,
        Content: PrivacyPane,
        finds: () => [strings.settings.adBlockerInNewProfiles, strings.settings.helpImproveWren]
      },
      {
        id: "autofill",
        name: strings.settings.panes.autofill,
        Icon: KeyIcon,
        Content: AutofillPane,
        finds: () => [strings.settings.passwordManager, strings.settings.formAutofill]
      }
    ]
  },
  {
    label: strings.common.app.name,
    panes: [
      {
        id: "updates",
        name: strings.settings.panes.updates,
        Icon: UpdatesIcon,
        Content: UpdatesPane,
        finds: (channel) => {
          const beta = betaUpdatesSetting(channel);
          return beta ? [strings.settings.automaticUpdates, beta] : [strings.settings.automaticUpdates];
        }
      },
      {
        id: "debug",
        name: strings.settings.panes.debug,
        Icon: DebugIcon,
        Content: DebugPane,
        devOnly: true,
        finds: () => [
          { name: strings.settings.debug.title },
          { name: strings.settings.debug.length },
          { name: strings.settings.debug.descriptions },
          { name: strings.settings.debug.icons },
          { name: strings.settings.debug.preview },
          { name: strings.settings.debug.name }
        ]
      }
    ]
  }
];

/** Keep a whole section when its heading matches, and omit empty sections. */
export function sectionsFor(query: string, channel: Channel | undefined) {
  const search = query.trim().toLowerCase();
  return SECTIONS.map(({ label, panes }) => {
    const all = !search || label?.toLowerCase().includes(search);
    return {
      label,
      panes: panes.filter((pane) => (!pane.devOnly || channel === "dev") && (all || finds(pane, search, channel)))
    };
  }).filter(({ panes }) => panes.length > 0);
}

/** Searches a pane and its settings, including the choices hidden in menus. */
function finds(pane: Pane, query: string, channel: Channel | undefined) {
  const matches = (text: string) => text.toLowerCase().includes(query);
  return (
    matches(pane.name) ||
    pane
      .finds(channel)
      .some(
        ({ name, about, options }) =>
          matches(name) || (about && matches(about)) || options?.some(({ label }) => matches(label))
      )
  );
}

/** The pane the window opens on. */
export const FIRST_PANE = SECTIONS[0].panes[0];
