# The main process

This page says where code in `src/main/` goes. Read it before you add a file, a function or a field of `State`. Each folder here has a `README.md` that says what belongs in it. [AGENTS.md](../../AGENTS.md) has the project's other rules.

## Three kinds of module

1. **The core, `app/`.** The app's state (`State`), startup and Wren Runtime's callbacks. A callback finds the part an event is for and calls it. The core decides nothing a part could.
2. **Parts.** One for each thing Wren does that a person who uses it would name, or for small things of one kind. A part holds Wren's behaviour for its thing. That is its rules, its state and the actions anything may ask of it.
3. **Layers.** How a part reaches what is outside the main process. There are five, and no others.

| Layer                             | What it reaches                                                                 |
| --------------------------------- | ------------------------------------------------------------------------------- |
| [`ipc/`](ipc/README.md)           | Wren's own pages, through the calls they make and the messages they get         |
| [`menus/`](menus/README.md)       | The native menus, which are the main menu, the app icon's and the context menus |
| [`db/`](db/README.md)             | What Wren keeps on disk                                                         |
| [`pages/`](pages/README.md)       | `wren://`, which it serves                                                      |
| [`platform/`](platform/README.md) | The operating system, behind an interface                                       |

| Part                                  | Its thing                                                                                                                      |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| [`windows/`](features/windows/README.md)       | The windows that hold Chromium's Browsers, Mini Wren among them                                                                |
| `spaces.rs`                           | The spaces. Finding the one a window opens on, making, changing, ordering and deleting them, and what follows a change to them |
| [`sidebar/`](features/sidebar/README.md)       | The sidebar. Its saved state, and what a drop or an item's menu does                                                           |
| [`tabs/`](features/tabs/README.md)             | What Wren does to a Browser's tabs, and what each tab is                                                                       |
| [`pins/`](features/pins/README.md)             | Favourites and pins, and the tabs open for them                                                                                |
| [`peeks/`](features/peeks/README.md)           | The peeks, the tabs another tab opens in front of it until they are closed, expanded or split                                  |
| [`profiles/`](features/profiles/README.md)     | Making, renaming and deleting a profile, and what every profile follows                                                        |
| `omnibox.rs`                          | The omnibox. When it opens and closes, and where what is chosen in it opens                                                    |
| `tab_switcher.rs`                     | The tab switcher. The keys that open it, turn it and end it                                                                    |
| `quit_warning.rs`                     | Warn Before Quitting. Which window asks, and what its answer does                                                              |
| [`popovers/`](features/popovers/README.md)     | Chromium's popovers that Wren draws itself, such as toasts, the find bar and permission prompts                                |
| `page_info.rs`                        | Page info. What its menus and buttons do                                                                                       |
| [`downloads/`](features/downloads/README.md)   | The downloads the shelf and the Library list                                                                                   |
| [`settings/`](features/settings/README.md)     | The Settings window, what follows a change to the settings, and whether Wren is the default browser, which it shows            |
| [`shortcuts/`](features/shortcuts/README.md)   | The keys Wren runs, and the user's choice of them in Settings                                                                  |
| [`commands/`](features/commands/README.md)     | Main-menu and shortcut commands, their typed IDs, front-window enablement and dispatch                                         |
| `updates.rs`                          | Wren's own updates. Checks and downloads, shown in Settings, Chromium's About page and each window's update card               |
| `onboarding.rs`                       | The onboarding window, and starting the app once the user is through it                                                        |
| [`extensions/`](features/extensions/README.md) | The extensions Wren ships, which profiles get them, and the buttons of the user's own                                          |
| [`import/`](features/import/README.md)         | Bringing things over from another browser                                                                                      |
| [`analytics/`](features/analytics/README.md)   | What Wren counts and sends, and its crash reports                                                                              |
| `clipboard.rs`                        | The links Wren copies. One copied off the record stays out of clipboard history                                                |
| `perf.rs`                             | The runs of the app its own page drives, which `bun run test:perf`, `bun run test:e2e` and `bun run shots` start               |

