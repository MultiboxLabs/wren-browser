// A search in a pane's title bar (frame.tsx's `PaneToolbar`): a glass
// circle with a magnifying glass, drawn and pressed as the navigation group
// is (ui/button-group.tsx) and as tall (36px), which opens leftwards into
// a search field when pressed, as the platform's toolbar searches do. Once
// it is empty, it closes again as the keyboard goes elsewhere, such as on a
// click in the title bar beside it, or on Esc. While it holds a search, a
// clear button takes the place of the control at its end
// (`HeaderSearchButton`, both). The field itself is the caller's: an input
// that takes the keyboard as it shows (`autoFocus`), or anything else.

import { CircleX, Search } from "lucide-react";
import { type FocusEvent, type KeyboardEvent, type ReactNode, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { glassGroup, InGlassGroup } from "@/components/ui/button-group";
import { Glyph, type Icon } from "@/components/ui/glyph";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

export function HeaderSearch({
  label,
  active,
  onClear,
  accessory,
  children
}: {
  /** What it searches, as its button's tooltip and VoiceOver name it: "Search Shortcuts". */
  label: string;
  /** It holds a search, so it stays open as the keyboard goes elsewhere. */
  active: boolean;
  /** Empties the search, from the clear button that shows while it is `active`. Without it, the accessory stays. */
  onClear?: () => void;
  /** A control at the field's end, such as a filter (`HeaderSearchButton`). */
  accessory?: ReactNode;
  /** The field, shown while it is open. */
  children: ReactNode;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  // Closed by Esc, the keyboard stays on it, back on its button.
  const [refocus, setRefocus] = useState(false);
  const close = (keepFocus: boolean) => {
    setRefocus(keepFocus);
    setOpen(false);
  };
  const onBlur = (event: FocusEvent<HTMLDivElement>) => {
    if (!active && !event.currentTarget.contains(event.relatedTarget)) close(false);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    // What the field does with Esc first, such as emptying itself.
    if (event.key === "Escape" && !event.defaultPrevented && !active) close(true);
  };
  // The keyboard goes back to the field, as the button it was on goes.
  const clear = () => {
    onClear?.();
    ref.current?.querySelector("input")?.focus();
  };
  return (
    <div
      ref={ref}
      onBlur={onBlur}
      onKeyDown={onKeyDown}
      className={cn(
        // Its width, not a scale: Wren Runtime draws no glass under a scale.
        // It opens leftwards from its trailing edge, which stays put, and
        // closes a little faster.
        "no-drag relative isolate h-9 rounded-full transition-[width] ease-(--ease-out-strong) motion-reduce:transition-none",
        // Closed, it is a `single` glass group (ui/button-group.tsx), whose
        // glass is its button: it lights up whole under the pointer, and
        // grows and whitens as it is pressed. Open, it is a field, ringed
        // while it has the keyboard.
        open ? "settings-search w-56 duration-220" : [glassGroup({ single: true }), "w-9 duration-160"]
      )}
    >
      {/* The glass, drawn as the navigation group draws its own. Closed, the
          group's styles place it, growing it 1px on each side on press. */}
      <span aria-hidden className={cn("glass pointer-events-none absolute -z-1 rounded-full", open && "inset-0")} />
      {/* Square-cornered, so the clip is no mask, which would stop the glass.
          What it holds is placed from its edges, so it all stays inside at
          every width as the search opens and closes. */}
      <div className="button-group-content absolute inset-0 overflow-hidden">
        {/* One magnifier, closed and open: 9px from the leading edge, in the
            middle of the circle, and carried by that edge as it opens. */}
        <Glyph
          icon={Search}
          size={18}
          weight="light"
          className="glyph-1 pointer-events-none absolute top-2.25 left-2.25"
        />
        {open && (
          // The field, past the magnifier and a 6px gap (9 + 18 + 6px),
          // grows as the search opens, and the button at its end stays by
          // the trailing edge. Both fade in.
          <div className="flex size-full items-center pr-1.5 pl-8.25 text-(--settings-label)">
            <div className="flex min-w-0 flex-1 items-center self-stretch transition-opacity duration-150 ease-(--ease-out-strong) starting:opacity-0">
              {children}
              {active && onClear ? (
                <HeaderSearchButton icon={CircleX} label={strings.settings.window.clearSearch} onClick={clear} />
              ) : (
                accessory
              )}
            </div>
          </div>
        )}
      </div>
      {!open && (
        // Its button fills the circle, as a `single` group's does. It is
        // over the clip, so its focus ring, just past the glass, isn't cut
        // off.
        <InGlassGroup value>
          <Button
            shape="none"
            label={label}
            autoFocus={refocus}
            onClick={() => setOpen(true)}
            className="absolute inset-0 rounded-full"
          />
        </InGlassGroup>
      )}
    </div>
  );
}

/**
 * A button at the field's end: an action, such as clearing it; or, given
 * `pressed`, a filter, filled while it is on, as a toolbar's toggle is. The
 * clear button and an accessory are both one, so either sits in one place.
 */
export function HeaderSearchButton({
  icon,
  label,
  pressed,
  onClick
}: {
  icon: Icon;
  label: string;
  pressed?: boolean;
  onClick: () => void;
}) {
  const toggle = pressed !== undefined;
  return (
    <Button
      variant={toggle ? "plain" : "bare"}
      shape="none"
      icon={icon}
      iconSize={15}
      iconTone={pressed ? "full" : undefined}
      label={label}
      pressed={pressed}
      aria-pressed={pressed}
      className="grid size-(--settings-control-height) shrink-0 place-items-center rounded-full"
      // A press keeps the keyboard in the field, as the platform's does.
      onMouseDown={(event) => event.preventDefault()}
      onClick={onClick}
    />
  );
}
