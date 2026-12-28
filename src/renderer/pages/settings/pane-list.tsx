// The Settings window's panes, in the sidebar's order and sections: each
// with its icon (pane-icons.tsx), its name, what it shows (panes/), and the
// names, descriptions and choices that the sidebar searches, which each pane
// lists beside its rows.

import { KeyIcon, ShieldIcon } from "@/components/icons/option-icons";
import type { Channel } from "@/ipc";
import { strings } from "@/strings";
import type { Pane, SettingNeeds } from "./pane";
import {
  AboutIcon,
  AppearanceIcon,
  DebugIcon,
  ExtensionsIcon,
  GeneralIcon,
  ShortcutsIcon,
  TabsIcon
} from "./pane-icons";
import { AboutPane, aboutSettings } from "./panes/about";
import { AppearancePane, appearanceSettings } from "./panes/appearance";
import { AutofillPane, autofillSettings } from "./panes/autofill";
import { DebugPane, debugSettings } from "./panes/debug";
import { ExtensionsPane, extensionsSettings } from "./panes/extensions";
import { GeneralPane, generalSettings } from "./panes/general";
import { PrivacyPane, privacySettings } from "./panes/privacy";
import { ShortcutsPane, shortcutsSettings } from "./panes/shortcuts/shortcuts";
import { TabsPane, tabsSettings } from "./panes/tabs";

const SECTIONS: { label?: string; panes: Pane[] }[] = [
  {
    panes: [
      {
        id: "general",
        name: strings.settings.panes.general,
        Icon: GeneralIcon,
        Content: GeneralPane,
        settings: generalSettings
      },
      {
        id: "appearance",
        name: strings.settings.panes.appearance,
        Icon: AppearanceIcon,
        Content: AppearancePane,
        settings: appearanceSettings
      },
      {
        id: "tabs",
        name: strings.settings.panes.tabs,
        Icon: TabsIcon,
        Content: TabsPane,
        settings: tabsSettings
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
        settings: privacySettings
      },
      {
        id: "autofill",
        name: strings.settings.panes.autofill,
        Icon: KeyIcon,
        Content: AutofillPane,
        settings: autofillSettings
      },
      {
        id: "extensions",
        name: strings.settings.panes.extensions,
        Icon: ExtensionsIcon,
        Content: ExtensionsPane,
        settings: extensionsSettings
      }
    ]
  },
  {
    label: strings.common.app.name,
    panes: [
      {
        id: "shortcuts",
        name: strings.settings.panes.shortcuts,
        Icon: ShortcutsIcon,
        Content: ShortcutsPane,
        settings: shortcutsSettings
      },
      {
        id: "about",
        name: strings.settings.panes.about,
        Icon: AboutIcon,
        Content: AboutPane,
        settings: aboutSettings
      },
      {
        id: "debug",
        name: strings.settings.panes.debug,
        Icon: DebugIcon,
        Content: DebugPane,
        devOnly: true,
        settings: debugSettings
      }
    ]
  }
];

/** Keep a whole section when its heading matches, and omit empty sections. */
export function searchSettings(query: string, channel: Channel | undefined, has: SettingNeeds) {
  const search = query.trim().toLowerCase();
  const sections = SECTIONS.map(({ label, panes }) => {
    const all = !search || label?.toLowerCase().includes(search);
    return {
      label,
      panes: panes.filter((pane) => (!pane.devOnly || channel === "dev") && (all || finds(pane, search, has)))
    };
  }).filter(({ panes }) => panes.length > 0);
  const matchesMore = search.length > 0 && strings.settings.moreSettings.name.toLowerCase().includes(search);
  return { sections, matchesMore };
}

/** Searches a pane and its settings, including the choices hidden in menus. */
function finds(pane: Pane, query: string, has: SettingNeeds) {
  const matches = (text: string) => text.toLowerCase().includes(query);
  return (
    matches(pane.name) ||
    pane.settings.some(
      ({ name, about, options, needs }) =>
        (!needs || has[needs]) &&
        (matches(name) || (about && matches(about)) || options?.some(({ label }) => matches(label)))
    )
  );
}

/** The pane the window opens on. */
export const FIRST_PANE = SECTIONS[0].panes[0];
