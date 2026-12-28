// The names of the theme that wren://design shows, as the classes that draw
// them, whole, since Tailwind makes only the classes it finds written. They
// are the ones every page shares, from index.css and components/ui/, not a
// feature's own. design.test.ts fails when the CSS has one that is not
// here.

/** A colour: a fill, with the colour of what is written on it if it has one of its own, or a text's. */
export type Colour = { fill: string; text?: string } | { fill?: undefined; text: string };

export const COLOURS: { name: string; use: string; colours: Colour[] }[] = [
  {
    name: "Text",
    use: "The first is tinted by the space. The rest are for icons, headings and what is disabled.",
    colours: [
      { text: "text-fg" },
      { text: "text-fg-2" },
      { text: "text-fg-3" },
      { text: "text-fg-4" },
      { text: "text-accent" },
      { text: "text-danger" }
    ]
  },
  {
    name: "Fills",
    use: "For what lies flat on the window, and answers the pointer.",
    colours: [
      { fill: "bg-fill" },
      { fill: "bg-hover" },
      { fill: "bg-pressed" },
      { fill: "bg-selected" },
      { fill: "bg-separator" }
    ]
  },
  {
    name: "Raised and sunk",
    use: "For a button that stands out of a popover, and a text field.",
    colours: [{ fill: "bg-raised" }, { fill: "bg-raised-hover" }, { fill: "bg-raised-pressed" }, { fill: "bg-field" }]
  },
  {
    name: "Strong",
    use: "For what must be seen first, with the colour written on it.",
    colours: [
      { fill: "bg-prominent" },
      { fill: "bg-white", text: "text-bright-fg" },
      { fill: "bg-solid", text: "text-solid-fg" },
      { fill: "bg-inverse", text: "text-on-inverse" },
      { fill: "bg-badge" }
    ]
  },
  {
    name: "Over a page",
    use: "Light or dark as the system is.",
    colours: [{ fill: "bg-overlay", text: "text-overlay-fg" }, { fill: "bg-overlay-pressed" }]
  },
  {
    name: "Menus",
    use: "The highlight is the system’s accent, or the space’s colour without one.",
    colours: [{ text: "text-menu-fg" }, { fill: "bg-menu-highlight", text: "text-menu-highlight-fg" }]
  }
];

/** The colours of the omnibox, the find bar and the tab switcher, which only a `palette` has. */
export const PALETTE: Colour[] = [
  { text: "text-palette-fg" },
  { text: "text-palette-typed" },
  { text: "text-palette-glyph" },
  { text: "text-palette-placeholder" },
  { text: "text-palette-dim" },
  { text: "text-palette-arrow" },
  { fill: "bg-palette-separator" },
  { fill: "bg-palette-hover" },
  { fill: "bg-palette-tile" },
  { fill: "bg-palette-text-selection" }
];

// From the largest to the smallest.
export const TYPE = [
  { className: "text-page-title", use: "A page’s title" },
  { className: "text-page-heading", use: "A heading on a page" },
  { className: "text-dialog-title", use: "What a dialog asks" },
  { className: "text-page-body", use: "What a page says" },
  { className: "text-page-detail", use: "Under a page’s heading" },
  { className: "text-ui", use: "Almost everything" },
  { className: "text-menu-item", use: "A menu’s items" },
  { className: "text-subtitle", use: "A row’s second line" },
  { className: "text-tooltip", use: "A tooltip" },
  { className: "text-caption", use: "A caption" },
  { className: "text-mini", use: "Inside something small" }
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

/** What each kind of surface (components/ui/surface.css) adds to `surface`, which is the middle size, in glass. */
export const SURFACES = [
  "surface-small",
  "surface-large",
  "surface-shadow-small",
  "surface-tooltip",
  "surface-deep",
  "surface-over-page",
  "surface-solid"
];

export const DURATIONS = [
  { className: "duration-quick", use: "An answer to the pointer" },
  { className: "duration-fade", use: "A fade" },
  { className: "duration-move", use: "Something moving or changing size" },
  { className: "duration-slow", use: "A large or slow change" }
];

export const CURVES = [
  { className: "ease-out-strong", use: "What comes or goes" },
  { className: "ease-leave", use: "A fade away" }
];

/** A class's name in the theme: `text-ui`'s is `ui`. */
export const nameOf = (className: string) => className.slice(className.indexOf("-") + 1);

/** The names in the theme of what a colour is drawn with. White is none of them. */
export const namesOf = ({ fill, text }: Colour) =>
  [fill, text].filter((className) => className !== undefined && className !== "bg-white").map((name) => nameOf(name!));
