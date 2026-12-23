# Automatic Picture in Picture

## Progress and current state

Status: `in progress`. Every stage is written and committed, and the user has seen it work on the Mac. Next step: the user tests it on Windows, then the plan is closed.

## Goal and non-goals

**Today** a video goes Picture in Picture only when the page or its context menu is asked. Leave its tab and it plays on unseen.

**After,** a video being watched goes Picture in Picture when its page goes out of sight, and back into the page when the page is seen again. That covers another tab, another space, another app over the whole window, a minimised window and another desktop. A switch in Settings > Tabs turns this off.

**Out of scope:**

- Another app in front while more than a fifth of the window still shows.
- Calls. Their pages can open a window of their own through Chromium.
- A new look for the Picture in Picture window. `lib.rs` already picks the platform's.
- Videos in a shadow root, whose events a content script on the document does not hear.

## Read first

- `src/main/README.md`, and the READMEs of `tabs/`, `windows/`, `extensions/`, `settings/`, `db/` and `ipc/`; `src/renderer/README.md`.
- `src/main/extensions/bridge.rs`, `extensions/wren-components/bridge/`.
- "A tab's media" and "Tab views" in `.wren/runtime/include/WrenTabs.h`.

## Design

**The extension detects and the app acts.** A page may call `requestPictureInPicture()` only in a user gesture, and switching tabs gives it none. So a content script cannot reliably enter by itself. The app can, with `BrowserTab::control_media(ENTER_PICTURE_IN_PICTURE)`, but it cannot see a video's size, length, loop or volume. Each does the half it can.

**What counts as watched.** The content script, in every frame of http and https pages, finds a video that:

- is playing, with sound (not `muted`, volume above 0)
- is at least 200 by 110 CSS pixels as drawn, and not hidden
- is live or at least 15 seconds long, and does not loop
- does not have `disablePictureInPicture`, but on the pages `ALLOWED` lists in `page.js`, where the script turns it off. The user chose the list, and what is on it: a site's player, not the previews it plays on its other pages

These numbers are guesses to tune in the app. The script does nothing in a page before a video plays.

**Going out of sight.** Chromium hides a page when its view leaves the window or the window is minimised or wholly covered, and the page gets `visibilitychange`. The app measures a window partly covered (stage 3). The script reports over a port through the service worker, with no address or title. The app enters if the setting is on, the media offers the action, and no tab has a video the person put in Picture in Picture themselves. A split's other half, and the tab behind a peek, stay in view, so they do not count.

**Coming back.** When the page is visible again, the app exits only what it entered. It forgets a tab once its Picture in Picture alert clears, so a window the person closed or opened is left alone.

## What the probe found

Seen on the Mac in a Dev build driven over DevTools, on local test pages.

1. **An extension's tab ID is not Wren Runtime's.** Its window ID was the Browser's ID in every run, but no header says so.
2. **Chromium's own automatic Picture in Picture never acted,** even on a page that handles the media action. It has conditions of its own that a local page may not meet, so a real site may differ.
3. **A page with two videos works** when one of them plays.
4. **Works:** leaving and coming back by tab, by space and by minimising; a video in another site's frame; going there and back at once. A video put in by hand stays. Muted and looping ones, and a page going for another, do nothing. A covered window hides its page.
5. **Not tried:** entering as a window is covered, another desktop, locking the screen, ⌘H, a video in full screen, Windows, and real sites.

## Decisions

1. **On by default?** Recommended: yes. The conditions above are strict, and one switch turns it off.
2. **When does another app in front count?** Once 80% of the window is covered, as the user chose. A window beside another app's keeps its video.
3. **How is a tab matched?** The worker sends its window's ID and its index there, and `bridge.rs` finds the tab. Recommended: ship that, and ask Wren Runtime to document that a Browser's ID is an extension's window ID, or to give a tab's. If it stopped being true, no tab would be found and nothing would happen. It is right unless tabs move in the moment between.

## Where it lands

| Piece                                           | Home                                                                                                                                                                              |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `extensions/wren-components/auto-pip/`          | The detector, one part of Wren Components, as `components.rs` describes them. `page.js` detects, and `worker.js` says which tab. `host.js` holds the host's name for both workers |
| `src/main/extensions/bridge.rs`                 | A second kind of session, for a tab's report. It hands the report to `tabs::auto_pip` and decides nothing                                                                         |
| `src/main/tabs/auto_pip.rs`                     | The rule and its state, one field of `Tabs`. `tabs/README.md`: "What follows a change Chromium makes to a Browser's tabs". Add a line there that names it                         |
| `platform/<platform>/window/covered.rs`         | Which windows are in front, behind `PageWindow::covered` in `platform/window.rs`. `src/main/README.md`, "Code for one platform"                                                   |
| `src/main/windows/open.rs`                      | Its `watch_active` tells `tabs::auto_pip` that a window came into use or went out of it                                                                                           |
| `scripts/components-version.test.ts`            | Fails when Wren Components' worker changes without a new version, which leaves profiles on the old one (`.agent/traps.md`)                                                        |
| `autoPictureInPicture`, a setting               | `db/settings.rs`, `ipc/settings.ts`, `state/settings.ts`, the Tabs pane and its search list, `settings.json`, and `analytics::Setting`, as `linksFromApps` is in each             |
| `extensions/README.md`, the relay's description | Says that the bridge also carries reports from ordinary pages                                                                                                                     |

New calls between folders: `extensions/` to `tabs/` and `windows/`, and `tabs/` to `db/` for the setting. Both are allowed by `src/main/README.md`, "Which way calls go", 1.

## Stages

1. **Probe, not committed.** Done.
2. **The feature and its setting,** with unit tests for the rule in Rust and for the detector's conditions in TypeScript. Done.
3. **Starting once most of the window is covered,** as below, with unit tests for the share covered and for the rule. Written.

### Stage 3: most of the window covered

- **When it looks.** While a video is watched, `page.js` keeps a port open and says twice a second whether the page is hidden and the video still watched. The page's timer does the timing, so the app needs none. The app also looks at once as a window comes into use or goes out of it (`watch_active` in `windows/open.rs`), so switching apps doesn't wait for the page. The app measures only a window not in use. The page can't say so itself: `document.hasFocus()` stayed true with Wren in the background.
- **What it measures.** `PageWindow::covered()` in `platform/window.rs`, from the system's list of windows in front: `platform/macos/window/covered.rs` and `platform/windows/window/covered.rs`. Left out are windows that float over every app, as the Picture in Picture window and the Dock do, see-through ones, and the window's own. Chromium lays a clear one over the whole window, which would count as covering it.
- **The rule,** in `tabs/auto_pip.rs`: in at 80% covered, back under 50%. The gap keeps a window dragged past from sending the video in and out. Only going out of sight counts, so a video the person closes meanwhile stays closed.
- **Seen on the Mac,** with a test window over Wren: nothing at 60% and 75%, in at 85%, still in at 60%, back at 40%.
- **Not seen:** it running on Windows, where the checks and unit tests passed before the last changes; locking the screen, ⌘H and a video in full screen.

## Verification

- `bun run check`, `bun run test:cargo`, `bun run test:ts` and `bun run format` on the Mac. The first two again on the Windows laptop, as both platforms compile all of this.
- The user tries: a long video, then another tab and back; the same with a space, a full-size window of another app, a minimised window and another desktop; another app beside Wren (nothing should happen); a muted autoplay video and a short looping clip (nothing should happen); a split; closing the window by hand, then going back; a video put in Picture in Picture by hand, which must stay; the setting off.
- Offer a structure review before the last commit, as this adds main-process files and calls between folders.
