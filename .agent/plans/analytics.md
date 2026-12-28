# Analytics that arrive and answer something

## Progress and current state

- **Status:** in progress. Stages 1 (`47ea051e`), 2 (`b9248671`) and 3 are done. All pass the checks on macOS and Windows; nobody has seen any of it send yet.
- **Next step:** stage 4. The user asked not to be asked between stages, the second reader included.

## Goal and non-goals

Today Wren sends one PostHog event a launch, `app_opened`, carrying the counts since the last one. So:

- A session's counts arrive only if the person launches Wren again. Someone who tries it once and leaves sends almost nothing.
- Wren left open for two weeks is active on one day.
- `window_shown` clears the saved counts, then `sender.rs` holds them in memory for up to 30 seconds. A crash in that time loses them, with any crash they were reporting.
- Counts and crashes from before an update carry the new `app_version`.
- Values are part of property names (`omnibox_chose.search.new_tab`, `app_crashed.panic.<file>:<line>`), so PostHog cannot break down by them.
- `State::new` runs in a second launch too, before Wren Runtime ends it. It can take the first launch's pending crash and overwrite its counts.

After this, each day of use sends its own report, nothing saved is dropped before PostHog accepts it, and events say who stays, what breaks and which features are used.

**Non-goals:** changing the opt-out, onboarding or when the first `app_opened` is sent; uploading or reading minidumps; page loads, session replay or a PostHog SDK. No event ever carries a URL, title, typed text, file name, extension name, or the name of a space or profile.

## Read first

- `src/main/README.md`, and the `README.md` in each feature folder touched: `analytics/`, `tabs/`, `settings/`, `import/`, `peeks/`, `windows/`, `popovers/`, `sidebar/`, `pins/`, `extensions/`, `shortcuts/`
- `src/main/db/README.md`, `src/main/ipc/README.md`, `src/renderer/README.md`
- `src/main/features/analytics/{mod,event,sender,crashes,crashpad}.rs`, `src/main/db/{analytics,open}.rs`, `src/main/features/tabs/closes.rs`

## The events

Every event carries `app_version`, `channel`, `os`, `os_version`, `arch` and `build_arch`, from the run it describes. `arch` is the machine's and `build_arch` the build's, so an Intel build running translated on ARM shows as the two differing. `app_opened` and `usage` also set them on the person.

| Event         | Sent                                                                                             | Carries                                                                                                           |
| ------------- | ------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| `app_opened`  | As the first window shows, onboarding's included, as today                                       | `launch_ms`, `first_window` (`browser`, `onboarding`), `updated_from`                                             |
| `usage`       | At quit, and when a new day of use starts. If Wren crashed before sending it, at the next launch | `active_minutes`, the feature counts, the setup. Its time is the last active minute, so it falls on the right day |
| `app_crashed` | At the next launch, at once                                                                      | `kind` (`panic`, `native`, `unclean_exit`), `location` for a panic                                                |

- **Active minute:** a minute at whose end a Wren window is the active one. It is an estimate: Wren left in front unattended still counts.
- **Day:** UTC's, so no date library is needed.
- **Unclean exit:** the last run never reached `analytics::quit`. That includes a force quit or a power cut, so read it as a trend. A `native` crash without one was probably a tab's or the GPU's.
- **Setup, on `usage` only:** layout, address bar, sidebar docked, archive after, links from apps, Picture in Picture, automatic and beta updates, ad blocker and password manager settings, default browser or not, and buckets (`0`, `1`, `2-5`, `6-20`, `21+`) of spaces, profiles, favourites, space pins and open tabs. It is not on `app_opened`, as the default browser is not known yet and onboarding has no profile open.

**Counts dropped:** `tab_opened`, `tab_closed`, `downloads_shelf_opened`, `side_panel_opened` and `extension_pinned`.

**Counts kept:** every other one, `opens_in` on `omnibox_chose` included. `minutes_used` stays beside active minutes and is saved as Wren runs, so a crash no longer loses it.

**Counts added:**

- First run: `onboarding_finished`; `import_finished` by source and by `finished` or `stopped`; `import_thing` by thing and by `landed` or `failed`.
- Health: `update_failed` by `check` or `download`, as a check also fails offline; `database_restored`, a backup in a damaged file's place. A run without the database sends nothing, as it cannot read whether the user shares usage data; `page_crashed` by page (`browser`, `settings`, `onboarding`).
- Features: `peek_opened`, `mini_wren_opened` (`link`, `empty`), `tab_group_created`, `auto_pip_entered`, `shortcut_changed`.

A count's name is still made only from Wren's own enums, so the set of names is fixed. Crash locations leave the names.

## Decisions

All settled by the user.

