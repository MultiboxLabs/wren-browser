// A switch, as the system's settings have: a pill with a white knob at one
// end, filled while on. A click flips it; or the knob is dragged, and where
// it is let go, nearer one end or the other, is what it becomes. While it is
// dragged, the knob does not follow the pointer: it eases to the end the
// pointer is nearer, as the system's does, and back if the pointer goes back.
// Its size, its knob's and how far the knob sits in from the track's ends
// are the platform's (--switch-*, in switch.css): on macOS, the knob is a
// pill too; on Windows, a small circle that grows under the pointer. Its
// fill is the space's colour, set apart from the window's: lighter in dark,
// darker in light. What eases, in the system's time and curve, is the knob's place and how much of the fill
// shows (and, in a space with no colour, how much of the dark knob does),
// never a colour: a colour that eased would also ease from light to
// dark as the space's scheme changes, where all else changes at once.

import { Switch as Radix } from "radix-ui";
import { useRef, useState } from "react";
import { cn } from "@/utils/cn";

// How far the pointer moves, in points, before a press is a drag.
const DRAG_AFTER = 3;

export function Switch({
  checked,
  disabled,
  onCheckedChange,
  label,
  labelledBy,
  describedBy
}: {
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
  /** Its name, where no label beside it says it. */
  label?: string;
  /** The element that names it, and the one that says what it does, by their IDs: a row's. */
  labelledBy?: string;
  describedBy?: string;
}) {
  const knob = useRef<HTMLSpanElement>(null);
  // Where the press began, and how far the knob can go; then, once the
  // pointer moves far enough, the end the drag is nearer: on or off.
  const press = useRef<{ x: number; travel: number; dragged: boolean } | null>(null);
  const [dragged, setDragged] = useState<boolean | null>(null);
  const on = dragged ?? checked;
  // Let go after a drag, the click that follows is not a flip of its own.
  const skipClick = useRef(false);

  // Whether the knob, dragged to x, is nearer the end that is on.
  const nearerOn = (x: number) => {
    const { x: from, travel } = press.current!;
    return (checked ? travel : 0) + x - from > travel / 2;
  };

  return (
    <Radix.Root
      checked={checked}
      disabled={disabled}
      onCheckedChange={onCheckedChange}
      aria-label={label}
      aria-labelledby={labelledBy}
      aria-describedby={describedBy}
      onPointerDown={(event) => {
        if (disabled || event.button !== 0 || !knob.current) return;
        const track = event.currentTarget;
        track.setPointerCapture(event.pointerId);
        // The knob's inset from the track's ends (--switch-inset).
        const inset = parseFloat(getComputedStyle(track).getPropertyValue("--switch-inset")) || 0;
        press.current = {
          x: event.clientX,
          travel: track.clientWidth - knob.current.offsetWidth - 2 * inset,
          dragged: false
        };
      }}
      onPointerMove={(event) => {
        const pressed = press.current;
        if (!pressed) return;
        if (!pressed.dragged && Math.abs(event.clientX - pressed.x) < DRAG_AFTER) return;
        pressed.dragged = true;
        setDragged(nearerOn(event.clientX));
      }}
      onPointerUp={(event) => {
        const pressed = press.current;
        if (pressed?.dragged) {
          skipClick.current = true;
          const next = nearerOn(event.clientX);
          if (!disabled && next !== checked) onCheckedChange(next);
        }
        press.current = null;
        setDragged(null);
      }}
      onPointerCancel={() => {
        press.current = null;
        setDragged(null);
      }}
      onClick={(event) => {
        // Radix leaves a click whose default is prevented alone.
        if (skipClick.current) event.preventDefault();
        skipClick.current = false;
      }}
      className="group/switch no-drag relative inline-flex h-(--switch-height) w-(--switch-width) shrink-0 items-center rounded-full bg-(--switch-off) shadow-[inset_0_0_0_0.5px_var(--separator)] disabled:opacity-50"
    >
      <span
        className={cn(
          "absolute inset-0 rounded-[inherit] bg-(--switch-on) transition-opacity duration-slow ease-[cubic-bezier(0.4,0,0.2,1)]",
          on ? "opacity-100" : "opacity-0"
        )}
      />
      <Radix.Thumb
        ref={knob}
        className={cn(
          "relative block h-(--switch-knob-height) w-(--switch-knob-width) rounded-full bg-(--switch-knob) shadow-[0_0_0_0.5px_rgb(0_0_0/0.08),0_1px_2px_rgb(0_0_0/0.2)] transition-transform duration-slow ease-[cubic-bezier(0.4,0,0.2,1)]",
          on
            ? "translate-x-[calc(var(--switch-width)_-_var(--switch-knob-width)_-_var(--switch-inset))]"
            : "translate-x-(--switch-inset)"
        )}
      >
        <span
          className={cn(
            "absolute inset-0 rounded-[inherit] bg-(--switch-knob-on) transition-opacity duration-slow ease-[cubic-bezier(0.4,0,0.2,1)]",
            on ? "opacity-100" : "opacity-0"
          )}
        />
      </Radix.Thumb>
    </Radix.Root>
  );
}
