# Windows installer and updater, with Velopack

## Progress and current state

- **Status:** in progress, stages 1, 3 and 4 done on Windows, with stage 2's Mac checks passed and stage 4's partly seen. Stage 5 is done on Windows, on Wren Runtime 0.8.1. Next: close the plan, deferring a dry run to its end on the Mac and what only a real release can show: an upload, a tagged run, a delta from GitHub, Beta's second delta and the full-package fallback.
- **Stage 5, seen on the Windows laptop** (a `--quick` Stable build, installed silently): the install writes `RegisteredApplications`, `StartMenuInternet`, the URL and HTML ProgIDs, `OpenWithProgids` and the notification CLSID, and a silent uninstall removes them all, keeping the state key and `%LOCALAPPDATA%\Wren\`. The user saw the rest of stage 5's list: Wren in Default Apps and Open With, Settings saying Wren is the default once chosen, an `.html` file and a link opening it while closed, one taskbar icon when pinned, a notification with Wren's name and icon whose click after quitting opened Wren, and Wren gone from Default Apps after uninstalling. With the registration removed, `Update.exe apply` to 0.10.1 put it all back. Registering takes about 130 ms, but the update hook takes about 8 s of Velopack's 15 s, as it did before it registered anything: the first start of freshly unpacked files. Watch it on slower machines.
- **Stage 2, seen on the Windows laptop** (one `--quick` Stable build packed as 0.10.0, 0.10.1 and 0.10.2, served with full URLs): the check came 10 s after launch, and the delta downloaded and became the full package in about 85 s. A plain quit installed 0.10.1 without reopening Wren. The user clicked Restart on 0.10.2: it installed, and Velopack opened Wren again. Later, with Beta set in the stored settings (not through Settings), a Stable 0.10.0 copy read `releases.beta.json`, downloaded 0.10.1-beta.1's full package and installed it on quit. Set back to Stable, it read `releases.stable.json` and stayed on the beta. Then About on 0.10.0 with 0.10.1 downloaded said "Nearly up to date! Relaunch Wren to finish updating." Its Relaunch installed 0.10.1 in 6 s, and Velopack opened Wren 24 s after the click with both tabs back, About saying "Wren is up to date" on 0.10.1, and the Update Complete! card. Not seen: the Settings switch itself and the full-package fallback.
- **Stage 3, seen on the Windows laptop:** unset, nothing was signed. With a command that only writes down its arguments, `wren bundle` ran it for the app's 10 files, and `vpk` for 12 of its package's 13 (`Squirrel.exe`, the stub, and the app's, which a real signer would have signed already), then `Setup.exe`.
- **Stage 4, seen on the Windows laptop:** dry runs of 0.10.1 and 0.10.2 (release builds, untagged) each left `Setup.exe`, the full package and the `.json`, and put the manifests back. With no Windows release on GitHub, neither made a delta, so `deltaBetween` was run by hand: 315 KB, made and checked in 34 s, and patching 0.10.1 gave 0.10.2's package byte for byte. A feed built from the two `.json`s as the site would: 0.10.1's `Setup.exe` installed in 15 s, the copy read the feed at its check, downloaded the delta and patched it in 9 s, and a plain quit installed 0.10.2 (4 s for the browser to exit, 10 s to apply). Not seen: a real upload, a tagged run, the delta download from GitHub, Beta's second delta.
- **Commits:** `93b6d01` (Dev's own `bundleId`, which this plan needs), stage 1 `f50d28e`, stage 2 `104b7ff`, stage 3 `dc2ca74`, stage 4 `8b39f6c`, stage 5 `3ba7c67` (and `73b5bac`, which lets only web and file launch URLs through), then a cleanup, `52d3bbb` and `31166d3`, which keeps a check from the channel left from downloading.
- **Found in stage 2:** Velopack 1.2.161 names a downloaded package by its `FileName`, so decision 3's URLs would fail. Upstream's `local_package_path` fixes it, but isn't released. Until it is, `updater/feed.rs` hands Velopack the last part of each name and downloads from the URL. Implementing that source needs the crate's `public-utils` feature.
- **Stage 1, seen on the Windows laptop** (a `--quick` Stable build): `Setup.exe` installed, ran the install hook in 3.1 s, and started Wren from `current\`. The shortcut carries `dev.multibox.wren`. The runtime granted both read capabilities on `current\`. Uninstalling removed the folder, shortcut and uninstall entry, and kept `%LOCALAPPDATA%\Wren\`. Not seen: the taskbar with Wren pinned.
- **Found, not caused by this plan:** the network service starts unsandboxed (`--service-sandbox-type=none`), from the uninstalled `Wren\` folder too and with `--enable-features=NetworkServiceSandbox`, a question for Wren Runtime. And a slow exit: after its windows close, the browser process took about 20.6 s to exit in stage 1, about 15 s after its children (5.5 s). In stage 2, on a profile with no tabs, it took 2.9 to 3.7 s. Watch for it on a profile in use, since a relaunch for an update waits on it.
- **On the Mac** (separate Dev bundles): `bun run check`, `bun run test:cargo` and `bun run format` passed. a local Sparkle feed offered 0.10.1 to 0.10.0. Restart installed it and reopened Wren with the tab and sidebar back, and a plain quit installed it without reopening. A `publish --dry-run`, stopped by the user, found the five releases, signed, notarised and stapled the app, and made the zip and a checked delta from 0.10.0; the rest of its deltas, the `.json`, the disk image and the printed entry weren't reached. `open -a` opened an `.html` file and an `https` address; a link from another app and a drop on the sidebar weren't seen. `bun run build` took the manifest's `description` without a warning.

## Goal and non-goals

Before this plan, Windows had no installer and no updater. `wren bundle` makes the `Wren\` folder (about 460 MB), and the Windows `Updater::start` answers `None`, so Settings hides Updates and Check for Updates… is greyed out.

This plan adds:

- a Velopack `Setup.exe` that installs Wren for one user, with no admin prompt, and registers it with Default Apps;
- an updater behind `platform::Updater` that checks a feed, downloads full or delta packages with progress, and installs as Wren quits or relaunches, on Stable and Beta;
- a Windows half of `bun run publish`.

**Not in this plan:** machine-wide installs, MSI and the Microsoft Store; a Windows CI job; the site's feed change, in the wrenbrowser.com repository, of which this plan only says what it must serve; and getting the signing account, which is the user's to do.

## Read first

- `src/main/README.md` and `src/main/platform/README.md`.
- `src/main/updates.rs`, `src/main/platform/updater.rs`, `src/main/platform/macos/updater/mod.rs` (how Sparkle is made to draw nothing), and `src/main/platform/windows/updater/` (the hooks, and the stub until stage 2).
- `src/main/lib.rs` (`run`, `wren::app_main!`) and `src/main/app/channel.rs`.
- `scripts/publish.ts`, `scripts/platform.ts`, `scripts/build.ts`, `scripts/sparkle.ts`, `scripts/deltas.ts` and `scripts/notices.ts`.
- `docs/publishing.md`, and "Windows auto-updater" and "Installer, code signing, and release publishing" in `WINDOWS_CHECKLIST.md`.
- `.wren/runtime/docs/wren-cli.md` ("Bundling on Windows", "Installers and the sandbox's read access") and `.wren/runtime/docs/startup-and-configuration.md` ("App updates on Chromium's About page", "Default browser").
- Velopack's Rust API, from the `velopack` crate's docs: `VelopackApp`, `UpdateManager`, `UpdateOptions`, `wait_exit_then_apply_updates`, channels and deltas.

## Decisions

1. **The install id is `dev.multibox.wren`, read from the manifest's `bundleId`.** Velopack installs to `%LOCALAPPDATA%\<packId>\` and deletes that folder when Wren is uninstalled.
   - **Why not `Wren`:** Wren's data is in `%LOCALAPPDATA%\Wren\` (`Channel::data_folder`), so an id of `Wren` would make uninstalling delete people's data.
   - **It is permanent.** The id names the install folder and the uninstall entry, so it can't change once a release is out.
   - **What people see:** Apps & features shows the title "Wren".
   - **Stable and Beta share the id,** as they share a bundle ID and data on macOS, so moving between them is an update. Dev has its own `bundleId` but is never installed and has no updater, so `bun run installer` refuses `--channel dev`.
   - **Uninstalling keeps `%LOCALAPPDATA%\Wren\`,** as Chrome does by default and as deleting `Wren.app` does on macOS.
2. **Default Apps registration is the runtime's.** Today Chromium registers Wren only when Set as Default Browser is chosen, under Chromium's names (`ChromiumHTM.<hash of the user's SID>`). Uninstalling leaves the entry behind. The hooks call the runtime's new `Wren_WindowsRegisterApp` (from `--veloapp-install` and `--veloapp-updated`) and `Wren_WindowsUnregisterApp` (from `--veloapp-uninstall`), so Wren writes no registry keys of its own. Stage 5 made those calls, through 0.8.1's `wren::windows::register_app` and `unregister_app`.

