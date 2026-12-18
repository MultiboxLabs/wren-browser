// What the page records for analytics: the events only it knows of. The app
// counts them with the rest, and sends the counts if the user shares usage
// data.

import type { AnalyticsLibrarySection, AnalyticsPageEvent } from "./types.generated";

/** A section of the Library. */
export type LibrarySection = AnalyticsLibrarySection;

export type PageEvent = AnalyticsPageEvent;

export const analytics = {
  record: (event: PageEvent) => wren.invoke<null>("analytics.record", event)
};
