# Developing Wren

This page is for working on Wren Browser. It covers how Wren is built, running it from source, the checks, the build channels, the app's own `wren://` pages, the UI's text, the generated code, the data the app bundles, the sidebar's performance budget, the end-to-end test suite, and the website's screenshots. [AGENTS.md](../AGENTS.md) has the project's conventions.

## How Wren is built

Wren Browser is built on Wren Runtime, a library that wraps a prebuilt Chromium. The main process is written in Rust. It owns the windows, the profiles and what Wren keeps of its own, and calls Wren Runtime for everything Chromium does. Wren's interface, such as the sidebar, the omnibox and the dialogs, is React pages at `wren://`, styled with Tailwind CSS. They call the main process through pairs of IPC modules, one in Rust and one in TypeScript.

| Path            | What lives there                                                                                                                                         |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `src/main/`     | The main process. [Its README](../src/main/README.md) says where its code goes, and each folder has one of its own                                       |
| `src/renderer/` | The interface ([its README](../src/renderer/README.md)): `pages/`, `features/`, `components/`, `stores/`, `hooks/`, `ipc/`, `utils/`, `e2e/` and `perf/` |
| `scripts/`      | Running, building, checking and publishing                                                                                                               |

## Run from source

You need Bun, Rust 1.89 or later (with the `rustfmt` and `clippy` components), and Wren Runtime's `wren` command on your `PATH`:

- **macOS (Apple silicon):** install `wren` once with:

```sh
curl -fsSL https://wrenbrowser.com/runtime/cli/install.sh | sh
```

- **Windows (x64, Windows 10 or later):** install Visual Studio (or Build Tools for Visual Studio) with the C++ desktop workload and CMake (for bundled `rusqlite` and `aws-lc-sys`), then install `wren` once in PowerShell with:

```powershell
irm https://wrenbrowser.com/runtime/cli/install.ps1 | iex
```

Then install the packages and start Wren:

```sh
bun install
bun run dev
```

`bun run dev` installs the version of Wren Runtime the app's manifest names, starts Vite on port 5173 and launches Wren (`Wren.app` on macOS, `Wren\Wren.exe` on Windows), which loads its interface from Vite. Changes to the interface show at once. Restart it after changing Rust code. Ctrl-C stops both.

To see the interface as another platform draws it, add `--platform windows` or `--platform macos`. Only the pages change: their styles, layout, shortcut labels and window buttons. The menus, the window itself and everything else in Rust stay your own platform's, so check a change on the real one too.

To build the app with its interface inside, in the repository root (`Wren.app` on macOS, `Wren\Wren.exe` on Windows):

```sh
bun run build
```

`bun run start` builds it and opens it. Both make an optimised build, and take:

- `--debug` for a debug build.
- `--quick` for a build for your own use, optimised a crate at a time rather than across them. It builds in seconds rather than a minute, but is larger and a little slower.
- `--channel stable|beta|dev` for a channel.

