# One command for codegen, and an IPC contract that generates both sides

## Progress and current state

- **Status:** in progress. The user approved the plan, with decision 3 as they put it. Stages 1 to 5 are done, but for the Windows laptop's check of stages 1 and 5, and so are stages 6 and 7. The next step is a structure review, if the user wants one. Not yet tried in a running app: everything stages 3 and 4 moved ("The user tries", below), and stage 5's ad blocker, find bar and import. `bun run test:perf` was not run before stage 5, so its baseline is `b509ab3b`.
- **Starts from:** `b1f34ab8` on `main`.
- **Tried in a scratch crate, not in Wren:** the `contract!` form below, and `ts-rs` 12.0.1 on copies of Wren's hardest payloads (`Destination`, `Moving`, a recursive `Pin`, `UpdaterState`, a partial change). Each came out as the TypeScript written by hand today.
- **Measured on this Mac in a scratch clone:** `cargo test --no-run` took 23 s after a cold `cargo clippy`, and about 2 s after a touch of `src/main/ipc/mod.rs`.

## Goal and non-goals

**Today.** 174 calls and 58 messages are written by hand on both sides. `scripts/check/boundaries.ts` compares only their names, so fields, optional values and unions can drift. One has: a folder's `name` in `Pin` is `Option<String>` in `src/main/ipc/pins.rs` and `string` in `src/renderer/ipc/pins.ts`. Ten fields that hold a fixed set of names are sent as `&'static str`, so Rust can't check them either. The code generators have no one command or list: `package.json`, `vite.config.ts` and `scripts/test-cargo.ts` each start their own few.

**After.** A call is declared once, in Rust, beside its handler. The declaration makes the Rust types its handler must fit, and `bun run codegen:ipc` writes the whole TypeScript client from it. A mismatch on either side fails to compile. A file in `src/main/ipc/` holds only what crosses to a page.

**Stays out.** What a call does, what the pages look like, Wren Components' relay (it passes calls through untouched), and checking that a page calls only what its own window answers, which fails at run time as it does now.

**Replaces** the unmerged branch `neon/ipc-codegen` (`ef6b5007`). It reads Rust with a 1,400-line parser of its own in TypeScript, and covers payload types but not names, arguments or answers. Its enums for the fields sent as strings are worth copying. The branch is left for the user to delete.

## Read first

- `src/main/README.md`, and the READMEs of `ipc/`, `sidebar/`, `downloads/`, `tabs/`, `windows/`, `extensions/`, `import/` and `db/` in it.
- `src/renderer/README.md`, `scripts/README.md`, `docs/development.md` ("The checks", "The UI's text", "Bundled data").
- `src/main/ipc/{mod,window,migrate}.rs`, `src/main/extensions/bridge.rs`, `src/renderer/ipc/{migrate,tab-page,omnibox}.ts`, `scripts/check/boundary-rules.ts`, `.github/workflows/ci.yml`.

## Decisions

1. **What is the source? Settled: the Rust declaration.** It generates both sides: a macro makes the Rust half as the crate compiles, and a script writes the TypeScript half. The alternative is a neutral schema that writes a Rust file and a TypeScript file, as `src/strings/en/` does. It needs no compile, but about 60 payload types belong to parts and to `db/`, some of them are also what is stored on disk, and `db/` may reach no other layer. Each would need a generated twin and a conversion, which is a second copy to keep in step. This choice adds the crate `ts-rs` (MIT) to the app.
2. **Is the generated client kept in git? Settled: yes, unlike the strings.** Writing it compiles the crate, which needs Wren Runtime. CI runs the TypeScript tests on Linux with neither, and Vite builds before cargo does. A change to a call then also shows in review as TypeScript. `bun run check` fails when the file is stale.
3. **What is `ipc/` for? Settled, in the user's words:** it handles the pages' calls, and gives app code functions to send the pages messages. Nothing else belongs in it, Chromium's own UI included, so layer rule 2 in `src/main/README.md` goes. Two things are part of sending, and stay: turning the app's data into what a page reads, and not sending a page what it has already (`told.rs`). Deciding when to send is not, so `changes.rs` goes too.
4. **What counts as codegen? Settled: `strings`, `cn` and `ipc`, the generators that write code.** `sync-bangs` and `sync-ublock` only sync data from elsewhere, so they keep their names, their files and their commands. `grain.ts` draws an image, and stays as it is too.
5. **The rules' new wording,** in a commit of its own (stage 2):
   - `AGENTS.md`, "A call has two sides" becomes: "**A call is declared once,** in the `contract!` of `src/main/ipc/<name>.rs`. `bun run codegen:ipc` writes the pages' side, `src/renderer/ipc/client.ts`. Commit both together, and never edit the client."
   - `src/main/ipc/README.md`, "What belongs here" becomes: "Handling the calls a page makes", "The functions app code calls to send a page a message", and "What each page has been told, so the same is not sent twice".
   - `src/main/ipc/README.md`, a first rule is added: "**It carries, and decides nothing.** A handler reads a call, calls one action of a part and answers. A function that sends turns what it is given into what the page reads. When to send, and what a call does, are a part's, where a menu, a key or Chromium can reach them too."
   - `src/main/ipc/README.md`, "Each file pairs with one in `src/renderer/ipc/`" becomes: "**Each file declares its calls and messages in one `contract!`,** and registers and sends them only through `contract.rs`. A name or a type written anywhere else can drift from the page's." This one waits for stage 5, when there is a `contract.rs`, as does `AGENTS.md`'s.
   - `src/main/README.md`, layer rule 2 becomes: "**Chromium's own UI is a part too.** Where Wren's page draws something Chromium decides, such as the omnibox, what Wren does about it is a part's, and `ipc/` only carries it. A Wren Runtime callback asks the part."
   - `src/main/README.md`, layer rule 3 drops `changes.rs` from `ipc/`'s own files, and gains `contract.rs` and `page.rs` in stage 5. The table of parts gains the parts of stage 4 as they land, and the READMEs of `downloads/` and `extensions/` stop sending Chromium's bubble and buttons to `ipc/`.
   - `src/main/README.md`, the rule for a part's name also lets small things of one kind share a part named for the kind, for `popovers/`. The user asked for a rule that takes in what fits, not an exception.

## Where it lands

**Codegen.** `scripts/codegen.ts` is the command, at the top level as `scripts/README.md` asks. It takes names, and from stage 5 `--check`.

| Piece                          | What it is                                                                                                           |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------- |
| `scripts/generate/index.ts`    | The one list of code generators: a name, the folder Vite watches, and a function that returns the modules to write   |
| `scripts/generate/<name>.ts`   | `strings.ts`, `cn-tables.ts` and `ipc.ts`. Each returns its modules, and `index.ts` writes them                      |
| `scripts/generate/vite.ts`     | The Vite plugin, which runs and watches the generators from that list. It replaces `strings()` in `vite.config.ts`   |
| `scripts/check/strings.ts`     | The unread-key check, taken out of the strings generator, so `--allow-unread` goes                                   |
| `scripts/shared/cargo-test.ts` | Starting `cargo test` with Windows' `PATH`, taken out of `scripts/test-cargo.ts` in stage 5, when `ipc` needs it too |

`bun run codegen` runs all three, and `codegen:strings`, `codegen:cn` and `codegen:ipc` one each. `test:ts` and Vite run only `strings` and `cn`, so neither needs cargo. `bun run check` runs those two first and `codegen:ipc --check` after clippy. `bun run dev` runs `codegen:ipc` when it is about to rebuild the app.

**The contract.** `src/main/ipc/contract.rs` holds the macro, the traits `Call` and `Event`, and the only code that registers a handler or sends a message.

```rust
contract! {
    /// Mutes a tab, or unmutes it.
    call SetMuted = "browser.setMuted" { id: i32, muted: bool } -> ();
    /// The pages back or forward from the one a tab is on, the nearest first.
    call History = "browser.history" { id: i32, way: Way } -> Vec<HistoryPage>;
    /// The colour along the top of a tab's page changed.
    event TopColourChanged = "browser.topColour" (TopColour);
}