## Where a piece of code goes

Ask these in order, and stop at the first yes.

1. **Is it the app's state, startup, or the hand-off of a Wren Runtime callback or a main menu command?** It goes in `app/`.
2. **Does it exist only to talk to something outside the main process?** That is telling a page, reading its call, listing a native menu, reading or writing what Wren keeps on disk, serving `wren://`, or reaching what differs by platform. It goes in that layer, in the file of the part it carries.
3. **Otherwise it is behaviour.** It goes in the part it is about. When it is about two parts, it goes in the one whose rule it applies. A drop into the pins is the sidebar's to decide and the pins' to carry out.

To tell 2 from 3, ask whether the code would still be needed if the same thing were asked another way, by a menu, a key, Chromium or startup. If it would, it is behaviour, and the layer calls the part for it.

Reading another browser's files is `import/`'s behaviour, and sending what Wren counts is `analytics/`'s, so neither is a layer.

Wren Runtime is not a layer. Every part calls it, and where it does something the same way on every platform, code that calls it is behaviour, even when what it reaches is the system's. `clipboard.rs` writes the system clipboard through `MainThread::write_clipboard`, and is a part. `platform/` holds what differs by platform, so that no part has to ask which one it runs on. Where a platform replaces Wren Runtime's version of something with its own, as Windows does with context menus, the interface goes in `platform/`, and the other platforms' implementations call Wren Runtime.

Code that fits no folder's README is a new part. Don't stretch a part to hold it.

## Which way calls go

1. A part calls other parts, and any layer. An action that saves calls `db/`, and one that tells every window calls `ipc/`.
2. `ipc/` and `menus/` call parts, as that is how a page or a menu asks for something. `ipc/` also calls `menus/`, to show the menu a page asks for. `menus/` never calls `ipc/`. Both may read `db/` for what they list, and call `pages/` and `platform/`.
3. `db/`, `pages/` and `platform/` call no part and no other layer. They may use the core's `app::channel`, which says which build this is, `app::strings`, the UI's text, and `app::main_thread`, which carries main-thread values across worker threads.
4. No layer calls the core. Layers use only its `State`, `strings`, `channel` and `main_thread`, as a layer that calls the core makes the two need each other.

`scripts/check/boundaries.ts` (run by `bun run check`) enforces rules 3 and 4, checks that `menus/` never calls `ipc/`, and checks that each file of `ipc/` but its own declares its calls and messages in a `contract!`, handles or sends each one, and leaves the web view to `contract.rs`. Read any new `use crate::` line against the rest in review.

## Code for one platform

On a Mac, `bun run check` never compiles code that only Windows builds, and the reverse. So code for one platform lives in one place, `platform/`'s folders, where each platform answers the same calls, and nothing else needs to ask which platform it runs on.

1. **Only `platform/`'s folders have a platform's `cfg`,** apart from the crate's entry points (`main.rs`, `lib.rs`). A part that behaves differently by platform asks `platform/` for the difference, such as `platform::SETTINGS_WINDOW_SIZE` or `platform::HAS_MAIN_MENU`. `platform/README.md` says how the folders are laid out.
2. **`cfg!()` may choose between two values that both compile everywhere,** as `shortcuts::Platform::CURRENT` does, where `platform/` can't be reached (`pages/`) or the choice is a part's own rule. Tests then cover both.
3. **A build's `cfg`, such as `debug_assertions` or `test`, may go anywhere.** Every machine compiles both builds.

`scripts/check/boundaries.ts` checks rule 1.

## Rules for layers

