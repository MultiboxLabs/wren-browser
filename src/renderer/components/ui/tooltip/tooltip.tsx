// Hover labels, as a native tooltip: they appear after a pause, in the
// system's neutral colours, light or dark as the system is (not the space),
// below what they label, or beside it. A page has one tooltip
// (tooltip-surface.tsx), which moves from one thing to the next as the
// pointer does; a store (tooltip-store.ts) says when it shows, and for what.

import { Slot } from "radix-ui";
import { createContext, type ReactNode, useContext, useEffect, useId, useState, useSyncExternalStore } from "react";
import { createTooltipStore, type TooltipSide, type TooltipStore } from "./tooltip-store";
import { TooltipSurface } from "./tooltip-surface";

export type { TooltipSide } from "./tooltip-store";

// What can't be used now says nothing, as a disabled control's tooltip
// would only name what it can't do.
const usable = (element: HTMLElement) => !element.matches(":disabled, [aria-disabled='true']");

const TooltipContext = createContext<{ store: TooltipStore; id: string } | null>(null);

const useTooltips = () => {
  const tooltips = useContext(TooltipContext);
  if (!tooltips) throw new Error("A Tooltip needs a TooltipProvider round it.");
  return tooltips;
};

/**
 * A page's tooltip, for the Tooltips in `children`. Escape puts it away, as
 * a press does.
 */
export function TooltipProvider({ children }: { children: ReactNode }) {
  const [store] = useState(createTooltipStore);
  const id = useId();
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") store.dismiss();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      store.stop();
    };
  }, [store]);
  return (
    <TooltipContext value={{ store, id }}>
      {children}
      <TooltipSurface store={store} id={id} />
    </TooltipContext>
  );
}

/**
 * Labels `children`, which must take its events (a DOM element). No label,
 * no tooltip, and none while `children` is disabled. It shows as the pointer
 * rests on `children` or the keyboard moves focus to it, and goes as either
 * leaves, or on a press.
 */
export function Tooltip({
  label,
  side = "bottom",
  children
}: {
  label?: string;
  side?: TooltipSide;
  children: ReactNode;
}) {
  const tooltips = useTooltips();
  const { store } = tooltips;
  const id = useId();
  const showing = useSyncExternalStore(store.subscribe, () => store.isShowing(id));
  useEffect(() => store.relabel(id, label, side), [store, id, label, side]);
  useEffect(() => () => store.leave(id), [store, id]);
  if (!label) return children;
  const target = (element: HTMLElement) => ({ id, element, label, side });
  return (
    <Slot.Root
      aria-describedby={showing ? tooltips.id : undefined}
      onPointerEnter={(event) => {
        if (event.pointerType !== "touch" && usable(event.currentTarget)) store.enter(target(event.currentTarget));
      }}
      onPointerLeave={() => store.leave(id)}
      onPointerDown={store.dismiss}
      onFocus={(event) => {
        if (event.currentTarget.matches(":focus-visible") && usable(event.currentTarget)) {
          store.focus(target(event.currentTarget));
        }
      }}
      onBlur={() => store.leave(id)}
    >
      {children}
    </Slot.Root>
  );
}
