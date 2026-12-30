// The website's screenshots, which `bun run shots` takes (scripts/shots.ts).
// To add one, add an entry to `SHOTS`: what its window holds, and the state
// to open in it (states.ts), if it shows more than its page. Keep this file
// free of DOM, React and IPC imports, as the script reads it too.

/** A page a shot shows. */
export type Site = {
  url: string;
  /** What its pin is named, in place of the page's title. */
  name?: string;
  /** How far down the page is scrolled, in CSS pixels. */
  scroll?: number;
  /** What the site's own buttons say that turn its cookies down or close what it puts over its page, in any case, and pressed whenever they come. */
  dismiss?: string[];
};

export type PinSeed = Site | { folder: string; open: boolean; items: PinSeed[] };

export type SpaceSeed = {
  name: string;
  /** `lucide:` and an icon's name, or an emoji. */
  icon: string;
  /** Its colour, as #rrggbb: one of its own for each space. */
  colour: string;
  /** The profile it is in, made if there is none of the name; Personal by default. */
  profile?: string;
  favourites?: Site[];
  pins?: PinSeed[];
  /** Its open tabs, from the top. */
  tabs?: Site[];
};

/** A crop inside a shot's window, in points. */
export type Crop = [x: number, y: number, width: number, height: number];

export type Shot = {
  name: string;
  /** The window's size, in points. Its picture has twice as many pixels each way, as a Retina display does. */
  window: [width: number, height: number];
  /** Optional crop inside the window, in points. */
  crop?: Crop;
  /** In the sidebar's order. The one with the page in front is shown. */
  spaces: SpaceSeed[];
  /** The page in front, a pin's or a tab's, by its address. */
  front: string;
  /** What is open over the page or beside it, if anything (states.ts). */
  state?: ShotState;
};

export type ShotState =
  /** The Library, at its profiles. */
  | { kind: "profiles" }
  /** The search of a folded folder of pins, by its name. */
  | { kind: "folderSearch"; folder: string }
  /** The page in front, and another tab's to its right. */
  | { kind: "split"; beside: string }
  /** A new space of a name, with the theme picker open on one of its presets. */
  | { kind: "newSpace"; name: string; preset: string }
  /** The tab switcher, over the five tabs used last. */
  | { kind: "tabSwitcher" }
  /** The Command Bar, with something typed. */
  | { kind: "commandBar"; text: string }
  /** A Peek Tab over the page in front. */
  | { kind: "peek"; site: Site }
  /**
   * Media playing in background tabs (`play`), shown in the sidebar's media
   * player and optionally paired with a split view (`beside`).
   */
  | { kind: "media"; play: string[]; beside?: string; fan?: boolean }
  /**
   * The Settings window over this one, with Archive Tabs After's menu open.
   * At 520 points high its list of panes ends at About, above the Debug pane
   * only a Dev build has.
   */
  | { kind: "archiveSetting"; size: [width: number, height: number] };

/** The heroes' windows. */
const HERO: Shot["window"] = [1600, 1000];
/** The features', a laptop's window: closer in than the heroes', as they are shown smaller. */
const FEATURE: Shot["window"] = [1440, 787];