on(web_view, window, |window, set: SetMuted| …);               // answers with a Result<(), String>
on_later(web_view, window, |window, of: History, answer| …);   // `answer` takes only a Vec<HistoryPage>
send::<TopColourChanged>(&page.web_view, &top);
```

- A call is the struct of its own arguments, so about 30 small `Rename`, `SetOpen` and `GoTo` structs go. Arguments always cross as an object, a lone one too.
- An `answer` that is dropped fails the call, as `PageCall` does today. `Link` in `migrate.rs` registers the same `Call` types, so `wren://migrate` and onboarding share them. A page in a tab goes through `on_later_in_tab` and `send_in_tabs`.
- A name is the client's object, then its method. 23 don't match their file today, such as `tabs.close` in `browser.rs` and `browser.tabs` in `tabs.rs`, and take their file's name.
- Payload types stay with their owners and gain `#[derive(TS)]`. A type takes the name the pages use now (`Item` becomes `Download`), as two types with one name fail the generator.
- Sent strings with a fixed set of values become enums: a group's colour, a suggestion's kind, a site's security, a source's access, a download's status, warning, failure and actions, and a permission's answer.
- Fields serde leaves out or fills in need `#[ts(optional)]`, in `Keys`, `SpaceTheme`, `SettingsChange`, `SpaceChange`, `Survey` and `ThingProgress`.
- `perf.config` and `perf.report` carry JSON that scripts and pages own. They cross as `unknown`, the one exception to full types.

