// Keeps what the app says again as it was. The app sends a list whole when
// any of it changes, so each item comes as a new object; one that says what
// it said before is kept as the object it was, for React to see it is the
// same and leave what draws it.

/** Whether both are the same items, compared as `===` does, in the same order. */
export const sameItems = (a: readonly unknown[], b: readonly unknown[]) =>
  a.length === b.length && a.every((each, at) => each === b[at]);

/**
 * `next`, with each item that is the `same` as `previous`'s of its ID, by its
 * fields unless told otherwise, kept as that item; `previous` itself if no
 * item changed.
 */
export function settle<T extends { id: unknown }>(
  previous: readonly T[] | undefined,
  next: T[],
  same: (was: T, next: T) => boolean = sameFields
): T[] {
  const before = new Map(previous?.map((item) => [item.id, item]));
  let changed = next.length !== previous?.length;
  const settled = next.map((item, index) => {
    const old = before.get(item.id);
    const kept = old && same(old, item) ? old : item;
    if (kept !== previous?.[index]) changed = true;
    return kept;
  });
  return changed ? settled : (previous as T[]);
}

/**
 * `previous` with each of `changed` in place of its item of that ID, but for
 * one that says what that did; `previous` itself if none is put in. One that
 * `previous` doesn't have is left out.
 */
export function settleSome<T extends { id: unknown }>(previous: T[], changed: readonly T[]): T[] {
  let settled = previous;
  for (const item of changed) {
    const at = previous.findIndex(({ id }) => id === item.id);
    if (at < 0 || sameFields(previous[at], item)) continue;
    if (settled === previous) settled = [...previous];
    settled[at] = item;
  }
  return settled;
}

// Each field the same value, compared as `===` does: the fields the app
// sends are strings, numbers, booleans and null.
function sameFields(a: object, b: object) {
  const keys = Object.keys(a);
  return (
    keys.length === Object.keys(b).length &&
    keys.every((key) => (a as Record<string, unknown>)[key] === (b as Record<string, unknown>)[key])
  );
}
