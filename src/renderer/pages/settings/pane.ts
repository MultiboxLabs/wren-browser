// What a pane of the Settings window is (pane-list.tsx lists them), the
// pages a pane can open in its place, and what each one's content is given
// (panes/).

import type { ComponentType } from "react";
import type { QuitWarningState } from "@/pages/settings/quit-warning";
import type { SettingsState } from "@/stores/settings";

/**
 * What a pane's content is given: the settings, as the window reads and
 * changes them, the quit warning state, and `open`, which shows a page of
 * its own in its place.
 */
export type PaneProps = { settings: SettingsState; quitWarning: QuitWarningState; open: (page: Page) => void };

/** A page that shows in place of the pane that opens it, under its own title, until Back. */
export type Page = { id: string; name: string; Content: ComponentType<PaneProps> };

/** What some settings' rows show only with: macOS's quit warning, and a window with a top bar or a sidebar. */
export type SettingNeeds = { quitWarning: boolean; topBar: boolean; sidebar: boolean; marginsOptional: boolean };

/** A setting's text, as its row shows it, which the sidebar's search finds a pane by. */
export type PaneSetting = {
  name: string;
  about?: string;
  options?: { label: string }[];
  /** Its row shows only where there is this. */
  needs?: keyof SettingNeeds;
};

export type Pane = Page & {
  Icon: ComponentType<{ size?: number }>;
  devOnly?: boolean;
  /** Its settings, and its pages' too, as the search finds them. */
  settings: PaneSetting[];
};