On Windows, `bun run installer` then packs a Stable or Beta `Wren\` folder into `target/publish/`: the installer `dev.multibox.wren-<channel>-Setup.exe`, its full update package, and the channel's feed. It installs Wren for your user only, into `%LOCALAPPDATA%\dev.multibox.wren\`, and registers it with Windows from the manifest: as a browser in Default Apps, in Open With for HTML files, and for notifications. An update registers it again, and uninstalling removes the registration and keeps Wren's data. It packs with Velopack's `vpk`, which it installs into `Frameworks/vpk` the first time, so it needs the .NET 8 SDK (`winget install Microsoft.DotNet.SDK.8`).

```sh
bun run build --channel stable
bun run installer
```

## The checks

Run them before every commit:

```sh
bun run check
```

It writes the generated modules that aren't kept in git (`bun run codegen strings cn`), then checks that something reads each of the UI's strings (`scripts/check/strings.ts`), that what Wren restyles on Chromium's own pages is still in the Chromium it runs (`scripts/check/chrome-pages.ts`), that React Compiler compiles every component and hook of the renderer's features, controls, stores and hooks (`scripts/check/compiler.ts`), and that platform, UI, import and IPC boundaries hold (`scripts/check/boundaries.ts`). Then it runs `cargo clippy --all-targets -- -D warnings`, which fails on any warning, checks that the pages' side of the IPC is as `src/main/ipc/` declares it (`bun run codegen:ipc --check`), and runs TypeScript's type checker. Clippy compiles only the platform it runs on, so code for one platform is checked only there. `bun run format` formats the repository with Prettier and rustfmt.

`bun run check` compiles the Rust unit tests and type checks the TypeScript unit tests, but doesn't run them. To run the TypeScript unit tests (which need no Wren Runtime):

```sh
bun run test:ts
```

To run the Rust unit tests:

```sh
bun run test:cargo
```

It runs `scripts/test-cargo.ts`, which generates `src/main/app/strings.rs` and runs `cargo test`. A test binary sits outside the app bundle, so `.cargo/config.toml` sets `DYLD_FRAMEWORK_PATH` to `.wren/runtime` on macOS, and `scripts/test-cargo.ts` prepends `.wren/runtime/runtime` to `PATH` on Windows so the binary finds Wren Runtime's DLLs.

The restyle check matters because a renamed Chromium property breaks nothing visibly. That piece of the page just goes back to Chromium's look, and the check is what names it.

CI (`.github/workflows/ci.yml`) runs `bun run check`, `bun run test:ts` and `bun run test:cargo`, and checks the formatting, on every push to `main` and every pull request.

## Build channels

`bun run build` and `bun run start` take `--channel stable|beta|dev`. The default is `dev`, and `bun run dev` always builds Dev.

```sh
bun run build --channel stable
bun run start --channel beta --debug
```

| Channel | Manifest             | Data folder (`~/Library/Application Support/` on macOS, `%LOCALAPPDATA%\` on Windows) |
| ------- | -------------------- | ------------------------------------------------------------------------------------- |
| Stable  | `wren-app.json`      | `Wren`                                                                                |
| Beta    | `wren-app.beta.json` | `Wren`                                                                                |
| Dev     | `wren-app.dev.json`  | `Wren Dev`                                                                            |

Every channel builds `Wren.app`, so building one channel replaces the last. Stable and Beta are one app, with the bundle ID `dev.multibox.wren` and shared browsing data. Dev is an app of its own, `dev.multibox.wren.dev`, with its own data, so macOS treats a Dev build as a separate app and asks it for permissions separately.

Stable and Beta keep the key that encrypts cookies and saved passwords in the login Keychain, as "Wren Safe Storage". Dev keeps a fixed key in memory instead. A local build is signed ad hoc, and its signature changes with every build, so a local Stable or Beta build asks for the Keychain again each time it's rebuilt. Use Dev unless you're testing a channel.

Passkeys need the entitlement `com.apple.developer.web-browser.public-key-credential`, which Apple grants only through a provisioning profile. Every manifest asks for it. Stable's and Beta's name `branding/wren.provisionprofile`, the profile made for the Developer ID that signs releases, and Dev's names none, as that profile is for another bundle ID. A build signed ad hoc leaves out the profile and the entitlement, as `wren bundle` prints, and passkeys don't work in it. To try them locally, sign with your Apple Development certificate, and pass a development profile made for it and the build's bundle ID (`dev.multibox.wren.dev` for Dev, the default):

```sh
bun run build --identity "Apple Development: …" --provisioning-profile .local/dev.provisionprofile
```

`bun run dev` bundles with `--incremental`, which only signs ad hoc, so it can't embed a profile.

Each manifest names the app's display name and icon. The build script sets `WREN_CHANNEL` at compile time, and `src/main/app/channel.rs` picks the data folder, the Keychain item and Chromium's branding from it. The icons are `branding/mac/<channel>.icon`, and `branding/win/<channel>.png` on Windows, with a PNG logo of each in `branding/common/` for Chromium. When you change an icon, export its PNG again at 256 pixels or larger.

## The app's own pages

Wren's interface is pages at `wren://`, such as `wren://ui/`, the browser window's own page. A built app serves them from inside its executable, where `build.rs` embeds them, so the app's code signature covers them. `bun run dev` keeps the same `wren://` addresses, but the app fetches the pages from Vite, at the address in `WREN_DEV_URL`. Release builds leave the dev server's code out and ignore that variable.

To add a page:

1. Make `src/renderer/pages/<name>/` with an `index.html` and a `main.tsx` that calls `boot`, as the other pages do. Vite finds it by its folder.
2. Add a `Page` for it in `src/main/pages/mod.rs`, and put it in `PAGES`. The build fails until you do. The `Page`'s fields say what the page may do, such as call the app, show tabs, or open in a tab from a typed address.

## The UI's text

Every string Wren shows a person is in `src/strings/en/`, one JSON file a feature, with `common.json` for words that mean the same thing wherever they show, such as Back and Skip. A file is an object of groups, and a group an object of keys:

```json
{
  "bring": {
    "title": "Choose what comes over",
    "body": "From {browser}. It all stays on this Mac."
  },
  "notes": {
    "pinned": { "one": "{count} was pinned already.", "other": "{count} were pinned already." }
  }
}
```

A placeholder is `{name}`. A plural is an object of `one` and `other`, and English picks `one` when the count is 1. Keys and placeholders are camelCase.

