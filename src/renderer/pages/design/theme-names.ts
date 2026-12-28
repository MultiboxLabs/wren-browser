// The names of the theme that wren://design shows, as the classes that draw
// them, whole, since Tailwind makes only the classes it finds written. They
// are the ones every page shares, from index.css and components/ui/, not a
// feature's own. theme-names.test.ts fails when the CSS has one that is not
// here.

export const COLOURS = [
  "bg-fg",
  "bg-fg-2",
  "bg-fg-3",
  "bg-fg-4",
  "bg-fill",
  "bg-hover",
  "bg-pressed",
  "bg-selected",
  "bg-separator",
  "bg-accent",
  "bg-danger",
  "bg-prominent",
  "bg-bright-fg",
  "bg-solid",
  "bg-solid-fg",
  "bg-raised",
  "bg-raised-hover",
  "bg-raised-pressed",
  "bg-field",
  "bg-overlay",
  "bg-overlay-fg",
  "bg-overlay-pressed",
  "bg-inverse",
  "bg-on-inverse",
  "bg-badge",
  "bg-menu-fg",
  "bg-menu-highlight",
  "bg-menu-highlight-fg"
];

export const TYPE = [
  "text-page-title",
  "text-page-heading",
  "text-dialog-title",
  "text-page-body",
  "text-page-detail",
  "text-ui",
  "text-menu-item",
  "text-subtitle",
  "text-tooltip",
  "text-caption",
  "text-mini"
];

export const CORNERS = [
  "rounded-favicon",
  "rounded-mark",
  "rounded-menu-item",
  "rounded-control",
  "rounded-tooltip",
  "rounded-tile",
  "rounded-row",
  "rounded-tab",
  "rounded-field",
  "rounded-card",
  "rounded-panel",
  "rounded-mini-wren-field",
  "rounded-mini-wren-bar",
  "rounded-surface-control",
  "rounded-surface-small",
  "rounded-surface",
  "rounded-surface-large"
];

export const SHADOWS = ["shadow-raised", "shadow-field", "shadow-overlay"];

export const DURATIONS = ["duration-quick", "duration-fade", "duration-move", "duration-slow"];

/** A class's name in the theme: `text-ui`'s is `ui`. */
export const nameOf = (className: string) => className.slice(className.indexOf("-") + 1);