const bread: Site = {
  url: "https://www.kingarthurbaking.com/recipes/rustic-sourdough-bread-recipe",
  name: "Sourdough Bread",
  scroll: 46,
  dismiss: ["Deny", "Reject All", "Reject Non-Essential", "Close Window", "Decline Offer"]
};
const lisbon: Site = { url: "https://en.wikivoyage.org/wiki/Lisbon", name: "Lisbon Travel", scroll: 200 };
const bandcamp: Site = { url: "https://bandcamp.com/", name: "Bandcamp" };
const weather: Site = { url: "https://www.yr.no/en", name: "Weather" };
const linear: Site = { url: "https://linear.app/docs", name: "Linear Docs" };
const googleFonts: Site = { url: "https://fonts.google.com/", name: "Google Fonts", dismiss: ["Dismiss"] };
const earth: Site = { url: "https://science.nasa.gov/earth/", name: "NASA Earth" };
/** Scrolled past the notices over it, at half a window's width. */
const yosemite: Site = { url: "https://en.wikivoyage.org/wiki/Yosemite_National_Park", scroll: 450 };
const cookbooks: Site = { url: "https://www.101cookbooks.com/", name: "101 Cookbooks" };
const smitten: Site = { url: "https://smittenkitchen.com/", name: "Smitten Kitchen" };
const minimalist: Site = { url: "https://minimalistbaker.com/", name: "Minimalist Baker" };
const typewolf: Site = { url: "https://www.typewolf.com/", name: "Typewolf" };
const yosemiteMap: Site = { url: "https://www.openstreetmap.org/#map=11/37.7400/-119.5700", dismiss: ["Close"] };
const lisbonMap: Site = { url: "https://www.openstreetmap.org/#map=14/38.7130/-9.1400", dismiss: ["Close"] };

const everyday: Site[] = [
  { url: "https://www.wikipedia.org/" },
  { url: "https://www.youtube.com/" },
  { url: "https://www.openstreetmap.org/" }
];

// The heroes' spaces keep the colours the website's sky takes from them
// (src/components/spaces.ts there).
const personal: SpaceSeed = {
  name: "Personal",
  icon: "lucide:house",
  colour: "#7a81ff",
  favourites: everyday,
  pins: [smitten, lisbon, bandcamp, weather]
};
const work: SpaceSeed = {
  name: "Work",
  icon: "lucide:briefcase",
  colour: "#34b394",
  pins: [
    linear,
    { url: "https://github.com/orgs/community/discussions", name: "GitHub Discussions" },
    { url: "https://vite.dev/guide/", name: "Vite Guide" },
    { url: "https://tailwindcss.com/docs/installation/using-vite", name: "Tailwind Docs" }
  ]
};
const studio: SpaceSeed = {
  name: "Studio",
  icon: "lucide:palette",
  colour: "#f0845f",
  pins: [
    googleFonts,
    { url: "https://www.are.na/explore", name: "Are.na" },
    { url: "https://coolors.co/palettes/trending", name: "Coolors" },
    typewolf
  ]
};
/** A space of which only its button in the sidebar shows. */
const empty = ({ name, icon, colour, profile }: SpaceSeed): SpaceSeed => ({ name, icon, colour, profile });