`bun run codegen:strings` generates a module for each side from the catalog. Neither is kept in git. Vite writes them on every build and dev start, and again when the catalog changes, and `bun run check` and `bun run test:cargo` write them first. A fresh checkout's bare `cargo check` fails until one of these has run.

| Side             | Module                    | A string                                              | With placeholders                                       |
| ---------------- | ------------------------- | ----------------------------------------------------- | ------------------------------------------------------- |
| The renderer     | `src/renderer/strings.ts` | `strings.onboarding.bring.title`                      | `strings.onboarding.bring.body({ browser })`            |
| The main process | `src/main/app/strings.rs` | `strings::onboarding::bring::TITLE`, a `&'static str` | `strings::onboarding::bring::body(browser)`, a `String` |

In the renderer, a placeholder may take a React node, and the function then returns a node. In the main process, the arguments come in the order the English text names its placeholders, and a plural's count is a `usize`.

`bun run check` fails on a catalog it can't read, a plural without both forms or with different placeholders in each, and a key nothing under `src/` reads. It looks for each key by its whole path from `strings`, so write the whole path, and never destructure `strings` or `use` a module inside it.

## Generated code

`bun run codegen` writes every module Wren is built from that is generated, and `bun run codegen:<name>` writes one generator's:

- `codegen:strings` writes the modules that read the UI's text, from `src/strings/en/`.
- `codegen:cn` writes `cn`'s class-merging tables, from `src/renderer/utils/cn.config.ts` and `src/renderer/index.css`.
- `codegen:ipc` writes the pages' side of every call and message, `src/renderer/ipc/client.ts` and, for `wren://` pages in tabs, `src/renderer/ipc/relay.ts`, from the `contract!` declarations in `src/main/ipc/`.

The first two are not kept in git, and the commands that need them run them first, so you rarely have to. The IPC client is kept in git, as writing it compiles the main process and so needs Wren Runtime. After you change a declaration or a type it names, run `bun run codegen:ipc` and commit the client with it. `bun run dev` runs it too, and `bun run check` fails if the client is out of date.

`scripts/generate/index.ts` lists the generators.

## Bundled data

Two commands update data in the repository for the next build:

- `bun run sync-bangs` refreshes the omnibox's bangs from Kagi's list.
- `bun run sync-ublock` downloads the latest uBlock Origin, takes the `update_url` out of its manifest and packs it into `extensions/uBlock0.crx` with Wren's key, so that it changes only with the app. It writes the version to `extensions/uBlock0.json`. It needs the key at `.local/ublock.pem`, or at the path in `WREN_UBLOCK_KEY`. The key decides the extension's ID, so a package made with any other key is refused. Pass `--version <version>` for another release.

## Notices

`bun run build` and `bun run dev` write `dist/LICENSES`, which the app carries in its Resources folder. It holds Wren Browser's licence, Wren Runtime's `LICENSES` folder with Chromium's notices, and `third-party.txt`. That file has the licences of uBlock Origin, Sparkle, Kagi's bangs, and the Rust crates and npm packages the app is built from. `scripts/bundle/notices.ts` writes it. When a crate or package ships no licence file, `scripts/bundle/notices.ts` takes its repository's from `scripts/bundle/licences/`, and names it there.

## The sidebar's performance budget

```sh
bun run test:perf
```

It builds an optimised Dev `Wren.app`, opens 200 tabs on a data folder of its own, and measures the sidebar against the budgets in `src/renderer/perf/budgets.ts`. It fails when one is missed. Selecting a tab is budgeted in frames of the display the run is on: the time until the page hears the app's answer, then two frames. `--tabs <n>` and `--seconds <n>` change the load, `--no-build` runs the `Wren.app` already there, and `--manual` hands you the window and prints each slow frame until you quit. `--background` opens the app behind your windows so you can keep working. A run keeps drawing while its window is covered, but its frames may not come quite as they do in front, so run it in front, and leave it there, for a figure to rely on. `--only still` or `--only busy` leaves out the other group of scenes below, for a shorter run while you work on one.

Before it opens the 200 tabs, the run plays scenes with the window's tabs still, in `src/renderer/perf/still-scenes.ts`: the window left alone, gliding between spaces, the sidebar hidden and floating, a split's divider dragged, a page loading, and `wren://migrate` in front. For each scene it prints the frames it drew and dropped, and the share of a core each of Wren's processes used (`scripts/run/usage.ts`): the main process, the GPU, the interface's page, the tabs' pages and the rest. With the 200 tabs open, it plays the scenes whose cost grows with how many there are, in `src/renderer/perf/busy-scenes.ts`: gliding between spaces again, opening the omnibox and typing in it, pinned pages whose titles keep changing, and closing tabs. A frame's `work` is how long it kept the page's main thread, which rises long before a frame is dropped. Add a scene to either for work you make cheaper, run by `scene` (`src/renderer/perf/marks.ts`), and compare the figures before and after on a machine that is otherwise quiet, as Spotlight or a backup running alongside raises every figure.

