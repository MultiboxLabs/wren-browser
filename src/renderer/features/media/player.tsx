// The media player, at the bottom of the sidebar, above the update: a card for
// each tab out of sight that plays something (cards.ts). They are piled
// up, the one that last started to play in front, with the edges of the others
// above it (pile.ts). A rest of the pointer on the pile, or the keyboard's
// focus, fans it out upward, over the list, into a card each with all its
// controls (fan.ts, card.tsx). How it moves is motion.ts's.

import { AnimatePresence, motion, type MotionValue, useIsPresent, useReducedMotion } from "motion/react";
import { type ReactNode, type RefObject, useLayoutEffect, useRef } from "react";
import { useHoldWhile } from "@/hooks/hold";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { MediaCard } from "./card";
import { useMediaCards } from "./cards";
import { useFan } from "./fan";
import { comesFrom, goesTo, isInstant, LEAVE, type Moment, transitionsOf } from "./motion";
import { pileHeight, placeInPile, stepInPile } from "./pile";

// The room above it, as above the update.
const ABOVE = 8;

type Reach = {
  /** How far up from the pile it reaches over the list, open. */
  cover: MotionValue<number>;
  /** The room it takes at the bottom of the sidebar, closed or open. */
  room: MotionValue<number>;
};

export function MediaPlayer(reach: Reach) {
  const { cards, control } = useMediaCards();
  return (
    <AnimatePresence initial={false}>
      {cards.length > 0 && <Pile cards={cards} control={control} {...reach} />}
    </AnimatePresence>
  );
}

/** Keeps `cover` and `room` as high as `box` and `outer` are drawn, `box` past the `rest` of the pile; 0 once they are gone. */
function useReach(
  outer: RefObject<HTMLElement | null>,
  box: RefObject<HTMLElement | null>,
  rest: number,
  { cover, room }: Reach
) {
  useLayoutEffect(() => {
    const [outside, inside] = [outer.current, box.current];
    if (!outside || !inside) return;
    const observer = new ResizeObserver(() => {
      room.set(outside.offsetHeight);
      cover.set(Math.max(0, inside.offsetHeight - rest));
    });
    observer.observe(outside);
    observer.observe(inside);
    return () => observer.disconnect();
  }, [outer, box, rest, cover, room]);
  useLayoutEffect(
    () => () => {
      room.set(0);
      cover.set(0);
    },
    [cover, room]
  );
}

function Pile({ cards, control, cover, room }: ReturnType<typeof useMediaCards> & Reach) {
  const { fan, order, handlers } = useFan(cards.map(({ tab }) => tab));
  const { open } = fan;
  // The last card is going, and the player with it.
  const present = useIsPresent();
  const still = useReducedMotion() ?? false;
  const moment: Moment = { ...fan, present, still };
  const transitions = transitionsOf(moment);
  // The floating sidebar stays out while it is open.
  useHoldWhile(open);

  const rest = pileHeight(cards.length, false);
  const height = pileHeight(cards.length, open);
  const taken = ABOVE + rest;
  const outer = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  useReach(outer, box, rest, { cover, room });

  return (
    // Its room alone: the cards come and go themselves. With Reduce Motion, it
    // stays until they have faded.
    <motion.div
      ref={outer}
      initial={{ height: still ? taken : 0 }}
      animate={{ height: taken, opacity: 1 }}
      exit={still ? { opacity: 0, transition: LEAVE } : { height: 0 }}
      transition={transitions.room}
      className="relative"
    >
      <motion.div
        ref={box}
        role="group"
        aria-label={strings.media.player.label}
        initial={false}
        animate={{ height: present ? height : 0 }}
        transition={transitions.reach}
        {...handlers}
        className="no-drag absolute inset-x-0 bottom-0 max-h-[50vh]"
      >
        {/* Scrolled from its bottom, where the front card is, once it is as high
            as it may be. Only then is it cut off, a little past the cards for
            their shadows: a card that comes or goes is seen past the pile. */}
        <div
          className={cn(
            "pointer-events-none absolute -inset-2 flex flex-col-reverse p-2 scrollbar-none",
            open && present && height > window.innerHeight / 2 ? "overflow-y-auto" : "overflow-visible"
          )}
        >
          <div className="pointer-events-auto relative isolate shrink-0" style={{ height }}>
            <AnimatePresence>
              {order.map((tab, at) => {
                const media = cards.find((card) => card.tab === tab);
                if (!media) return null;
                const depth = order.length - 1 - at;
                return (
                  <PiledCard key={tab} at={at} depth={depth} moment={moment}>
                    <MediaCard
                      media={media}
                      control={(action) => control(tab, action)}
                      open={open}
                      instant={isInstant(moment)}
                      front={depth === 0}
                    />
                  </PiledCard>
                );
              })}
            </AnimatePresence>
          </div>
        </div>
      </motion.div>
    </motion.div>
  );
}

// A card's colour by its step back in the pile. All are solid: a card seen
// through would take the space's colour and read as a shadow.
const FACES = ["bg-(--media-card)", "bg-(--media-card-behind)", "bg-(--media-card-last)"] as const;

type PiledCardProps = { at: number; depth: number; moment: Moment; children: ReactNode };

/** A card's place, `at` so many from the back of the pile and `depth` behind the front one, and how it moves there. */
function PiledCard({ at, depth, moment, children }: PiledCardProps) {
  const { open, present } = moment;
  const behind = !open && depth > 0;
  return (
    <motion.div
      inert={behind}
      initial={comesFrom(depth, moment)}
      animate={present ? placeInPile(depth, open) : goesTo(depth, moment)}
      // With the pile open, it goes under the one that slides into its place.
      exit={{ ...goesTo(depth, moment), ...(open && { zIndex: -1 }), transition: LEAVE }}
      transition={transitionsOf(moment).card}
      style={{ zIndex: at, originY: 0 }}
      className={cn(
        "absolute bottom-0 rounded-field shadow-(--media-edge)",
        FACES[open ? 0 : stepInPile(depth)],
        !isInstant(moment) && "transition-[background-color] duration-move ease-out-strong"
      )}
    >
      {/* Behind another, only its edge is seen. What is on it is cut off by that
          edge, which passes over it as the card folds. */}
      <div
        className={cn(
          "relative size-full overflow-clip rounded-[inherit]",
          !isInstant(moment) && "transition-opacity ease-out-strong",
          // One that comes to the front shows what is on it once the card that
          // left has faded, or both would be seen at once.
          open || behind ? "duration-quick" : "delay-60 duration-quick",
          behind && "opacity-0"
        )}
      >
        {children}
      </div>
    </motion.div>
  );
}
