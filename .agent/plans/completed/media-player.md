# A mini media player in the sidebar

A record of a completed plan. Media that plays in a tab out of sight has a card at the bottom of the sidebar, which controls it and goes to its tab. Several pile up, and fan out under the pointer. The commit with this record brought all of it.

- **Settled.**
  1. A card comes 200 ms after media plays in a tab out of sight, stays while it is paused, and goes once the tab is on screen, closes or its media stops. Media paused before its tab was left has none. `state/media.ts` alone says which tabs have one, as only the sidebar goes by it.
  2. A video in Picture in Picture has none until that window closes. The 200 ms keep it from flashing as the video goes in.
  3. Close stops the media, so nothing plays on with no card.
  4. The cards are solid, near white or near black as the space is. Liquid Glass and a frosted surface were built and turned down: at rest nothing is behind the player, and open, tab titles would show behind its controls.
  5. The fan opens and folds alike, quickly. A card comes and goes a little softer (`components/media/motion.ts`). The user tuned both.
  6. The page is told of media apart from the tabs (`ipc/media.rs`), as a position differs at each read, and would draw the tab's row again. Artwork has a small store of its own (`pages/tab_images.rs`), as the icons' keeps thousands.
  7. Notes float up off the front card's icon for as long as it plays aloud, three in the air at a time, a beat of 420 ms apart (`components/ui/notes.tsx`, made to go round any icon). The animations alone keep the beat, as notes on a timer fell out of step with those that had stopped. With the window out of use they stop in the air, as a song plays for hours, and none come while the sidebar is hidden. As the pile opens they hide where they are, and go on from there as it starts to fold. They are drawn over the window, so nothing cuts them off, and have no blur, which took more than half of what they cost.
- **Verified.** Checks and unit tests on macOS. `bun run test:perf` met every budget with 200 tabs and no media playing, before the notes. The user saw the look and the motion in Wren. The cards' buttons, seeking, motion and rapid changes were tried in headless Chrome with made-up media. Not compiled on Windows.
- **Deferred.** Muting a tab from its card can take the card away, it seems because Chromium drops a muted tab's media session. A card kept with its buttons dimmed was turned down, so it waits on Wren Runtime telling of a muted tab's media. A call's controls, and the Stack layout, have no player. Not tried: how each site takes Stop, and whether a playlist's card blinks between tracks. Neither an e2e scenario nor a structure review was run.