Two flags show where a scene's time goes. Both build the pages unminified, so what they name keeps its name:

- `--trace` records Chromium's trace over every scene, by its DevTools port, 9333 (`scripts/run/trace.ts`). For each scene it prints what the interface's main thread spent its time on, such as restyling and how many elements each restyle touched, the functions its script spent it in, from V8's samples (`scripts/run/cpu-profile.ts`), and what the main process ran. It keeps the trace in your temporary folder as `wren-perf-trace.json`, which Chrome's Performance panel opens.
- `--renders` counts what React renders (`src/renderer/perf/renders.ts`), and prints for each scene the renders in all and the components that rendered most, which shows a component drawn again for changes it doesn't show. It counts each context whose value changed too, as each change has React look through everything under it for what reads it.

## End-to-end tests

```sh
bun run test:e2e
```

It builds an optimised Dev `Wren.app` and opens it on an isolated data folder, behind your windows, so you can keep working. The UI page then drives real browser flows against local Bun HTTP servers and checks the resulting app state and DOM invariants:

- `sidebar-drags`: sidebar drags, context menus, multi-select, folders, favourites and cross-space moves (also runnable alone with `bun run test:drags`).
- `peeks`: opening peeks from pins, keeping the back tab behind the peek, closing, expanding to a tab, splitting beside the back tab, and a peek that returns to its pin's site taking the pin's tab's place.
- `spaces`: creating, switching, renaming and deleting spaces while isolating each space's tabs and pins.
- `omnibox-find`: querying open tabs and bangs in the omnibox, closing it on a New Tab page without reopening, and counting and stepping matches in Find in Page.
- `downloads`: triggering a real streaming download into a temporary run folder, checking the progress indicator, shelf and download history.
- `window`: maximising the window and restoring it, and what the app says of it when asked and as it changes.
- `layouts`: changing Layout Mode with no page taken out or loaded again, and a stack's rows, moving tabs among them, page widths, closing and margins.

Pass `--list` to print the available scenarios, `--scenario <name>` (repeatable) to run specific scenarios, `--quick` to build Dev `Wren.app` with `--quick` for faster iteration, and `--no-build` to run the `Wren.app` already built.

After every step, each open tab must have a row in a sidebar, and no pin may be open in two spaces at once. A tab that is open and drawn nowhere fails the check that left it so.

The scenarios live under `src/renderer/e2e/scenarios/` and are catalogued in `src/renderer/e2e/catalog.ts`. The runner loads lazily through dynamic `import()` only when an E2E run is active, and Stable and Beta builds leave the perf and E2E chunks out of `dist/renderer/` altogether. A step checking behaviour that a later change will fix can set `fails` with the reason: the run passes while that step fails, and fails once it passes so the mark comes off with the fix.

## The website's screenshots

```sh
bun run shots
```

It takes the pictures of Wren the website shows, on macOS. It builds a Dev `Wren.app` and opens it once for each shot, on an isolated data folder. Six load their pages at once behind your windows, then each comes to the front in turn for its picture. Leave the Mac alone until it ends, as a click elsewhere takes Wren out of use in the picture. Each shot opens real sites with the ad blocker on, so it needs a connection, and a page can look different the next time.

Before the first run, install `cwebp` (`brew install webp`), turn on Screen Recording for your terminal in System Settings, and use a 2x display. With several displays, the shots are taken on the largest 2x one, whichever you are working on.

- `--shot <name>` (repeatable) takes some of them, and `--list` prints the names and sizes.
- `--out <dir>` says where they go, `dist/shots` by default.
- `--no-build` runs the `Wren.app` already built, and `--quick` builds it faster.
- `--at-once <n>` changes how many load at once.
- `--platform windows` draws the pages as they are on Windows, as `bun run dev --platform windows` does, and saves each as `<name>-windows.webp`. The window itself is still the Mac's, so these are for checking the pages and not for the website.

The shots are the entries of `SHOTS` in `src/renderer/e2e/shots/catalog.ts`. To add one, give it a name, its window's size in points, its spaces with their colours, pins and tabs, and the page in front. `state` opens something over the page, such as the Command Bar. A new kind of state is a case in `states.ts` beside it. A site's `scroll` says how far down its page is, and `dismiss` gives what its buttons say that turn cookies down or close a pop-up.

`scripts/shots/devtools.ts` waits until the pages in the picture have loaded their fonts and images. `scripts/shots/capture.swift` then captures Wren's windows and nothing else on the screen, until two captures in a row are the same. A picture keeps every pixel of the Retina display, so it is twice its window's size in points.

## Publishing

[publishing.md](publishing.md) has how a release is made, signed and offered to people.
