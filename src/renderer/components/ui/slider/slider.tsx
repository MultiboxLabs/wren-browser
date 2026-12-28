// A slider, as the system's settings have: a knob on a track, for a whole
// number in a range. The track is filled up to the knob, and ticks along it
// mark values worth finding again, some with a label under them. A press on
// the track brings the knob there, and the arrow keys, Page Up and Down, Home
// and End move it (Radix's). Its sizes and its look are the platform's
// (slider.css), and on Windows the value shows over the knob as it moves.

import { Slider as Radix } from "radix-ui";
import { type CSSProperties, useRef, useState } from "react";

/** A mark along the track, and what it says under it. */
export type SliderTick = { value: number; label?: string };

export function Slider({
  value,
  min,
  max,
  ticks = [],
  valueText,
  onChange,
  label,
  labelledBy,
  describedBy
}: {
  value: number;
  min: number;
  max: number;
  ticks?: SliderTick[];
  /** A value as it is shown and read out, with its unit. */
  valueText: (value: number) => string;
  /** Called at each step of a drag, not only as it ends. */
  onChange: (value: number) => void;
  /** Its name, where no label beside it says it. */
  label?: string;
  /** The element that names it, and the one that says what it does, by their IDs: a row's. */
  labelledBy?: string;
  describedBy?: string;
}) {
  // While it is dragged, the knob is where the pointer has it: `value` may
  // come back from the app a step behind, and would pull the knob back.
  const pressed = useRef(false);
  const [dragged, setDragged] = useState<number | null>(null);
  const shown = dragged ?? value;
  // Places what marks a value, by how far along the knob's run it is (slider.css).
  const at = (value: number) => ({ "--slider-at": (value - min) / (max - min) }) as CSSProperties;
  const labelledTicks = ticks.filter((tick) => tick.label !== undefined);
  return (
    <div className="slider no-drag">
      <Radix.Root
        min={min}
        max={max}
        value={[shown]}
        // The knob stays under the pointer where it was grabbed. Radix's default
        // spreads the range over the whole track, and the knob falls behind.
        thumbAlignment="edge"
        onValueChange={([next]) => {
          if (pressed.current) setDragged(next);
          onChange(next);
        }}
        onPointerDown={() => {
          pressed.current = true;
        }}
        // However the press ends, let go or cancelled.
        onLostPointerCapture={() => {
          pressed.current = false;
          setDragged(null);
        }}
        className="slider-control"
      >
        <Radix.Track className="slider-track">
          <span className="slider-fill" style={at(shown)} />
        </Radix.Track>
        {ticks.map((tick) => (
          <span key={tick.value} aria-hidden className="slider-tick" style={at(tick.value)} />
        ))}
        <Radix.Thumb
          className="slider-knob"
          aria-label={label}
          aria-labelledby={labelledBy}
          aria-describedby={describedBy}
          aria-valuetext={valueText(shown)}
        >
          <span aria-hidden className="slider-value">
            {valueText(shown)}
          </span>
        </Radix.Thumb>
      </Radix.Root>
      {labelledTicks.length > 0 && (
        <div aria-hidden className="slider-labels">
          {labelledTicks.map((tick) => (
            <span key={tick.value} style={at(tick.value)}>
              {tick.label}
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
