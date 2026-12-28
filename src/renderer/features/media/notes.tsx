// Musical notes that float up off an icon for as long as something plays, such as
// a tab's: a few that go round, each a beat after the one before. The animations
// alone keep the beat (notes.css), so as they stop and go on, with the window out
// of use or the notes hidden, none falls out of step. They are drawn over the
// whole window, so what the icon is in, a card or a list that scrolls, never cuts
// them off.

import { Music, Music2 } from "lucide-react";
import { type AnimationEvent, type CSSProperties, type ReactNode, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Glyph } from "@/components/ui/glyph";

// How many there are, how long after one the next comes, and how long after it
// starts the first does, in milliseconds. Each is in the air until it comes again.
const COUNT = 3;
const BEAT = 420;
const FIRST = 350;

/** How each is drawn, in turn: how far it drifts across, in points, how it leans, in degrees, and its size. */
const SHAPES = [
  { icon: Music2, drift: 5, lean: 10, size: 10 },
  { icon: Music, drift: -6, lean: -12, size: 11 },
  { icon: Music2, drift: 9, lean: 14, size: 9 },
  { icon: Music, drift: 2, lean: 6, size: 12 },
  { icon: Music2, drift: -9, lean: -10, size: 10 },
  { icon: Music, drift: 8, lean: 12, size: 10 },
  { icon: Music2, drift: -3, lean: -6, size: 11 }
];

type Place = { left: number; top: number };

/** Where a note comes off `icon`: none while it is `inert`, as a sidebar is while it is hidden or has made way. */
function placeOn(icon: Element | null): Place | null {
  if (!icon || icon.closest("[inert]")) return null;
  const { left, width, top } = icon.getBoundingClientRect();
  return { left: left + width / 2, top };
}

/**
 * An icon, `children`, that notes come off while `playing`. While they are
 * `hidden`, as when something is where they float, those in the air stop there
 * unseen, and go on from there as soon as they are not.
 */
export function Notes({
  playing,
  hidden = false,
  children
}: {
  playing: boolean;
  hidden?: boolean;
  children: ReactNode;
}) {
  const icon = useRef<HTMLSpanElement>(null);
  // From as it starts to play until the last in the air has gone.
  const [streaming, setStreaming] = useState(false);
  const landed = useRef(new Set<number>());
  useEffect(() => {
    if (!playing) return;
    landed.current.clear();
    setStreaming(true);
  }, [playing]);
  const land = (at: number) => {
    if (landed.current.add(at).size === COUNT) setStreaming(false);
  };
  return (
    <>
      <span ref={icon} className="grid">
        {children}
      </span>
      {streaming &&
        createPortal(
          Array.from({ length: COUNT }, (_, at) => (
            <Note
              key={at}
              at={at}
              hidden={hidden}
              next={() => (playing ? placeOn(icon.current) : null)}
              onRound={() => !playing && land(at)}
            />
          )),
          document.body
        )}
    </>
  );
}

/** One of the notes, `at` a place in the beat: each time round, it takes its `next` place and another shape. */
function Note({
  at,
  hidden,
  next,
  onRound
}: {
  at: number;
  hidden: boolean;
  /** Where it comes from this time, or null to sit it out. */
  next: () => Place | null;
  onRound: () => void;
}) {
  const [round, setRound] = useState<{ count: number; place: Place | null }>({ count: 0, place: null });
  const begin = (event: AnimationEvent) => {
    // It has a second animation, in step with the first.
    if (event.animationName === "note-sway") return;
    setRound(({ count }) => ({ count: count + 1, place: next() }));
    onRound();
  };
  const { icon, drift, lean, size } = SHAPES[(round.count * COUNT + at) % SHAPES.length];
  const style = {
    ...round.place,
    "--note-drift": `${drift}px`,
    "--note-lean": `${lean}deg`,
    animationDuration: `${COUNT * BEAT}ms`,
    animationDelay: `${FIRST + at * BEAT}ms`
  } as CSSProperties;
  return (
    <span
      aria-hidden
      data-hidden={hidden || undefined}
      style={style}
      onAnimationStart={begin}
      onAnimationIteration={begin}
      className={`note pointer-events-none fixed text-(--glyph) ${round.place ? "" : "invisible"}`}
    >
      <Glyph icon={icon} size={size} weight="medium" />
    </span>
  );
}
