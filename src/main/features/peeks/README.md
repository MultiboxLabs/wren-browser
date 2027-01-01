# `features/peeks/`

Peek tabs opened in front of a backing tab until closed, expanded into the list or placed in a split. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Deciding which tabs open peeks (`mod.rs::opens_peeks`), intercepting cross-origin navigations (`navigation.rs`) and Shift-clicks (`shift_click.rs`).
- Keeping each peek paired with its backing tab (`settle.rs`) and locking input on the covered tab (`hold.rs`).
- Giving a pin to the peek that left its page and came back, as a login does (`returning.rs`).
- Opening, closing, expanding and splitting peeks (`mod.rs`).

## Does not own

- Storing which tab is a peek, in `features/tabs/roles.rs`.
- Closing peeks when their backing tab closes explicitly, in `features/tabs/closes.rs::with_peeks`.
- Sending peek lists to pages, in `ipc/tabs.rs` and `ipc/peeks.rs`.

## Invariants

- **Backing-tab origin stability.** A tab that opens peeks or sits behind one watches navigations (`navigation.rs::answer`, re-exported as `peeks::answer_navigation`): page-initiated cross-origin navigations open a new tab (peek from a pin tab, listed tab from a tab behind a peek) so the covered page never changes unseen. User-initiated navigations (such as omnibox) stay in the tab (enforced by review).
- **Only a peek Wren opened for a navigation takes its pin's tab's place.** The page behind was leaving, so nothing is lost when the peek returns to its origin and `returning.rs` hands it the pin (`pins::hand_over`). A peek the page opened itself, as by `target=_blank`, never does, as the page behind may hold work. A peek on show is grown by the page first, which then calls `take_place`; `settle.rs` hands over only one not on show (enforced by review).
- **A peek never orphans or loses a page.** Closing the backing tab via user action closes its peek (`with_peeks`). If the backing tab closes another way or moves to another `Browser` without its peek, `settle.rs::settle` promotes the peek to a listed tab instead of closing it (enforced by review).
- **The backing tab is never active alone.** When a backing tab becomes active, `settle.rs` activates its peek instead so the overlay never covers nothing (enforced by review).
- **Peeks are excluded from session restore.** `tabs/roles.rs::peek` marks them pinned and session-excluded (enforced by `tabs/roles.rs::set_pinned`).
