// The favourites over the space's tabs: their tiles (favorite.tsx), three to
// five to a row, as the setting says or the sidebar has the width, fewer
// filling the row between them. While there are none, a box, outlined in
// dashes, says where they go, until its cross puts it away for good (the app's
// `favoritesTipDismissed`); it fades in and out. Their room eases to them as
// they change (`EasedHeight`). What is dropped on either lands among them
// (drag/item-landing.ts); on the box, last, as it lights up.

import { Star, X } from "lucide-react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import type { FavoritesPerRow } from "@/ipc";
import type { TabItem } from "./items";
import type { SettingsState } from "@/stores/settings";
import { useSpaceList } from "@/stores/window-space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { DropMarkView } from "./drag/drop-mark";
import { FAVORITES_MARK } from "./drag/item";
import { useItemDrop } from "./drag/item-drop";
import { gridLandingAt } from "./drag/item-landing";
import { Favorite } from "./favorite";
import type { ItemActions } from "./item-actions";
import { listOrder, REORDER, TILE_IN, TILE_OUT } from "./rows/row-motion";

// `auto`: as many to a row as fit at 72px, which is three in the narrowest
// sidebar (`SIDEBAR_WIDTH`), but never more than five: none is narrower than
// a fifth of the row, less its four gaps. A number: that many at any width.
const COLUMNS: Record<FavoritesPerRow, string> = {
  auto: "grid-cols-[repeat(auto-fit,minmax(max(72px,(100%-32px)/5),1fr))]",
  "3": "grid-cols-[repeat(auto-fit,minmax(calc((100%-16px)/3),1fr))]",
  "4": "grid-cols-[repeat(auto-fit,minmax(calc((100%-24px)/4),1fr))]",
  "5": "grid-cols-[repeat(auto-fit,minmax(calc((100%-32px)/5),1fr))]"
};

/**
 * `read`: whether the favourites have been read, before which the box is
 * not shown, so it never flashes up before them; nor before the settings
 * are, which say whether it was put away. `settled`: whether the space's
 * content is read whole (space-content.tsx), before which their room takes what
 * comes in at once rather than easing to it.
 */
export function Favorites({
  favorites,
  read,
  settled,
  settings,
  actions
}: {
  favorites: TabItem[];
  read: boolean;
  settled: boolean;
  settings: SettingsState;
  actions: ItemActions;
}) {
  const { profile } = useSpaceList();
  // An incognito window keeps none.
  const keeps = !profile?.offTheRecord;
  const drop = useItemDrop({
    takes: "favorites",
    landingAt: (zone, dragged, x, y) => gridLandingAt(zone, favorites, dragged, x, y),
    enabled: keeps
  });

  const order = listOrder(favorites.map((item) => item.pin ?? -1));

  if (favorites.length === 0) {
    const tip = keeps && read && settings.read && !settings.values.favoritesTipDismissed;
    return (
      <EasedHeight eases={settled}>
        <AnimatePresence initial={false}>
          {tip && (
            <motion.div
              key="tip"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1, transition: TILE_IN }}
              exit={{ opacity: 0, transition: TILE_OUT }}
              className="flex shrink-0 flex-col"
            >
              <div {...drop.handlers} {...{ [FAVORITES_MARK]: "" }} className="flex flex-col">
                <FavoritesTip dropping={drop.over} onDismiss={() => settings.update({ favoritesTipDismissed: true })} />
              </div>
            </motion.div>
          )}
        </AnimatePresence>
      </EasedHeight>
    );
  }
  return (
    <EasedHeight eases={settled}>
      <div
        {...drop.handlers}
        {...{ [FAVORITES_MARK]: "" }}
        className={cn(
          "relative -m-1 mt-1 grid shrink-0 gap-2 rounded-[calc(var(--radius-favorite)+4px)] p-1 transition-colors duration-quick",
          COLUMNS[settings.values.favoritesPerRow],
          drop.over && "bg-hover"
        )}
      >
        {/* A tile that goes fades where it is, out of the grid at once, so
            the others close up as it does. */}
        <AnimatePresence initial={false} mode="popLayout">
          {favorites.map((item) => (
            <Favorite key={item.pin} item={item} order={order} actions={actions} />
          ))}
        </AnimatePresence>
        {drop.landing?.mark && <DropMarkView mark={drop.landing.mark} />}
      </div>
    </EasedHeight>
  );
}

/**
 * The favourites' room, eased to what is in it as that grows or shrinks (a
 * tile on a new row, the box giving way to the first tile), so the pins and
 * the tabs under it slide rather than jump. What is past its edge as it does
 * is hidden, but for the tiles' glow and shadow just past it. Unless it
 * `eases`, it takes what is in it at once: the favourites read as the
 * sidebar comes in are simply there, rather than sliding everything down.
 * While it is not drawn, as the sidebar is not under a page's full screen,
 * what is in it measures nothing: it keeps its height, and takes what is in
 * it at once as it is drawn again, rather than easing open from nothing.
 */
function EasedHeight({ eases, children }: { eases: boolean; children: ReactNode }) {
  const reduced = useReducedMotion();
  const inner = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState<{ height: number | "auto"; eases: boolean }>({ height: "auto", eases: true });
  useLayoutEffect(() => {
    const element = inner.current;
    if (!element) return;
    let undrawn = false;
    const observer = new ResizeObserver(() => {
      if (!element.checkVisibility()) {
        undrawn = true;
        return;
      }
      setRoom({ height: element.offsetHeight, eases: !undrawn });
      undrawn = false;
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  const still = reduced || !eases || !room.eases;
  return (
    <motion.div
      initial={false}
      animate={{ height: room.height }}
      transition={still ? { duration: 0 } : REORDER}
      className="shrink-0 overflow-clip [overflow-clip-margin:8px]"
    >
      <div ref={inner} className="flex flex-col">
        {children}
      </div>
    </motion.div>
  );
}

/** The box where the favourites go while there are none, lit up while a drop on it would make one. */
function FavoritesTip({ onDismiss, dropping }: { onDismiss: () => void; dropping: boolean }) {
  return (
    <div
      className={cn(
        "relative mt-2 flex shrink-0 flex-col items-center rounded-favorite border border-dashed border-fg-4 px-5 pt-3 pb-2.5 text-center transition-colors duration-quick",
        dropping && "border-fg-3 bg-hover"
      )}
    >
      <Glyph icon={Star} size={20} weight="light" className="mb-1.5 text-fg-2" />
      <span className="font-semibold">{strings.sidebar.favourites.tipTitle}</span>
      <span className="text-caption text-fg-3">{strings.sidebar.favourites.tipBody}</span>
      <Button
        icon={X}
        iconSize={13}
        label={strings.common.buttons.close}
        className="no-drag absolute top-1 right-1"
        onClick={onDismiss}
      />
    </div>
  );
}