`src/main/ipc/page.rs` holds which page a handler is for: `WindowRef` and the `with_…` helpers from `mod.rs`, and `PageRef` and `PageWindowRef` from `window.rs`.

**The generator.** A unit test in `contract.rs` gathers every file's contract and checks that names and type names are unique. When `scripts/generate/ipc.ts` runs that test, it also writes the contract as JSON under `target/`. The script turns that into TypeScript and formats it with Prettier. The TypeScript half has unit tests that need no Rust.

**The renderer.** `src/renderer/ipc/client.ts` is generated: every type, and each object (`browser`, `pins`, `appWindow`) with today's method names, positional arguments and doc comments, so most of the 163 imports of `@/ipc` don't change. Where the two sides' comments differ, the fuller one moves to Rust. By hand there remain `index.ts`, `link.ts` (`appLink`, straight to the main process, and `hasApp`), `tab-link.ts` (the import page's own route, `tabMigrate`), `follow.ts` and `icons.ts`. What the hand-written files did beyond calling moves to its user: the omnibox's rewriting of `chrome://` addresses to `components/omnibox/`, `THINGS` to `state/migrate.ts`, a run's settings and reports to `src/renderer/perf/`, and default arguments to the call sites.

**Behaviour that leaves `ipc/`.** No new `State` fields. Two went: `profile_move` into `Sidebar` and `downloads_shelf` into `Downloads`, as a part's state is one field. `tab_switcher` and `quit_warning` (once `quit_prompt`) are their new parts'.

