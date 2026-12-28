// The Settings window's panes, in the sidebar's order and sections: each
// with its icon (pane-icons.tsx), its name, what it shows (panes/), and the
// names, descriptions and choices that the sidebar searches.

import { KeyIcon, ShieldIcon } from "@/components/icons/option-icons";
import type { Channel } from "@/ipc";
import {
  addressBarOptions,
  archiveAfterOptions,
  favoritesPerRowOptions,
  layoutModeOptions,
  linksFromAppsOptions,
  updateChannels
} from "@/pages/settings/options";
import { preferenceOptions, SHORTCUT_GROUPS } from "@/pages/settings/panes/shortcuts/commands";
import { strings } from "@/strings";
import { aboutLinks, acknowledgementGroups } from "./links";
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
import { AboutPane } from "./panes/about";
import { AppearancePane } from "./panes/appearance";
import { AutofillPane } from "./panes/autofill";
import { DebugPane } from "./panes/debug";
import { ExtensionsPane } from "./panes/extensions";
import { GeneralPane } from "./panes/general";
import { PrivacyPane } from "./panes/privacy";
import { ShortcutsPane } from "./panes/shortcuts/shortcuts";
import { TabsPane } from "./panes/tabs";

const SECTIONS: { label?: string; panes: Pane[] }[] = [
  {
    panes: [
      {
        id: "general",
        name: strings.settings.panes.general,
        Icon: GeneralIcon,
        Content: GeneralPane,
        settings: [
          strings.settings.defaultBrowser,
          { name: strings.settings.defaultBrowser.makeDefault },
          { ...strings.settings.openUrlsIn, options: linksFromAppsOptions },
          { name: strings.menus.app.warnBeforeQuitting, needs: "quitWarning" },
          { name: strings.settings.updates.title },
          { name: strings.menus.app.checkForUpdates },
          { name: strings.settings.updateChannel.name, options: updateChannels },
          strings.settings.automaticUpdates
        ]
      },
      {
        id: "appearance",
        name: strings.settings.panes.appearance,
        Icon: AppearanceIcon,
        Content: AppearancePane,
        settings: [
          { name: strings.settings.layoutMode.name, options: layoutModeOptions },
          { ...strings.settings.favouritesPerRow, options: favoritesPerRowOptions },
          { ...strings.settings.windowMargins, needs: "marginsOptional" },
          { ...strings.settings.autoHideTopBar, needs: "topBar" },
          {
            name: strings.settings.windowRadiusOffset.name,
            about: strings.settings.windowRadiusOffset.about({ radius: "" })
          },
          { name: strings.settings.addressBar.name, options: addressBarOptions, needs: "sidebar" },
          strings.settings.matchPageColour
        ]
      },
      {
        id: "tabs",
        name: strings.settings.panes.tabs,
        Icon: TabsIcon,
        Content: TabsPane,
        settings: [
          { ...strings.settings.archiveTabsAfter, options: archiveAfterOptions },
          strings.settings.askBeforeMovingTabs,
          strings.settings.autoPictureInPicture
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
        settings: [strings.settings.adBlockerInNewProfiles, strings.settings.helpImproveWren]
      },
      {
        id: "autofill",
        name: strings.settings.panes.autofill,
        Icon: KeyIcon,
        Content: AutofillPane,
        settings: [strings.settings.passwordManager, strings.settings.formAutofill]
      },
      {
        id: "extensions",
        name: strings.settings.panes.extensions,
        Icon: ExtensionsIcon,
        Content: ExtensionsPane,
        settings: [{ name: strings.settings.extensions.manage }, { name: strings.settings.extensions.add }]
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
        settings: [
          ...SHORTCUT_GROUPS.flatMap(({ commands }) =>
            commands.map(({ name }) => ({ name, options: preferenceOptions }))
          ),
          { name: strings.settings.shortcuts.restoreDefault }
        ]
      },
      {
        id: "about",
        name: strings.settings.panes.about,
        Icon: AboutIcon,
        Content: AboutPane,
        settings: [
          { name: strings.settings.about.name },
          { name: strings.settings.about.version({ version: "" }) },
          { name: strings.settings.about.channel },
          { name: strings.settings.about.runtime },
          { name: strings.settings.about.chromium },
          ...aboutLinks,
          { name: strings.settings.acknowledgements.name },
          ...acknowledgementGroups.flatMap(({ title, links }) => [{ name: title }, ...links]),
          { name: strings.settings.about.copyright }
        ]
      },
      {
        id: "debug",
        name: strings.settings.panes.debug,
        Icon: DebugIcon,
        Content: DebugPane,
        devOnly: true,
        settings: [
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
