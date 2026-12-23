# The website's screenshots

A record of a completed plan. `bun run shots` takes the website's pictures of Wren from the real Dev app, on data folders of its own. [docs/development.md](../../../docs/development.md) says how to run it and how to add a shot.

- **Commits.** The three before the one that added this record (a window going to another display, the test pages, the dev server), and that one.
- **Settled.**
  1. Windows are the size of a desktop's, with the standard sidebar, and a picture keeps every pixel of a 2x display. Smaller windows and pictures scaled down to 2360px were turned down.
  2. Shots load together behind the user's windows, and each comes to the front for its picture. A window out of use has grey buttons, and its folder search and tab switcher close.
  3. The script picks the display and gives each window its place, as the one a window opens on is the one the user is working on.
  4. The sites are live, with the ad blocker on. A site's own buttons turn its cookies down and close its pop-ups, until the picture is taken, as some come late.
  5. `feature-archive` is the Settings window over a browser window, as Settings is too small for the picture alone.
  6. `--platform windows` draws only the pages as Windows'. The window's corners, its blur and the system font are still the Mac's, so those pictures stay off the website.
- **Verified and deferred.** Checks and unit tests passed on the Mac, with the `window` and `peeks` scenarios, and every picture was looked at. Not done: `bun run check` and `bun run test:cargo` on Windows, and `bun run test:perf`, whose script changed.