1. **More than one event a launch.** This reverses the rule in `analytics/mod.rs`, which causes most of the losses above. At about three events a person a day, PostHog's free million a month covers roughly 11,000 daily users.
2. **`arch` is the machine's,** with the build's beside it as `build_arch`.
3. **Counts saved by the old version are dropped** on the first run of the new one, as their version no longer fits. At most one session's counts are lost for each install.
4. **Only five counts go,** those listed above.

## Where it lands

| Piece                                                               | Home                                                    | Why                                                        |
| ------------------------------------------------------------------- | ------------------------------------------------------- | ---------------------------------------------------------- |
| The open report: its version, day, active minutes, counts and setup | New `features/analytics/report.rs`                      | `analytics/` owns counting and delivery                    |
| Reading the setup from settings, windows, tabs and `db`             | New `features/analytics/setup.rs`                       | Same. It reads through each feature's public queries       |
| Saved report, unsent events                                         | `db/analytics.rs`, as rows of `settings`                | It owns what analytics keeps between runs. No migration    |
| Whether this process holds `wren.lock`                              | One query on `Db`, beside `fell_back`                   | `db/open.rs` owns the lock                                 |
| The machine's architecture                                          | `platform/system.rs`, with each OS's code in its folder | It differs by OS, and `OS_NAME` and `os_version` are there |
| Each new count                                                      | The action of the feature that does it                  | "Never count twice or in a translation layer"              |

There is no new `State` field: it all stays inside `Analytics`. New calls between folders are `analytics/` reading `settings/`, `windows/`, `tabs/`, `pins/` and `profiles/`, and `import/`, `peeks/`, `updates.rs`, `recovery.rs` and `shortcuts/` calling `analytics::record`. `Setup` says how settings are now, and `setting_changed` still counts changes.

**Delivery.** An event gets a UUID and is saved as unsent before the sender has it. The sender posts at once and retries every 30 seconds. It lists the UUIDs PostHog accepted, and the main thread, the only one that may use `Db`, removes those on the minute tick and after the quit flush. If Wren crashes between acceptance and removal, the event is sent again with the same UUID and time. PostHog removes such repeats eventually, not at once. At most 100 events are kept, oldest dropped first. A rejection for good (a 4xx other than 408 or 429) drops the batch, so one bad event cannot block the rest.

**Only the process holding `wren.lock`** takes crashes, saves or sends.

**Turning sharing off** clears the report, the unsent events, a pending crash and the sender's queue.

## Stages

Each ends in a working app and one commit.

1. **Delivery.** Unsent events, UUIDs, acceptance, the lock check, `arch` and `build_arch`. `app_crashed` becomes its own event, with the version saved beside a panic's location. A pending crash in the old format still reads. Existing counts go on `app_opened` until stage 2.
2. **Daily report.** `report.rs`, the minute tick, `usage`, active minutes and unclean exits. A saved report is itself the mark of a run that did not quit. `app_opened` loses the counts and gains `first_window`. Quit now sends a report every time, within the existing two-second limit and after the windows are hidden.
3. **Cuts and setup.** `setup.rs`, refreshed on the tick so a crashed run still has one, and the dropped counts. Remove what only served them: `TabFrom`, `CloseOptions::count`, the `Closes` bookkeeping, the shelf's page event in `ipc/analytics.rs`. Run `bun run codegen:ipc`. A run of under a minute has no setup, as the Browsers have closed by the time Wren hears of a quit.
4. **Additions.** The new counts, each in its feature's action. `mini_wren_opened`, `auto_pip_entered` and `update_failed` count once per occurrence, not per state change.

Each stage also corrects the comments and README facts it makes stale: `analytics/README.md`, the page event exception and the closes row in `src/main/README.md`, and `tabs/README.md`. Stage 3 rewords the root `README.md`: "anonymous feature counts, basic setup and crash reports". Any change to a rule's meaning is proposed in its own commit.

## Verification

- **Each stage:** `bun run check && bun run test:cargo && bun run format`, on macOS and on Windows. Stage 3 also runs `bun run codegen:ipc` and `bun run test:ts`.
- **Unit tests:** an event survives until accepted; a permanent rejection is dropped; a report closes on a new day and keeps the version that counted it; a crashed run's report is sent next launch; a run without the lock changes nothing; turning sharing off empties everything; buckets; every count's name comes from the fixed set.
- **By the user, with `SEND_DEV` set locally and never committed:** open, use and quit Wren, and see `app_opened` and `usage` in PostHog with the right version. Force quit, reopen, and see `unclean_exit` once. Quit offline, reopen online, and see the report arrive.
- **By the user, in PostHog:** move any insight that uses the old property names.
- **Unverified:** how long the quit flush takes on a slow network, and whether any saved PostHog insight uses a dropped count.