3. **The site serves the feed, in Velopack's format.** The URL is `https://wrenbrowser.com/updates/windows-x64/`, with the channels `stable` and `beta`. The architecture is in the path, so an arm64 build can get a folder of its own later.
   - **What the updater fetches.** `HttpSource` fetches `<base>/releases.<channel>.json?localVersion=…&id=…&stagingId=…`. The query can be ignored, so static files work.
   - **The site builds both files from `releases.ts`,** as it builds `appcast.xml`. Each is `{ "Assets": [ … ] }`, and each asset has `PackageId`, `Version` (semver, such as `1.2.0-beta.1`), `Type` (`Full` or `Delta`), `FileName`, `SHA1`, `SHA256`, `Size`, `NotesMarkdown` and `NotesHtml` (both can be empty).
   - **`FileName` is the asset's absolute GitHub release URL.** `HttpSource` joins it to the base, so an absolute URL stands as it is. The local copy takes only the last part of the name (`updater/feed.rs`, until Velopack's `local_package_path` is released). So the site needs no redirects.
   - **The entry.** Each release has one, with a `macos-arm64` and a `windows-x64` block, each printed by its half of `bun run publish` (the site's schema, in `docs/publishing.md`, "The feed"). A pulled release gets `pulled: true` and is never deleted.
4. **Updates install only as Wren quits or relaunches.** Set `set_auto_apply_on_startup(false)`, as Sparkle never installs at launch. Otherwise, a launch with an update waiting would extract hundreds of megabytes before any window shows.
5. **`Updater::install_and_relaunch()` becomes `install_as_app_quits(relaunch: bool)`.** Velopack has to be told about a plain quit, which Sparkle handles by itself. It returns nothing, as no caller read the old `bool`. On macOS, `relaunch: false` does nothing. `updates::quit_committed` calls it whenever an update is ready, and passes `relaunch: true` only once `leave_relaunch_to_app` succeeds. If the relaunch can't be taken over, it installs nothing, because Chromium is relaunching the old copy.
6. **Deltas form a chain, one link per release in each feed.** A Velopack delta has no "from" field. `check_for_updates` takes every delta newer than the installed version, up to the newest full release, and applies them in order. A copy five releases behind downloads five deltas, unless the full package is cheaper.
   - **That replaces macOS's three patches.** On macOS, each patch goes straight from one of the last three releases to the new one. Here no release-count limit is needed, as long as every link is in the feed.
   - **Stable feed:** each release's delta is from the previous stable release.
   - **Beta feed:** each release's delta is from the previous release of any kind. So a stable release that follows a beta carries a second delta, made with `vpk delta generate`. This matches macOS's patch from the newest beta.
   - **Pulling a release** removes its `Full` asset from the feed but keeps its `Delta`. The chain then passes through it without installing it. Velopack picks the newest version only among `Full` assets.
7. **Publishing order.** The Mac run tags the release and publishes it as it does today. Then `bun run publish --version X` on the Windows laptop checks out that tag, builds, packs, uploads the Windows files to the same release, and prints its `windows-x64` block for the release's entry in `releases.ts`. Nobody is offered a release until its entry is in `releases.ts`, so the gap between the two runs is safe.
8. **Signing is built in, but nothing is signed yet.**
   - **Configuration.** `WREN_WINDOWS_SIGN_COMMAND`, in `wren bundle`'s form (`{files}` or `{file}`), goes to `wren bundle --sign-command` and to `vpk`'s sign template, as `{{file...}}` or `{{file}}`. So the same command signs the app's files, `Update.exe` and `Setup.exe`.
   - **No timestamp variable.** `wren bundle --timestamp-url` applies only to signing with `--identity`, and `vpk`'s template has none, so the command names its own server (signtool's `/tr`). The user chose this in stage 3.
   - **Unset,** everything builds and publishes unsigned, with no flag. Releases go out unsigned until Wren has more users. The Windows half prints a warning when it publishes unsigned, because SmartScreen warns about an unsigned `Setup.exe`.
   - **Azure Trusted Signing** is the expected service once the user sets up an account.