1. **A layer translates.** A handler in `ipc/` reads the call, finds the window and its Browser, calls one action of a part, and answers. A file in `menus/` lists a menu and hands what was chosen back to whoever asked for the menu. A layer holds no step that a part's action would also need. When a menu or a key needs what a page already does and has to copy it out of a handler, the handler holds a part's code. A handler may call Wren Runtime itself when that one call is the whole action, as `tabs.activate` calls `BrowserTab::activate`.
2. **Chromium's own UI is a part too.** Where Wren's page draws something Chromium decides, such as the omnibox or the find bar, what Wren does about it is a part's, and `ipc/` only carries it. A Wren Runtime callback asks the part, never `ipc/`, so what it decides is where a menu or a key can reach it.
3. **A layer's own files are few.** Beside the files that carry a part, `ipc/` has `mod.rs`, `contract.rs`, `page.rs` and `told.rs`, and `menus/` has `mod.rs`. A file a layer needs beyond these is a sign that it holds a part's code.

## Rules for parts

1. **A part is named as the UI names its thing,** in snake case, such as `mini_wren` or `downloads`. Not for an idea in the code. A name nobody can guess hides what the folder holds. Small things of one kind share a part named for the kind, when Wren hears of them all in the same way and they share code for it, as toasts, the find bar and permission prompts do in `popovers/`. Something that only looks alike, or has a part already, stays out.
2. **A part is one file until it needs two, then a folder** with a `mod.rs` that says what the part holds and lists its files. Don't make a folder of one file.
3. **A part goes inside another only when it is a kind of it** and shares its code. Mini Wren is a kind of window, so it is `windows/mini_wren/`. Spaces and pins are a kind of nothing else, so they are parts at the top.
4. **An action is a function of its part's module,** called as `part::action(state, …)`, as `pins::close` and `spaces::delete` are. The call then names the part, and a function in the wrong file reads wrong where it is called. No file but `app/mod.rs` gives `State` a method. A method reads the same at its call wherever its file is, so one in the wrong file shows nowhere.
5. **A part's actions are what anything asks.** A page, a menu and Chromium all call the same action, so the action holds everything that follows from it, such as saving, telling every window and counting.
6. **A part's state is the part's.** What a part keeps between calls is one struct in the part and one field of `State`, as `Updates`, `Analytics`, `Windows` and `DevTools` are. `State` then lists the parts, not their fields.
7. **An action counts what a person asked for, once.** Where an event names who asked, the action takes it as an argument, as `tabs::open` takes a `TabFrom`. A step the app takes for itself counts nothing. Where one function is both, the action a person asks for is a function of its own that calls the step and counts, as `windows::switch_space` calls `show_space`. An event counted in a layer is counted from the page and not from the menu, or twice.
8. **`windows/` is the windows that hold Chromium's Browsers.** A window that shows only a page of Wren's holds no Browser. It belongs to the part it is for, built on `platform::PageWindow`, as the onboarding window is `onboarding.rs`'s.

## Rules for the core

1. `app/mod.rs` holds `State`, startup and derived `PageWindow` queries. `app/callbacks.rs` holds Wren Runtime's callbacks. `app/channel.rs` says which build this is. `app/main_thread.rs` carries main-thread values across worker threads. `app/strings.rs` is the UI's text, which `scripts/generate/strings.ts` generates from `src/strings/`.
2. A callback hands off. It may find the window or the Browser an event is for, and call several parts in turn. A test of the app's state that picks what happens is a rule, and a rule is a part's. Move it to the part, and have the callback call it.
3. What must wait until Chromium's call is over waits in the part. `popover`, `context_menu`, `fullscreen`, `quit_prompt` and `quit_committed` run while Chromium waits, and a change to a Browser, a tab or a popover fails there (`.wren/runtime/AGENTS.md`). The part's function answers at once and puts that work off with `MainThread::later`.
4. Main-menu commands enter `commands/` one way. They come through Wren Runtime's menu callback, or, on a platform with no menu bar, through the main menu's popup in `menus/`, which calls `commands::menu_command`. A command then runs the same however it was chosen.
