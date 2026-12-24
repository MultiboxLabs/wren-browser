// The picker for a space's theme: the colour pad, with the appearances over
// its top, then the presets, then intensity at the bottom left and noise at
// the bottom right. It is drawn with the theme it edits, so it previews it,
// and its controls are light or dark as that theme is (palette.ts). Where
// what is behind it shows the theme already, as onboarding's window does,
// it is drawn bare, with no box of its own, which would show it twice.
//
// `value` is where it starts: the picker keeps what it is editing, and tells
// `onChange` of each change (a drag's too, as it goes). Undo and redo are
// ⌘Z / ⇧⌘Z on macOS and Ctrl+Z / Ctrl+Shift+Z or Ctrl+Y elsewhere, a gesture
// being one step.

import { type ReactNode, useEffect, useRef, useState } from "react";
import { ThemeSwatch } from "@/components/space/theme-swatch";
import type { SpaceTheme } from "@/ipc";
import { cn } from "@/utils/cn";
import { isMac } from "@/utils/platform";
import { modifiersOf } from "@/utils/shortcut";
import { contentScheme } from "@/utils/theme/theme";
import { type Doc, editorFor } from "@/utils/theme/theme-pad";
import { pageOf } from "@/utils/theme/theme-presets";
import { ColorPad } from "./color-pad";
import { IntensitySlider } from "./intensity-slider";
import { NoiseDial } from "./noise-dial";
import { pickerPalette } from "./palette";
import { PresetRow } from "./preset-row";

export function ThemePicker({
  value,
  onChange,
  bare = false,
  answers,
  className
}: {
  value: SpaceTheme;
  onChange: (theme: SpaceTheme) => void;
  /** Its controls alone, on what shows the theme already. */
  bare?: boolean;
  /** Under its controls, on the theme too: the buttons that keep the theme or leave it (answers.tsx). */
  answers?: ReactNode;
  /** For its box: its corners, and the most height it takes, past which its controls scroll. */
  className?: string;
}) {
  const [doc, setDoc] = useState<Doc>(() => ({ theme: value, editor: editorFor(value) }));
  const [page, setPage] = useState(() => pageOf(value));
  // The undo history; `gesture` is whether one is still under way.
  const past = useRef<Doc[]>([]);
  const future = useRef<Doc[]>([]);
  const gesture = useRef(false);

  const edit = (next: Doc, ongoing = false) => {
    if (!gesture.current) {
      past.current.push(doc);
      future.current = [];
    }
    gesture.current = ongoing;
    setDoc(next);
    onChange(next.theme);
  };
  const end = () => {
    gesture.current = false;
  };
  const travel = (from: Doc[], to: Doc[]) => {
    const next = from.pop();
    if (!next) return;
    to.push(doc);
    gesture.current = false;
    setDoc(next);
    onChange(next.theme);
  };

  // The latest of these, for the listener, which is not remade as they change.
  const latest = useRef(travel);
  latest.current = travel;
  useEffect(() => {
    const undo = (event: KeyboardEvent) => {
      const mac = isMac();
      const { primary, alt, shift, control } = modifiersOf(event, mac);
      if (!primary || alt || control) return;
      const key = event.key.toLowerCase();
      const redo = (key === "z" && shift) || (!mac && key === "y" && !shift);
      const isUndo = key === "z" && !shift;
      if (!isUndo && !redo) return;
      // Text being typed in the dialog has its own undo.
      if ((event.target as HTMLElement).closest("input, textarea")) return;
      event.preventDefault();
      if (redo) latest.current(future.current, past.current);
      else latest.current(past.current, future.current);
    };
    addEventListener("keydown", undo);
    return () => removeEventListener("keydown", undo);
  }, []);

  const palette = pickerPalette(contentScheme(doc.theme));
  const controls = (
    <div className={cn("flex flex-col items-center gap-4", !bare && "p-2", answers && "pb-0")} style={palette}>
      <ColorPad doc={doc} edit={edit} end={end} />
      <PresetRow doc={doc} edit={edit} page={page} onPage={setPage} />
      <div className="flex items-center gap-4 px-2 pb-1">
        <IntensitySlider doc={doc} edit={edit} end={end} />
        <NoiseDial doc={doc} edit={edit} end={end} />
      </div>
    </div>
  );
  if (bare) return controls;
  return (
    <ThemeSwatch
      as="div"
      theme={doc.theme}
      className={cn("rounded-[16px] backdrop-blur-2xl", className)}
      contentClassName="flex max-h-[inherit] w-full flex-col"
    >
      <div className="picker-scroll min-h-0 overflow-y-auto scrollbar-none">{controls}</div>
      {answers && <div style={palette}>{answers}</div>}
    </ThemeSwatch>
  );
}
