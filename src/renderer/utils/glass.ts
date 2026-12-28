// Whether this Mac draws Liquid Glass in this page: macOS 26 or later, in a
// page whose web view is made with glass. The main process says so in the
// page's address (`GLASS_DRAWS`, src/main/pages/mod.rs), as `-wren-glass` is
// in the page's CSS on every Mac. It never changes while Wren runs. Glass
// can still stop drawing for a time, such as while the window is shared,
// and then draws its fallback. A page drawn as Windows' has none.

import { chosenPlatform } from "./platform";

export const drawsGlass =
  chosenPlatform !== "windows" &&
  // A test has no page.
  typeof location !== "undefined" &&
  new URLSearchParams(location.search).has("glass");
