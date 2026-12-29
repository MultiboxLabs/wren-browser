// Whether this Mac draws Liquid Glass in this page: macOS 26 or later, in a
// page whose web view is made with glass, which the main process does only
// where glass draws (`Page::web_view`, src/main/pages/mod.rs). Only there does
// the page's CSS have `-wren-glass`. It never changes while Wren runs. Glass
// can still stop drawing for a time, such as while the window is shared,
// and then draws its fallback. A page drawn as Windows' has none.

import { chosenPlatform } from "./platform";

export const drawsGlass =
  chosenPlatform !== "windows" &&
  // A test has no page.
  typeof CSS !== "undefined" &&
  CSS.supports("-wren-glass", "regular");