| From `src/main/ipc/`                                                                                                 | To                                                           | README line that gives it a home                                        |
| -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------- |
| `profile_move.rs`: the waiting move, whether to ask (`State.profile_move`)                                           | `sidebar/items/crossing.rs`                                  | `sidebar/`: "What a drop or an item's menu does"                        |
| `items.rs`: the steps of a move, from tokens to asking to moving                                                     | one action in `sidebar/items/`                               | the same                                                                |
| `perf.rs`: reading a menu by its labels                                                                              | `src/main/perf.rs`                                           | the table of parts, `perf.rs`                                           |
| `changes.rs`: what each of Chromium's changes tells a window's page                                                  | `windows/changes.rs`                                         | `windows/`: "What a window is and holds"                                |
| `changes.rs`: giving the keyboard to a tab as it arrives; `mod.rs`: giving it back as the omnibox or a dialog closes | `tabs/input.rs`                                              | `tabs/`: "What follows a change Chromium makes", and the locks on input |
| `canvas.rs`: telling the page of a new width                                                                         | `tabs/rows.rs`                                               | `tabs/`: "how wide its page is there"                                   |
| `extensions.rs`, `side_panel.rs`: counting                                                                           | actions in `extensions/` and `windows/`                      | `ipc/`: "Never count in a handler"                                      |
| `downloads.rs`: the bubble and its request (`State.downloads_shelf`)                                                 | `downloads/shelf.rs`                                         | `downloads/`: "The downloads the shelf and the Library list"            |
| `omnibox.rs`, `tab_switcher.rs` (`State.tab_switcher`), `quit.rs`                                                    | new parts `omnibox.rs`, `tab_switcher.rs`, `quit_warning.rs` | decision 5's layer rule 2                                               |
| `toast.rs`, `find.rs`, `permission.rs`: what each callback decides                                                   | one new part, `popovers/`                                    | the rule for parts of one kind                                          |
| `site.rs`: doing what its menus chose                                                                                | new part `page_info.rs`                                      | the same                                                                |

`migrate.progress` goes the other way: `onboarding.rs` and `import/run.rs` send it themselves today, and will call `ipc/migrate.rs`.

## Stages

Each ends in a working app and one commit, unless it says otherwise.

1. **One codegen command.** Everything under Codegen but `ipc`, with the generated files byte for byte as before. `package.json`, CI, `docs/development.md` and `scripts/README.md` follow.
2. **The rules** of decision 5, alone. Their checks change in stages 5 and 7, with the code they check.
3. **Behaviour out of `ipc/`, under today's rules:** the table's first seven rows, and `migrate.progress`.
4. **Chromium's UI into parts:** the table's last four rows, in two commits.
5. **The contract and its generator,** proved on three files that need every form of it: `ad_block` (answers later), `find` (messages and null) and `migrate` (two links).
6. **The other files,** in three commits: `window`, `browser`, `tabs`, `canvas`, `splits`, `groups` and `media`; then the sidebar's, spaces, profiles, settings, shortcuts and updates; then Chromium's UI and `perf`. Each deletes the hand-written TypeScript it replaces.
7. **Close the old way.** In `boundary-rules.ts`, the name and pairing rules go. New rules, each with its fixture: `ipc/` keeps no field of `State`, only `contract.rs` calls `handle`, `handle_call` or `send` on a web view or the bridge, only `src/renderer/ipc/` touches `wren.invoke` and `wren.on`, and every declared call has a handler. `.agent/traps.md` loses its payload trap and gains the stale-client one.

Offer a structure review after stages 4 and 7.

## Verification

- **Each stage on this Mac:** `bun run check`, `bun run test:ts`, `bun run test:cargo`, `bun run format`. **After stages 1, 5 and 7, on the Windows laptop:** `bun run check` and `bun run test:cargo`, and that `codegen:ipc --check` finds the same client there.
- **Payloads don't change shape by accident.** The serde tests in `src/main/ipc/` stay through stage 6, changed only where a name or an argument's shape changes on purpose.
- **The size of the app and `bun run test:perf`** before stage 5 and after stage 6 (ask first), as `ts-rs` is linked in and every tab update goes through `send`.
- **`bun run test:e2e`** once after stage 4 and once after stage 6 (ask first). Run after stage 5 and after each of stage 6's first two commits: all 236 checks pass, `sidebar-drags` in one command and the other six scenarios in another. In one command the run stops after `sidebar-drags`, at `b1f34ab8` too: the tab the reset leaves (`resetWindow`, `src/renderer/e2e/harness.ts`) says it is loading for 20 seconds or more, to the app and the page alike. Why is not known.
- **The user tries,** after stage 4: the omnibox (a suggestion, a bang, each in a new tab and in the background), ⌃Tab and Escape, ⌘Q twice, ⌘F, a permission prompt, Copy URL's toast, and dragging a tab to a space of another profile. After stage 6: Settings, onboarding, and an import on `wren://migrate`.
