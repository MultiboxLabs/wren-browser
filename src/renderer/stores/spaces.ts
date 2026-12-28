// The user's spaces, of every profile, in the order the user gave them, as the
// app lists them. A space is made in the sidebar (new-space.ts).

import { type NewSpace, type SpaceEntry, spaces } from "@/ipc";
import { appList } from "./app-list";
import { useKept } from "./app-value";

const store = appList<SpaceEntry>(spaces.list, spaces.onChanged);

export const useSpaces = () => useKept(store);

export const reloadSpaces = store.reload;

/**
 * Changes one; rejects if the app can't. The change is in the list by the
 * time it is done, so what previewed it can go without the space showing as
 * it was.
 */
export async function updateSpace(id: number, change: Partial<NewSpace>) {
  const updated = await spaces.update(id, change);
  store.change((list) => list.map((space) => (space.id === id ? updated : space)));
}

/** Moves one to `index` among every space; rejects if the app can't. */
export async function moveSpace(id: number, index: number) {
  await spaces.move(id, index);
}

/** Deletes one; rejects if the app can't. */
export async function deleteSpace(id: number) {
  await spaces.delete(id);
}
