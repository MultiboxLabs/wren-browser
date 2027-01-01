// What a peek has beside its page (src/main/features/peeks/): a clear layer over the
// tabs behind it, which closes it when clicked, and its three buttons, in a
// column to the right of its card, which close it, make it a tab of the
// list, or set it down in a split beside the page behind it. They are glass
// where this Mac draws glass, and overlay buttons elsewhere. tab-view.tsx
// lays out the peek's page as a card inset in the box of the tab behind it
// (`PEEK_FRAME`), and darkens the tabs behind. A peek that returns to where it
// left from, as after a login, grows by itself and takes that tab's place.
// motion.ts moves it all as the peek comes and goes, drawing the card in a
// canvas on its way.

import { Columns2, Maximize2, X } from "lucide-react";
import { type RefObject, useEffect, useEffectEvent, useLayoutEffect, useRef, useState } from "react";
import { strings } from "@/strings";
import { PEEK_BUTTONS } from "./places";
import { closePeek, enterPeek, expandPeek, type PeekParts, stop } from "./motion";
import { Button } from "@/components/ui/button/button";
import type { Icon } from "@/components/ui/glyph";
import { hasApp, type Peek, peeks } from "@/ipc";
import { useClosePicture } from "@/features/tab-view/close-picture";
import { slotsBehind } from "@/features/tab-view/slot-dom";
import { cn } from "@/utils/cn";
import { drawsGlass } from "@/utils/glass";
import { logFailure, logFailureThen } from "@/utils/log";

// The peeks this page has brought in. One shown again, as its tab is
// selected again, is there at once, as a tab switched to is.
const entered = new Set<number>();

/**
 * The clear layer over the tabs behind `peek`, under the peek's card, and
 * the peek's buttons, beside it. `card` is the card's element, the peek's
 * slot in tab-slot.tsx, and `canvas` what it is drawn in on its way, which
 * tab-view.tsx keeps once the peek has gone, so it draws the peek going
 * after it has closed. However the peek closes, its <wren-view> gives a
 * picture of its last frame, and the card goes back by it; `onPictured` is
 * then told, as the peek is no longer kept for it (closing.ts). A peek that
 * is `closed` is kept only for its picture, and the tabs behind take clicks
 * at once. Split is left out while the tab behind is in a split already
 * (`canSplit`), as a split has no third side.
 */
