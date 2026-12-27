// What a page does with a call to the app that failed: it logs it, so the
// failure shows in the page's console (and the terminal, in Dev), where an
// empty catch would hide it.

/** Logs a failed call to the app. Pass it to `.catch`, or to `.then` as its second handler. */
export function logFailure(error: unknown) {
  console.error("A call to Wren failed:", error);
}

/**
 * `logFailure` for a call site that also does something about the failure, as
 * by undoing what it showed. What `then` returns stands in for the answer.
 */
export const logFailureThen =
  <T>(then: () => T) =>
  (error: unknown): T => {
    logFailure(error);
    return then();
  };
