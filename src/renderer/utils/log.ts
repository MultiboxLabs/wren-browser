// What a page does with a call to the app that failed: it logs it, so the
// failure shows in the page's console (and the terminal, in Dev), where an
// empty catch would hide it.

/** Logs a failed call to the app. Pass it to `.catch`. */
export function logFailure(error: unknown) {
  console.error("A call to Wren failed:", error);
}
