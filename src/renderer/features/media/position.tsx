// How far a tab's media has got: a line on its card, which it is sought with,
// between the time and the length.

import { type KeyboardEvent, type PointerEvent, useEffect, useState } from "react";
import { media as calls } from "@/ipc";
import type { HeardMedia } from "@/stores/media";
import { strings } from "@/strings";
import { clamp } from "@/utils/clamp";
import { cn } from "@/utils/cn";
import { logFailureThen } from "@/utils/log";
import { clock, positionAt } from "./time";

// How often it is drawn again as the media plays, in milliseconds: the time
// is in whole seconds.
const EVERY = 500;
// How far an arrow key seeks.
const STEP = 5000;

// In line with the icons at the bar's ends.
const ROW = "mx-1.5 flex h-3.5 items-center gap-2 text-mini leading-none font-medium text-fg-3 tabular-nums";

/** Where the media is, kept up as it plays while it is `shown`; null if that isn't known. */
function usePlayed(media: HeardMedia, shown: boolean) {
  const [now, setNow] = useState(() => performance.now());
  const moves = shown && media.position !== null && media.position.rate !== 0;
  useEffect(() => {
    setNow(performance.now());
    if (!moves) return;
    const timer = setInterval(() => setNow(performance.now()), EVERY);
    return () => clearInterval(timer);
  }, [moves, media.heardAt]);
  return positionAt(media, Math.max(now, media.heardAt));
}

/** Where the media is, or is being sought to, and what seeks it. */
function usePosition(media: HeardMedia, shown: boolean) {
  const played = usePlayed(media, shown);
  const [dragged, setDragged] = useState<number | null>(null);
  // Where it was sought to, until the app says where it is: the line would
  // jump back in between.
  const [sought, setSought] = useState<{ to: number; heardAt: number } | null>(null);
  const waiting = sought?.heardAt === media.heardAt ? sought.to : null;
  const duration = media.position?.duration ?? 0;
  const within = (to: number) => clamp(to, 0, duration);
  return {
    at: dragged ?? waiting ?? played,
    duration,
    seekable: media.position?.seekable ?? false,
    /** A drag has it at `to`; null as the drag ends. It is sought only then, or the page would play a moment of each step. */
    drag: (to: number | null) => setDragged(to === null ? null : within(to)),
    dragging: dragged !== null,
    seek: (to: number) => {
      setSought({ to: within(to), heardAt: media.heardAt });
      calls.seek(media.tab, Math.round(within(to))).catch(logFailureThen(() => setSought(null)));
    }
  };
}

// Digits reach down to the baseline and no further, so centred by their box they
// sit below the line's middle.
const TIME = "-translate-y-[0.5px]";

/** The line, between the time and the length; empty, without them, for a stream with no end. Kept up only while it is `shown`. */
export function PositionLine({ media, shown }: { media: HeardMedia; shown: boolean }) {
  const position = usePosition(media, shown);
  const { at, duration } = position;
  if (at === null || duration === 0) {
    return (
      <div aria-hidden className={ROW}>
        <div className="h-0.5 flex-1 rounded-full bg-fill" />
      </div>
    );
  }
  return (
    <div className={ROW}>
      <span className={TIME}>{clock(at)}</span>
      <SeekBar {...position} at={at} />
      <span className={TIME}>{clock(duration)}</span>
    </div>
  );
}

/** The line itself, filled as far as the media has got: a press, a drag or the arrow keys seek with it. */
function SeekBar({ at, duration, seekable, drag, dragging, seek }: ReturnType<typeof usePosition> & { at: number }) {
  const under = (event: PointerEvent<HTMLElement>) => {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    return ((event.clientX - left) / width) * duration;
  };
  const onKeyDown = (event: KeyboardEvent) => {
    const to = {
      ArrowLeft: at - STEP,
      ArrowDown: at - STEP,
      ArrowRight: at + STEP,
      ArrowUp: at + STEP,
      Home: 0,
      End: duration
    }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    seek(to);
  };
  return (
    <div
      role="slider"
      tabIndex={seekable ? 0 : -1}
      aria-label={strings.media.player.position}
      aria-disabled={!seekable}
      aria-valuemin={0}
      aria-valuemax={Math.round(duration / 1000)}
      aria-valuenow={Math.round(at / 1000)}
      aria-valuetext={strings.media.player.positionOf({ at: clock(at), duration: clock(duration) })}
      // Much taller than the line, to be easy to press: a press that misses it
      // goes to the tab.
      className={cn(
        "group/line relative flex h-full flex-1 before:absolute before:inset-x-0 before:-inset-y-1.5 touch-none items-center rounded-full",
        !seekable && "pointer-events-none"
      )}
      onKeyDown={onKeyDown}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        drag(under(event));
      }}
      onPointerMove={(event) => dragging && drag(under(event))}
      onPointerUp={(event) => dragging && seek(under(event))}
      onLostPointerCapture={() => drag(null)}
    >
      <div
        className={cn(
          "h-0.5 w-full overflow-hidden rounded-full bg-pressed transition-[height] duration-quick ease-out",
          "group-hover/line:h-1 group-focus-visible/line:h-1",
          dragging && "h-1"
        )}
      >
        <div className="h-full rounded-full bg-fg-2" style={{ width: `${(at / duration) * 100}%` }} />
      </div>
    </div>
  );
}
