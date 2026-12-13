// Whether this Mac draws Liquid Glass in this page: macOS 26 or later, in a
// page whose web view is made with glass. The main process says so in the
// page's address (`GLASS_DRAWS`, src/main/pages/mod.rs), as `-wren-glass` is
// in the page's CSS on every Mac. It never changes while Wren runs. Glass
// can still stop drawing for a time, such as while the window is shared,
// and then draws its fallback.

export const drawsGlass = new URLSearchParams(location.search).has("glass");