export function PeekCover({
  peek,
  closed,
  canSplit,
  join,
  card,
  canvas,
  onPictured
}: {
  peek: Peek;
  closed: boolean;
  canSplit: boolean;
  /** The edges of the box that meet another card, whose corners on the tab the peek becomes as it expands are square (card.css). */
  join?: string;
  card: RefObject<HTMLDivElement | null>;
  canvas: RefObject<HTMLCanvasElement | null>;
  onPictured: (tab: number) => void;
}) {
  const buttons = useRef<HTMLDivElement>(null);
  const [expanding, setExpanding] = useState(false);
  // Its picture has come, which may be before the app says its tab has closed.
  const [pictured, setPictured] = useState(false);
  // It is on its way out, growing into a tab or closed, and its layer and
  // buttons do nothing more: a click on the tabs behind as it grows doesn't
  // close the tab it becomes.
  const leaving = expanding || closed || pictured;
  // Whether it comes in now, decided once: React may run the effect below
  // twice as it mounts, stopping the first entrance between, and the second
  // must play it again.
  const [entering] = useState(() => !entered.has(peek.tab));

  // The parts that move, once they are all drawn.
  const parts = (): PeekParts | null => {
    if (!card.current || !canvas.current || !buttons.current) return null;
    return {
      card: card.current,
      canvas: canvas.current,
      buttons: [...buttons.current.children] as HTMLElement[],
      glass: drawsGlass,
      behind: slotsBehind(card.current, peek.tab)
    };
  };

  useLayoutEffect(() => {
    const drawn = parts();
    entered.add(peek.tab);
    if (drawn && entering) void enterPeek(drawn, peek.from);
  }, []);
  // Whatever is still moving, or held, such as the frame of a card that
  // grew to fill the box, ends once the peek is no longer shown; but not the
  // card going back, which the canvas goes on drawing. A passive effect's
  // cleanup, as it runs once React has laid the slot out as what the peek
  // became: a layout effect's runs before, and would put the card and its
  // page back at the peek's place and size for that moment, which Chromium
  // could lay the page out at.
  useEffect(() => {
    const drawn = parts();
    return () => {
      if (drawn) stop(drawn, { keepClosing: true });
    };
  }, []);

  // Its tab has closed, however it closed: the card goes back by the
  // picture of its last frame, which its <wren-view> held till then.
  useClosePicture(card, (picture) => {
    setPictured(true);
    const drawn = parts();
    if (drawn) void closePeek(drawn, peek.from, picture);
    else picture?.close();
    onPictured(peek.tab);
  });

  // Its page may ask first, as a "Leave site?" can, and the peek stays.
  const close = () => {
    if (!leaving) void peeks.close(peek.tab).catch(logFailure);
  };
  // It grows to fill the box, and then `become` has the app make it the tab
  // it fills the box as.
  const grow = (become: (tab: number) => Promise<unknown>) => {
    const drawn = parts();
    if (leaving || !drawn) return;
    setExpanding(true);
    void expandPeek(drawn, join)
      .then(() => become(peek.tab).catch(logFailureThen(() => setExpanding(false))))
      .catch(logFailure);
  };
  const expand = () => grow(peeks.expand);
  // Back where it left the page behind from, as after a login, it takes that
  // page's place. It grows only once its new page has drawn, which would show
  // the window's colour in its place otherwise.
  const takePlace = useEffectEvent(() => grow(peeks.takePlace));
  const { returned } = peek;
  useEffect(() => {
    if (!returned) return;
    let gone = false;
    const view = card.current?.querySelector("wren-view");
    void Promise.resolve(view?.whenDrawn()).then(() => {
      if (!gone) takePlace();
    });
    return () => {
      gone = true;
    };
  }, [returned, card]);
  // The app could not make it a tab: its card goes back to a peek's place,
  // and its buttons come back. One that has closed meanwhile is still on its
  // way out, and goes by its picture.
  const left = useRef(false);
  useLayoutEffect(() => {
    if (left.current && !leaving) {
      const drawn = parts();
      if (drawn) stop(drawn);
    }
    left.current = leaving;
  }, [leaving]);
  // The main menu's Open as Tab takes it as its button does.
  const expandAsked = useEffectEvent((tab: number) => {
    if (tab === peek.tab) expand();
  });
  useEffect(() => (hasApp ? peeks.onExpandAsked(expandAsked) : undefined), []);
  const split = () => {
    if (!leaving) void peeks.split(peek.tab).catch(logFailure);
  };

  return (
    <>
      <div
        aria-hidden
        className={cn("no-drag absolute inset-0 z-1", closed && "pointer-events-none")}
        onClick={close}
      />
      <div
        ref={buttons}
        style={PEEK_BUTTONS}
        // Glass over the window is light or dark as the system is.
        data-scheme={drawsGlass ? "system" : undefined}
        className={cn("no-drag absolute z-3 flex flex-col gap-2", leaving && "pointer-events-none")}
      >
        <PeekButton icon={X} label={strings.miniWren.peek.close} onClick={close} />
        <PeekButton icon={Maximize2} label={strings.miniWren.peek.openAsTab} onClick={expand} />
        {canSplit && <PeekButton icon={Columns2} label={strings.miniWren.peek.openInSplitView} onClick={split} />}
      </div>
    </>
  );
}

function PeekButton({ icon, label, onClick }: { icon: Icon; label: string; onClick: () => void }) {
  return (
    <span className="grid">
      <Button
        variant="overlay"
        icon={icon}
        iconSize={16}
        label={label}
        tooltipSide="right"
        onClick={onClick}
        className="size-9 rounded-full"
      />
    </span>
  );
}
