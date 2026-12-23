# Automatic Picture in Picture

## Progress and current state

Status: `in progress`, approved with both recommendations. The feature is committed with the match in Decisions, 3. Next step: the user tries what the probe did not, then the Windows checks.

## Goal and non-goals

**Today** a video goes Picture in Picture only when the page or its context menu is asked. Leave its tab and it plays on unseen.

**After,** a video being watched goes Picture in Picture when its page goes out of sight, and back into the page when the page is seen again. That covers another tab, another space, another app over the whole window, a minimised window and another desktop. A switch in Settings > Tabs turns this off.

**Out of scope:**

- Another app in front while any of Wren's window still shows. The page counts as seen then, even if the part left showing is not the video.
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
- does not have `disablePictureInPicture`

These numbers are guesses to tune in the app. The script looks at a page's videos only as the page is hidden, so it costs a page nothing before.

**Going out of sight.** Chromium hides a page when its view leaves the window or the window is minimised or covered, on both platforms ("Tab views"). The page then gets `visibilitychange`, so one signal covers every way of leaving, and the app watches neither tabs, spaces nor windows. The script then opens a port through the service worker, and closes it once the page is seen. An open port is the whole message: it carries no address or title, and goes with its page however the page goes. The app enters if the setting is on, the media offers the action, and no other tab has a video the person put in Picture in Picture themselves. A split's other half, and the tab behind a peek, stay in view, so they do not count.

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
2. **Should it start whenever another app comes in front, even with the video still in view?** Recommended: no. Someone with Wren beside another window would get a second copy of a video they can already see.
3. **How is a tab matched?** The worker sends its window's ID and its index there, and `bridge.rs` finds the tab. Recommended: ship that, and ask Wren Runtime to document that a Browser's ID is an extension's window ID, or to give a tab's. If it stopped being true, no tab would be found and nothing would happen. It is right unless tabs move in the moment between.

## Where it lands

| Piece                                           | Home                                                                                                                                                                              |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `extensions/wren-components/auto-pip/`          | The detector, one part of Wren Components, as `components.rs` describes them. `page.js` detects, and `worker.js` says which tab. `host.js` holds the host's name for both workers |
| `src/main/extensions/bridge.rs`                 | A second kind of session, for a tab's report. It hands the report to `tabs::auto_pip` and decides nothing                                                                         |
| `src/main/tabs/auto_pip.rs`                     | The rule and its state, one field of `Tabs`. `tabs/README.md`: "What follows a change Chromium makes to a Browser's tabs". Add a line there that names it                         |
| `autoPictureInPicture`, a setting               | `db/settings.rs`, `ipc/settings.ts`, `state/settings.ts`, the Tabs pane and its search list, `settings.json`, and `analytics::Setting`, as `linksFromApps` is in each             |
| `extensions/README.md`, the relay's description | Says that the bridge also carries reports from ordinary pages                                                                                                                     |

New calls between folders: `extensions/` to `tabs/` and `windows/`, and `tabs/` to `db/` for the setting. Both are allowed by `src/main/README.md`, "Which way calls go", 1.

## Stages

1. **Probe, not committed.** Done.
2. **The feature and its setting,** with unit tests for the rule in Rust and for the detector's conditions in TypeScript.

## Verification

- `bun run check`, `bun run test:cargo`, `bun run test:ts` and `bun run format` on the Mac. The first two again on the Windows laptop, as both platforms compile all of this.
- The user tries: a long video, then another tab and back; the same with a space, a full-size window of another app, a minimised window and another desktop; another app beside Wren (nothing should happen); a muted autoplay video and a short looping clip (nothing should happen); a split; closing the window by hand, then going back; a video put in Picture in Picture by hand, which must stay; the setting off.
- Offer a structure review before the last commit, as this adds main-process files and calls between folders.
