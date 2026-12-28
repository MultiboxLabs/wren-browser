// The search of a folded folder's menu (folder-menu.tsx): which pins it is
// over, in what order, and which of them the words typed find.

import { type DrawnSide, type Item, itemTitle, type TabItem } from "@/features/sidebar/items";

/**
 * Every pinned tab in `items`, at any depth, most recently used first by
 * `usedAt`; those used at once, in the folder's order.
 */
export function pinsIn(items: Item[], usedAt: (pin: TabItem) => number): TabItem[] {
  const flat = (items: Item[]): TabItem[] =>
    items.flatMap((item) => (item.kind === "folder" ? flat(item.items) : item.kind === "tab" ? [item] : []));
  return flat(items).sort((a, b) => usedAt(b) - usedAt(a));
}

/**
 * Whether `pin` has `words`, which are lower case, in the title its row
 * shows, as `sides` draw it, or in the title or an address kept for it.
 */
export function matches(pin: TabItem, sides: DrawnSide[], words: string) {
  const pages = pin.sides.flatMap(({ page }) => (page ? [page] : []));
  const kept = pages.map((page) => page.title).join(" | ");
  return [itemTitle(pin, sides), pin.name || kept, ...pages.map((page) => page.url)].some((text) =>
    text.toLocaleLowerCase().includes(words)
  );
}
