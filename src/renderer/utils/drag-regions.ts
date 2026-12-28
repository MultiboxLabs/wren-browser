// The page's drag regions, by which a press moves the window (`.drag` in
// index.css). A drag of the page's own turns them off for as long as it
// lasts: over one, the window would take the pointer from it. More than one
// thing can hold them off at once, and they come back as the last lets go.

let holders = 0;

/** Turns the drag regions off, until what it returns is called. */
export function holdDragRegions(): () => void {
  holders++;
  document.documentElement.dataset.reordering = "";
  let holding = true;
  return () => {
    if (!holding) return;
    holding = false;
    holders--;
    if (holders === 0) delete document.documentElement.dataset.reordering;
  };
}