## Wren Runtime

**In runtime 0.8.1** (breaking for existing Windows installs, which are only development machines):

1. **`Wren_WindowsRegisterApp()` and `Wren_WindowsUnregisterApp(flags)`,** with Rust equivalents. They work before `Wren_Main`, open no window and return quickly. Unregister removes everything register wrote, and the Jump List. It keeps the state key unless a flag says the data is going too, which ours never passes (decision 1).
2. **Only what the manifest lists.** The registration claims exactly `urlSchemes` and `documentTypes`. Wren is offered as a browser only because `urlSchemes` has `http` and `https`. `documentTypes` maps to extensions through `importedTypes` and `exportedTypes` or a built-in list, so ours (`public.html`, `public.xhtml`) gives Open With for HTML only. The user kept it to HTML in stage 5, so Wren doesn't join other file types' Open With lists.
3. **Names keyed on `bundleId`.** The `StartMenuInternet` name, ProgIDs from a short hash of it, the state key `Software\<company>\<bundleId>` (`PreferenceMACs`, `BLBeacon`) and the crash reports' folder all use it. Moving the state key there doesn't reset protected settings (the runtime corrected what it told us). Stable and Beta then share them, as they share a data folder. Default Apps shows `displayName` and the manifest's new `description`. Policies are read from `SOFTWARE\Policies\<company>\<name>`, so `Policies\Multibox Labs\Wren` on every channel.
4. **`appUserModelId`, defaulting to `bundleId`,** the same for every window and profile. Leave the key out: `vpk pack --aumid` passes `bundleId` too.
5. **Notifications.** A CLSID of the app's own, derived from `bundleId`, which register sets up. The shortcut no longer needs a notification ID (the runtime's later answer), so nothing stamps it. Register has to run before the app first does, so Windows shows the app's icon on its notifications: Velopack runs `--veloapp-install` before it starts the app, so the install hook registers. (Velopack's update keeps a property on the shortcut anyway, seen in stage 4.)
6. **Links opened while Wren is closed.** The runtime will make a first launch's URLs and files reach `on_open_urls`.
7. **To adopt it:** rebundle with the new `wren bundle`, add `description` to the manifests, and delete `HKCU\Software\Chromium` and `Software\Multibox Labs\Wren (Dev)` from development machines by hand. Old Stable and Beta builds leave `Wren` and `Wren (Beta)` there too. A build that chose Set as Default Browser also left a second Wren in Default Apps: `StartMenuInternet\<name>.<hash>`, its `RegisteredApplications` value, and `ChromiumHTM.<hash>` and `ChromiumPDF.<hash>` with their `OpenWithProgids` values. Both are gone from the Windows laptop.

