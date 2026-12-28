// The user's profiles, as the app lists them. The app says the spaces changed
// when a profile comes, goes or changes too, here or in another window.

import { type ProfileEntry, profiles, spaces } from "@/ipc";
import { logFailureThen } from "@/utils/log";
import { appList } from "./app-list";
import { useKept } from "./app-value";

const store = appList<ProfileEntry>(profiles.list, spaces.onChanged);

export const useProfiles = () => useKept(store);

export const reloadProfiles = store.reload;

/** Makes a profile, in the list by the time it answers with it; rejects if the app can't. */
export async function createProfile(name: string) {
  const entry = await profiles.create(name);
  store.change((list) => (list.some(({ id }) => id === entry.id) ? list : [...list, entry]));
  return entry;
}

/** Renames one; rejects if the app can't. The app's list says what changed, as it may have changed nothing. */
export async function renameProfile(id: string, name: string) {
  await profiles.rename(id, name);
  await store.reload();
}

/** Deletes one; rejects if the app can't. */
export async function deleteProfile(id: string) {
  await profiles.delete(id);
  await store.reload();
}

/** Opens a window for one. One deleted in the meantime fails it: the list is read again, without it. */
export const openProfileWindow = (id: string) => void profiles.openWindow(id).catch(logFailureThen(store.reload));
