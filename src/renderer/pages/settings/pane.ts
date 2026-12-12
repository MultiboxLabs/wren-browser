// What a pane of the Settings window is (pane-list.tsx lists them), and
// what each pane's content is given (panes/).

import type { ComponentType } from "react";
import type { Channel } from "@/ipc";
import type { SettingsState } from "@/state/settings";

/** What a pane's content is given: the settings, as the window reads and changes them. */
export type PaneProps = { settings: SettingsState };

/** A setting's text, as its row shows it, which the sidebar's search finds a pane by. */
type PaneSetting = { name: string; about?: string; options?: { label: string }[] };

export type Pane = {
  id: string;
  name: string;
  Icon: ComponentType<{ size?: number }>;
  Content: ComponentType<PaneProps>;
  devOnly?: boolean;
  /** Its settings, as the search finds them. */
  finds: (channel: Channel | undefined) => PaneSetting[];
};
