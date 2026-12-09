// When a page's one tooltip (tooltip-surface.tsx) shows, and what it labels.
// Each Tooltip (tooltip.tsx) tells the store as the pointer or the keyboard's
// focus comes onto what it labels and goes. The first waits for a pause; once
// one has shown, the next comes at once, and the tooltip moves to it. As the
// pointer leaves, the tooltip waits a moment before it goes, for the pointer
// to cross the gap to the next thing, so that it moves there unbroken.

/** Where a tooltip shows: below what it labels, or to its right. */
export type TooltipSide = "bottom" | "right";

/** What the tooltip labels: a Tooltip's `children`, as `id` names it. */
export type TooltipTarget = { id: string; element: HTMLElement; label: string; side: TooltipSide };

export type TooltipState = {
  /** What it labels, kept as it fades away; null once it has gone. */
  target: TooltipTarget | null;
  /** It shows, or is on its way; false as it fades. */
  open: boolean;
  /** The pointer has left what it labels: it stays where it is, for a moment before it goes. */
  leaving: boolean;
  /** It came at once, as another went, not after the pause. */
  instant: boolean;
};

// How long the pointer rests on something before its tooltip shows, how long
// the tooltip stays after the pointer leaves, and how long after it goes the
// next still comes at once.
const DELAY = 900;
const LEAVE_DELAY = 100;
const SKIP_DELAY = 300;

export type TooltipStore = ReturnType<typeof createTooltipStore>;

export function createTooltipStore() {
  let state: TooltipState = { target: null, open: false, leaving: false, instant: false };
  const listeners = new Set<() => void>();
  // What the pointer rests on, until the pause is over.
  let waiting: TooltipTarget | null = null;
  let waitTimer = 0;
  let leaveTimer = 0;
  // When it last went, for the next to come at once soon after.
  let closedAt = -Infinity;

  const set = (next: TooltipState) => {
    state = next;
    for (const listener of listeners) listener();
  };
  const stopWaiting = () => {
    clearTimeout(waitTimer);
    waiting = null;
  };
  // One shows at once while another shows, or has only just gone.
  const warm = () => state.open || performance.now() - closedAt < SKIP_DELAY;
  const show = (target: TooltipTarget, instant: boolean) => {
    stopWaiting();
    clearTimeout(leaveTimer);
    set({ target, open: true, leaving: false, instant });
  };
  const hide = () => {
    stopWaiting();
    clearTimeout(leaveTimer);
    if (!state.open) return;
    closedAt = performance.now();
    set({ ...state, open: false, leaving: false });
  };

  return {
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    getState: () => state,
    /** Whether the tooltip shows for `id`, for its `aria-describedby`. */
    isShowing: (id: string) => state.open && state.target?.id === id,

    /** The pointer comes onto `target`. */
    enter(target: TooltipTarget) {
      if (warm()) return show(target, true);
      stopWaiting();
      waiting = target;
      waitTimer = window.setTimeout(() => waiting && show(waiting, false), DELAY);
    },
    /** The keyboard's focus comes onto `target`: it shows at once. */
    focus(target: TooltipTarget) {
      show(target, warm());
    },
    /** The pointer or the focus leaves `id`, or it goes from the page. */
    leave(id: string) {
      if (waiting?.id === id) stopWaiting();
      if (!state.open || state.leaving || state.target?.id !== id) return;
      set({ ...state, leaving: true });
      leaveTimer = window.setTimeout(hide, LEAVE_DELAY);
    },
    /** A press, or Escape: it goes, and comes back only as the pointer comes onto something again. */
    dismiss: hide,
    /** `id` has a new label, or none: the tooltip says it, or goes. */
    relabel(id: string, label: string | undefined, side: TooltipSide) {
      if (waiting?.id === id) {
        if (label) waiting = { ...waiting, label, side };
        else stopWaiting();
      }
      const { target } = state;
      if (target?.id !== id || !state.open) return;
      if (!label) return hide();
      if (label !== target.label || side !== target.side) set({ ...state, target: { ...target, label, side } });
    },
    /** It has faded away. */
    gone() {
      if (!state.open) set({ ...state, target: null });
    },
    /** The page's tooltips are gone: nothing is left waiting to show or go. */
    stop() {
      stopWaiting();
      clearTimeout(leaveTimer);
    }
  };
}
