/** Where the app serves an icon it names by ID (a favicon, an extension's button), on the page's own origin (`PATH`, in main/pages/icons.rs). */
export const iconUrl = (id: string) => `/icons/${id}`;

/** Where the app serves a tab's picture it names by ID (`browser.preview`), on the page's own origin (`PREVIEWS_PATH`, in main/pages/tab_images.rs). */
export const previewUrl = (id: string) => `/previews/${id}`;

/** Where the app serves the artwork of a tab's media it names by ID (`TabMedia.artwork`), as `previewUrl` (`ARTWORK_PATH`). */
export const artworkUrl = (id: string) => `/artwork/${id}`;