export const SHOTS: Shot[] = [
  { name: "hero-personal", window: HERO, spaces: [personal, empty(work), empty(studio)], front: smitten.url },
  { name: "hero-work", window: HERO, spaces: [empty(personal), work, empty(studio)], front: linear.url },
  { name: "hero-studio", window: HERO, spaces: [empty(personal), empty(work), studio], front: googleFonts.url },
  {
    name: "feature-profiles",
    window: FEATURE,
    spaces: [
      { name: "Home", icon: "lucide:house", colour: "#9b6bf2", pins: [earth] },
      { name: "Travel", icon: "lucide:plane", colour: "#2fa8a0" },
      { ...empty(work), profile: "Work" },
      { ...empty(studio), profile: "Studio" }
    ],
    front: earth.url,
    state: { kind: "profiles" }
  },
  {
    name: "feature-pins",
    window: FEATURE,
    spaces: [
      {
        name: "Recipes",
        icon: "lucide:cake-slice",
        colour: "#f2b134",
        pins: [
          {
            folder: "Baking",
            open: true,
            items: [
              bread,
              { url: "https://www.theperfectloaf.com/beginners-sourdough-bread/", name: "The Perfect Loaf" },
              { folder: "Sweet Things", open: true, items: [smitten] }
            ]
          },
          {
            folder: "Weeknight Dinners",
            open: false,
            items: [
              cookbooks,
              minimalist,
              { url: "https://en.wikibooks.org/wiki/Cookbook:Table_of_Contents", name: "Wikibooks Cookbook" }
            ]
          }
        ]
      }
    ],
    front: bread.url,
    state: { kind: "folderSearch", folder: "Weeknight Dinners" }
  },
  {
    name: "feature-splits",
    window: FEATURE,
    spaces: [
      {
        name: "Road Trip",
        icon: "lucide:car",
        colour: "#2fa8a0",
        pins: [weather, bandcamp],
        tabs: [yosemite, yosemiteMap]
      }
    ],
    front: yosemite.url,
    state: { kind: "split", beside: yosemiteMap.url }
  },
  {
    name: "feature-themes",
    // Closer in, as the page beside the theme picker is empty.
    window: [1180, 645],
    spaces: [{ name: "Home", icon: "lucide:house", colour: "#e8638c", pins: [weather] }],
    front: weather.url,
    state: { kind: "newSpace", name: "Garden", preset: "Blended Pink" }
  },
  {
    name: "feature-archive",
    window: FEATURE,
    spaces: [
      { name: "Reading", icon: "lucide:book-open", colour: "#4aa3f0", pins: [bandcamp, weather], tabs: [earth] }
    ],
    front: earth.url,
    state: { kind: "archiveSetting", size: [660, 520] }
  },
  {
    name: "feature-switcher",
    window: FEATURE,
    spaces: [
      {
        name: "Weekend",
        icon: "lucide:sun",
        colour: "#b05fc4",
        tabs: [earth, lisbon, bread, typewolf, weather]
      }
    ],
    front: earth.url,
    state: { kind: "tabSwitcher" }
  },
  {
    name: "feature-omnibox",
    window: FEATURE,
    spaces: [
      { name: "Kitchen", icon: "lucide:coffee", colour: "#e5574f", favourites: everyday, pins: [bread, cookbooks] }
    ],
    front: bread.url,
    state: { kind: "commandBar", text: "sourdough starter !yt" }
  },
  {
    name: "feature-peek",
    window: [1550, 971],
    spaces: [
      { name: "Portugal", icon: "lucide:plane", colour: "#5fae57", favourites: everyday, pins: [lisbon, weather] }
    ],
    front: lisbon.url,
    state: { kind: "peek", site: lisbonMap }
  }
];

/** Every page of `pins`, those in folders too. */
export const sitesOf = (pins: PinSeed[]): Site[] =>
  pins.flatMap((pin) => ("folder" in pin ? sitesOf(pin.items) : [pin]));

/** Every page `shot` opens. */
export const sitesIn = ({ spaces, state }: Shot): Site[] => [
  ...spaces.flatMap(({ favourites = [], pins = [], tabs = [] }) => [...favourites, ...sitesOf(pins), ...tabs]),
  ...(state?.kind === "peek" ? [state.site] : [])
];

/** Whether two addresses are one page, ignoring a trailing slash, fragment, extra query parameters, or a YouTube cookie consent hop. */
export const samePage = (a: string, b: string) => {
  const [left, right] = [bare(unwrap(a)), bare(unwrap(b))];
  return left === right || left.startsWith(`${right}&`) || right.startsWith(`${left}&`);
};
const unwrap = (url: string) => {
  try {
    const parsed = new URL(url);
    return parsed.hostname === "consent.youtube.com" ? (parsed.searchParams.get("continue") ?? url) : url;
  } catch {
    return url;
  }
};
const bare = (url: string) => url.replace(/#.*$/, "").replace(/\/$/, "");

/** What the script tells the page once the pages it named are still (`settle` in perf/run-data.ts). */
export const SETTLED_EVENT = "shot-settled";

/** What the script tells the page once the pages it named started playing media (`play` in perf/run-data.ts). */
export const PLAYED_EVENT = "shot-played";

/** What the script tells the page once it is in front, for what is only open in a window in use (`prepared` there). */
export const TURN_EVENT = "shot-turn";