**Done on our side:** Dev has its own `bundleId`, `dev.multibox.wren.dev`, and its own data folder, `Wren Dev`.

**Still open:** performance and E2E runs use a Dev build with the data folder `Wren Perf`, so on Windows they share Dev's state key. Its preference hashes are keyed by profile folder name, so a run may reset a Dev build's protected settings. That only affects development machines; raise it with the runtime if it shows.

**Answered** (from the runtime's code, not yet seen on Windows):

- **Hooks run first.** The host's `wWinMain` handles `--type=` children, then `AttemptFastNotify`, which forwards only a launch with no switches. Then it loads `chrome.dll`, whose `ChromeMain` calls `WrenAppMain`. The process singleton forwards to a running copy only inside `Wren_Main`.
  - So `windows_installer_hooks()` runs at the top of `run()` and exits before `wren::run`.
  - Any `--veloapp-*` argument must end there. Past `Wren_Main`, the version argument would reach a running copy's `on_open_urls`.
  - No crash handler starts on that path.
- **Sandbox read access.** `LetAppContainersRunExecutable` checks on every launch and grants access on `current\`, which `MayGrantAccessOn` allows, and grants it again after an update replaces the folder. The install hook grants nothing.
- **Relaunch.** `leave_relaunch_to_app` leaves `kWasRestarted` set, so the copy Velopack starts sees `relaunched` and restores the session. That holds only when the quit came from `relaunch()`, as decision 5 has it. After a plain quit, the next launch is a cold one, as on macOS.
- **Child processes.** Sandboxed children die with the browser's job object. The crash handler holds `Wren.exe` and `chrome_elf.dll`, and exits with the browser (stage 1). Nothing lingering could block an update anyway: before swapping `current\`, Velopack's apply step kills every process still running from the install folder (`force_stop_package`). It then renames with retries, and puts the old folder back if the swap fails (`apply_windows_impl.rs`).

## Where it lands

- **`Cargo.toml`:** `velopack = "=1.2.161"`, with `public-utils` for `feed.rs`, under `[target.'cfg(target_os = "windows")'.dependencies]`, the newest stable release, pinned to `vpk` 1.2.161, as the two must match. `vpk` is a .NET tool, so building the installer needs the .NET 8 SDK. `platform/README.md`: "A platform's crates stay in its folder".
- **`src/main/platform/windows/updater/`,** replacing `updater.rs`. `platform/README.md`: "Each platform's implementation, under the same name in the platform's folder". It has these files:
  - `mod.rs`: `Updater` over `UpdateManager`.
    - **Threads.** Blocking calls run on a worker thread, and results come back through `wren::post_to_main_thread`.
    - **Checks.** 10 s after start, then daily, by `MainThread::after`. An update downloaded in an earlier run shows as ready at start.
    - **Channel.** `ExplicitChannel` comes from `UpdaterOptions::beta`.
    - **When it's `None`.** `start` answers `None` when `UpdateManager::new` fails because the copy isn't installed, which a Dev build never is. That keeps `bun run build` output updater-free, as it is today.
    - **Feed.** The URL is a constant, with the `WREN_UPDATE_URL` environment variable to test against a local feed.
  - `feed.rs`: decision 3's feed, until Velopack names local packages by the last part itself.
  - `hooks.rs`: the install, update and uninstall hooks. Install and update call `wren::windows::register_app`, uninstall `unregister_app(false)`, and they touch nothing else of the registry. A failure is logged, as Velopack goes on regardless.
- **`src/main/platform/updater.rs`:** `install_as_app_quits` (decision 5), and `windows_installer_hooks()`, prefixed as a Windows-only hook. A hook's launch ends inside it, and macOS's does nothing. `src/main/lib.rs` `run()` calls it first. Remove the `expect(dead_code)` attributes on `UpdaterState` and `UpdaterOptions`, which then fail as intended.
- **`src/main/updates.rs`:** `quit_committed` per decision 5. Nothing else changes, as Settings, About and the update card already work from `UpdaterState`.
- **`scripts/velopack.ts`:** installs the pinned `vpk` and runs `vpk pack`, as `scripts/sparkle.ts` does for Sparkle. Its `pack` options:
  - `--packId` from the manifest's `bundleId`, the version, `--packDir Wren` and `--mainExe Wren.exe`;
  - `--channel stable` or `beta` (decision 3), the icon, the shortcuts and `--aumid` from `bundleId`;
  - the sign template from `WREN_WINDOWS_SIGN_COMMAND` when it is set (decision 8);
  - `--runtime win-<arch>`, as `vpk` takes the app for x86 otherwise, and `--noPortable`. `vpk` accepted the app without `--skipVeloAppCheck`.
  - No `--icon` yet: it takes an `.ico`, and `branding/win/` has only PNGs, so `Setup.exe` has Velopack's icon. The shortcuts take `Wren.exe`'s.
  - Velopack's licence reaches the notices through `crates()`, as the `velopack` crate's. `Update.exe` is the same project under the same licence.
- **`scripts/installer.ts`, `bun run installer`:** makes `Setup.exe` and the packages from a built `Wren\` folder, as `bun run dmg` makes the disk image from `Wren.app`.
- **`scripts/publish.ts`:** the entry, with the checks both halves need, and `scripts/publish/release.ts` for what they share (the version, the releases out, writing the version in). `scripts/publish/macos.ts` and `scripts/publish/windows.ts` hold the halves, so neither reads the other's tools. Windows writes `Wren-<version>-windows-x64.json`, its block for the site (`setup`, `full`, `deltas` with `from`, each with its file name, hashes and size), with the architecture in the name as decision 3 has it in the URL. The site works out the feeds and adds the URLs and Velopack's other fields. The Mac's `Wren-<version>.json` keeps its fields, as `deltas.ts` reads older releases' copies, and the Mac prints its entry from it.
  - **The Windows half** checks out the tag in this checkout (the user chose this over a worktree). A dry run before the tag builds with the version written in, as the Mac's does. Each delta starts from the release before it with Windows files, so a skipped Windows half leaves no gap. A delta that can't be made stops the run, where the Mac's goes on without it: Velopack applies every newer delta without checking its base (`create_delta_update_strategy`).
- **`scripts/build.ts`:** pass `WREN_WINDOWS_SIGN_COMMAND` (`platform.ts`'s `windowsSignCommand`) to `wren bundle` as `--sign-command` on Windows, and refuse it with `--identity`.
- **Docs:** Windows sections in `docs/publishing.md` (setup, publishing, testing an update locally) and the `vpk` prerequisite in `docs/development.md`. Tick the `WINDOWS_CHECKLIST.md` items as each stage lands.

## Stages

1. **An installer.**
   - Add `velopack`, `windows_installer_hooks()` with hooks that do nothing yet (their `TODO(Wren Runtime)` comments, decision 2), `scripts/velopack.ts`, `bun run installer`, and Velopack's licence.
   - Commit: `feat: build a Windows installer with Velopack`, with this plan.
   - Ends with: `Setup.exe` installs to `%LOCALAPPDATA%\dev.multibox.wren\` with a Start menu shortcut. Wren runs from it, and uninstalling keeps `%LOCALAPPDATA%\Wren\`.
2. **The updater.**
   - Add `platform/windows/updater/`, decision 5's interface change on both platforms, and the local-feed test in `docs/publishing.md`.
   - Commit: `feat: update Wren on Windows`.
   - Ends with: a local feed offers a newer build, Settings and the card show its progress, and Restart installs it. A plain quit installs it too. Choosing Beta takes a beta, and choosing Stable never goes back.
3. **Signing, switched off.**
   - `scripts/build.ts` and `scripts/velopack.ts` take `WREN_WINDOWS_SIGN_COMMAND` (decision 8). Document it in `docs/publishing.md`.
   - Commit: `feat: sign Windows builds when a sign command is set`.
   - Ends with: unset, builds are unsigned as before. Set to a command that only logs its arguments, it is run for the app's files, `Update.exe` and `Setup.exe`.
4. **Publishing.**
   - Split `publish.ts` and add the Windows half (decision 7), which writes `Wren-<version>-windows.json` and warns when unsigned. Add the publishing docs.
   - Commit: `feat: publish Windows releases`.
   - Ends with: `bun run publish --version X --dry-run` on the Windows laptop leaves `Setup.exe`, the full and delta packages and the `.json` in `target/publish/`, and they install and update from a local feed.
5. **Wren Runtime's release.** Waits for it, and closes the plan.
   - Move to the release and do "To adopt it" under "Wren Runtime". Replace every `TODO(Wren Runtime)`: register on install and update, unregister on uninstall. `documentTypes` stays HTML only (item 2 under "Wren Runtime").
   - Commit: `feat: register Wren with Windows on install`.
   - Ends with: no `TODO(Wren Runtime)` left in the code. A fresh install is listed in Default Apps and Open With, and choosing it there makes `default_browser_state` say yes. An `.html` file opens in Wren, a link clicked while Wren is closed opens, and a pinned Wren shows one taskbar icon. Clicking a notification after quitting opens Wren. After uninstalling, Wren is gone from Default Apps.

## Verification

- **On the Windows laptop, every stage:** `bun run check`, `bun run test:cargo`, `bun run format`.
- **Stage 2, on the Mac:** the same checks, because `macos/updater/` changes, plus Check for Updates… against a local Sparkle feed.
- **Unit tests:** the quit decision in `updates.rs`, Velopack's progress as a fraction, and `feed.rs`'s file names. Stage 4's: Velopack's own check takes `1.2.0-beta.10` over `1.2.0-beta.9` and a release over its betas (`updater/mod.rs`), and which releases each Windows delta starts from (`scripts/publish/windows.test.ts`).
- **The user tries,** as each stage allows: install, run, quit, update and uninstall; an update that is a delta and one that is the full package; switching to Beta and back to Stable; and stage 5's list.
- **Unverified until tried:**
  - whether a delta applied to the wrong base fails cleanly and falls back to the full package. Decision 6 relies on the chain being whole.
