# Redirects in pins, and the colour under a page

## Progress and current state

Status: `approved`, waiting for a Wren Runtime release with the API under "Needs from Wren Runtime". No code yet. No workaround is wanted meanwhile.

Next step: when the release is out, read its notes and headers, correct the names here, then start stage 1.

## Goal and non-goals

**Today**

- A pin's page that redirects to another site by itself, as a signed-out webmail does to its login, leaves the pin blank. Wren answers that the navigation opens in a new tab, which stops the page before it has a body. The new tab is then dropped by Chromium's popup blocker, as nobody clicked.
- A page on another site that goes back to the pin's own site opens a peek, in front of the login page it came from.
- The space's colour shows in place of a page whose last frame has gone, as `:state(drawn)` stays set while nothing is on screen and hides `.page-under`.

**After**

- A redirect stays in the pin's tab, and so does a navigation back to the pin's own site. Any other navigation the page starts to another origin still opens a peek.
- The runtime paints our colour wherever a page has nothing on screen.

**Not in scope:** a "Replace Tab" button on a peek, peeks in front of a split pin, a tab that a site opens itself, and letting a pin's tab go to other subdomains of its site without a peek, which the user decided against.

## Read first

- `src/main/README.md`, `src/main/features/peeks/README.md`, `src/main/features/pins/README.md`, `src/renderer/README.md`
- `src/main/features/peeks/navigation.rs` and `returning.rs`, `src/main/features/pins/open.rs` (`kept_page`)
- `src/renderer/features/tab-view/card.css` and `tab-slot.tsx`, `src/renderer/features/peek/peek.css`

## Needs from Wren Runtime

Names are proposals until the release.

1. The new-tab answer to a navigation always opens its tab, unless the tab it came from or its Browser has gone or is closing. Nothing reports that, and Wren needs nothing for it.
2. `client_redirect` on the navigation request. True without a gesture for a script's location change before the page's load event, a meta or HTTP refresh of any delay, and `location.replace()` at any time. False for a click, a form, and `location.href` or `assign()` after load. What it says at a server's redirect later in the same navigation is still to be tested there.
3. `fallbackColor` on `<wren-view>`, an attribute and a property, painted while its page has nothing on screen. It takes a plain colour, with no `var()` or `light-dark()`, so a peek's is set from script, and again as the system's theme changes. It doesn't cover a crashed page, which Wren draws over itself. That it comes in the same frame and leaves no ring is still to be checked in a window.
4. Nothing for a resize: one before a new page has drawn drops the old page's frame, as in Chromium, and shows the fallback colour until the new page draws. Where that would be seen, wait for `whenDrawn()` before resizing, as a peek that has returned does (`peek.tsx`).
5. `:state(drawn)` ends once the old frame has gone and the new document has drawn nothing. Styles hear of it a frame late, so no fill may depend on it.

## Decisions

Settled by the user:

1. Wait for the runtime, with no workaround.
2. Only redirects stay in the pin's tab, not every navigation without a click, so that a page's script can't take a pin elsewhere later on.
3. A navigation back to the pin's own saved site stays in the tab.
4. A redirect in a tab behind a peek stays in it too. Stopping it would leave that page blank.

Settled with the runtime: `location.replace()` after load counts as a redirect, as the page leaves itself no entry to go back to.

This changes the "Backing-tab origin stability" invariant in `peeks/README.md`. The user approved the change of rule. Its wording goes in a commit of its own, as `.agent/workflow.md` asks.

## Where it lands

No new file, `State` field or call between folders.

- **What stays in the tab:** `peeks/navigation.rs::answer`, which the peeks README names as the owner of cross-origin navigations. The pin's own site is read through `pins::kept_page`, never kept a second time.
- **When a peek has returned:** `peeks/returning.rs::returned_to`, which also accepts the pin's own site, so a login through a third site counts.
- **The colour:** `tab-slot.tsx`, which draws each `<wren-view>`, sets it: black for a tab, and a peek's own, resolved from `--overlay`. `.page-under`, its `:state(drawn)` rule and `PEEK_UNDER` go, once nothing else reads them.

## Stages

1. Update Wren Runtime. Then the navigation rule and `returned_to`, with unit tests for the decision and two scenes in the `peeks` scenario: a pin whose page redirects at once, and the way back from another site. The scene already there, which leaves after load, should pass from here on.
2. The fallback colour in place of `.page-under`, and the trap in `.agent/traps.md` about a fill ringing the corners brought up to date.

## Verification

- `bun run check`, `bun run test:cargo`, `bun run test:ts` and `bun run format`. `bun run test:e2e --scenario peeks` once per stage, after asking.
- The user tries, with pop-ups for the site back at their default: a signed-out webmail pin opened again, signing in from it, and an external link in a pin, which still opens a peek.
- The user looks for the space's colour behind a page as it loads, resizes and changes site, and for a dark ring round the page's corners.
- Windows: not compiled on this Mac.
