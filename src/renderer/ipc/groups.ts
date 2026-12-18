import type { GroupsGroup, GroupsRename, TabsGroupColor } from "./types.generated";

/** One of Chromium's group colours. */
export type GroupColor = TabsGroupColor;

/** A tab group, as the sidebar heads its tabs. */
export type TabGroup = GroupsGroup;

export const groups = {
  /** Collapses an open group, or opens a collapsed one. */
  toggle: (id: string) => wren.invoke<null>("groups.toggle", id),
  rename: (id: string, title: string) => wren.invoke<null>("groups.rename", { id, title } satisfies GroupsRename)
};
