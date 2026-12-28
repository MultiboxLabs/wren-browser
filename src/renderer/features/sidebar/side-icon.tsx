import type { DrawnSide } from "./items";
import { Favicon } from "@/components/icons/favicon";

/**
 * The icon a side of a tab item shows (features/sidebar/items.ts): its Chromium tab's,
 * wherever the tab has gone, or else its kept page's. A tab on its kept page
 * has no icon of its own until Chromium fetches it, so the kept one shows
 * until then.
 */
export function SideIcon({ side }: { side: DrawnSide }) {
  const { page, tab, away } = side;
  if (!tab) return page && <Favicon url={page.url} icon={page.favicon} />;
  const standIn = away ? null : page?.favicon;
  return <Favicon url={tab.url} icon={tab.favicon ?? standIn} />;
}
