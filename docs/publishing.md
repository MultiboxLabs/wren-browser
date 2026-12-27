# Publishing a release

One command builds, signs, notarises and publishes a release of Wren. Run it on the Mac, then on the Windows laptop, which adds Windows' files to the same release ([Publishing on Windows](#publishing-on-windows)):

```sh
bun run publish --version 1.2.0
```

People are offered it once its entry is added to wrenbrowser.com and the site deploys. This page covers the one-time setup, what the command does, versions and channels, and how to test an update before anyone gets it.

## How an update reaches people

1. `bun run publish` builds `Wren.app`, signs it with the Developer ID, notarises it, zips it, and signs the zip with Sparkle's private key. It writes `Wren-<version>.zip` and `Wren-<version>.json`, which holds the signature. It also makes `Wren-<version>.dmg` from the same app, for people downloading Wren for the first time. Updates use the zip, or a much smaller patch from one of the last few releases, as [Delta updates](#delta-updates) describes.
2. They all go on a GitHub release of this repository, tagged `v<version>`.
3. The site lists its releases by hand, in `src/app/releases/releases.ts`, and builds `https://wrenbrowser.com/appcast.xml` and each release's notes page from that list. A release is offered once its entry is in the list and the site has deployed.
4. Every Stable and Beta copy of Wren checks the feed once a day, when Check for Updates… is chosen, and when Chromium's settings open. General shows the result in Settings. With Automatic Updates on, Wren downloads the update in the background and shows the sidebar's card once it's ready. With it off, Settings and the card offer the download. Restarting from either installs it. Quitting installs it without opening Wren again.

Sparkle never shows a window of its own. Wren draws all of it, in `src/main/features/updates.rs` and `src/main/platform/macos/updater/`.

On Windows, a copy installed with `Setup.exe` updates in the same way, with Velopack in place of Sparkle (`src/main/platform/windows/updater/`), from feeds of its own ([Windows updates](#windows-updates)). A copy that wasn't installed, such as a `Wren\` folder from `bun run build`, has no updater.

## One-time setup

The Mac that publishes needs these:

1. **The Developer ID Application certificate,** in the login Keychain. Set `WREN_IDENTITY` to its name as `codesign` shows it:

   ```sh
   security find-identity -v -p codesigning
   ```

   The manifests name `branding/wren.provisionprofile`, the provisioning profile that grants the passkey entitlement, `com.apple.developer.web-browser.public-key-credential`. It's made for this certificate, so a new Developer ID certificate needs a new profile there, made in the Apple Developer account for the bundle ID `dev.multibox.wren`. Without a matching profile, `wren bundle` refuses to sign the app, as macOS wouldn't launch it.

2. **Notarisation credentials,** stored as a `notarytool` profile. Set `WREN_NOTARY_PROFILE` to the profile's name. With an App Store Connect API key, from Users and Access, then Integrations, then App Store Connect API:

   ```sh
   xcrun notarytool store-credentials wren-notary \
     --key AuthKey_ABC123XYZ.p8 --key-id ABC123XYZ --issuer <issuer-uuid>
   ```

   Leave out `--issuer` for an individual key. An Apple ID with an app-specific password works too. Run `store-credentials` with no other flags, and it asks for them. Check the profile with `xcrun notarytool history --keychain-profile wren-notary`.

3. **Sparkle's private key,** in the login Keychain under the account `wren`. To move it to a new Mac, run `Frameworks/bin/generate_keys --account wren -x <file>` on the old one and `-f <file>` on the new one, then delete the file. Make a new pair with `Frameworks/bin/generate_keys --account wren` only if the old key is lost. A new pair means a new `SUPublicEDKey` in all three manifests, and every copy of Wren with the old public key will refuse every update signed with the new private key. Keep the private key safe, because whoever has it can sign an update that every copy of Wren installs.

4. **GitHub,** signed in with `gh auth login`, as an account that can push to `main` and `release/` branches and make releases.

5. **What the disk image needs.** Google Chrome draws its picture, or set `WREN_CHROME` to the path of a browser like it. It also needs Xcode's command line tools, and permission to control Finder, which macOS asks for the first time.

Keychain Access shows the first three. Search the login Keychain for `notary` and for `sparkle`, and look under My Certificates for the Developer ID.

## Publishing

Start from a clean `main`, or a `release/` branch for a patch to an earlier minor version, and try a dry run first:

```sh
export WREN_IDENTITY="Developer ID Application: …"
export WREN_NOTARY_PROFILE=wren-notary

bun run publish --version 1.2.0 --dry-run   # everything but the commit, the push and the release
bun run publish --version 1.2.0             # a stable release
bun run publish --version 1.2.0-beta.1      # a beta
```

The script refuses to start unless all of these hold:

- the version is `X.Y.Z` or `X.Y.Z-beta.N`;
- `WREN_IDENTITY` and `WREN_NOTARY_PROFILE` are set;
- the working tree is clean, and the branch is `main` or starts with `release/`;
- `gh` is signed in;
- the tag `v<version>` doesn't exist yet, or the run resumes, as below;
- the version is newer than every published release its channel takes, so a stable release is compared with the stable ones, and a beta with all of them;
- the disk image can be made, which means its tools are there, Finder can be controlled, and no disk called `Wren` is mounted.

Then it:

1. Writes the version into all three manifests and `Cargo.toml`, and the build into `wren-app.json` and `wren-app.beta.json`.
2. Builds for the channel, notarises the app with `wren notarize`, and staples the ticket.
3. Zips the app into `target/publish/Wren-<version>.zip`, signs the zip with `sign_update --account wren`, makes and signs the delta updates beside it, and writes `target/publish/Wren-<version>.json`.
4. Makes `target/publish/Wren-<version>.dmg` from the notarised app, as [The disk image](#the-disk-image) describes. Finder opens its window for a few seconds while it does.
5. Commits `chore: release <version>`, tags it `v<version>`, and pushes the branch and the tag.
6. Creates the GitHub release as a draft with generated notes, uploads the zip, the `.json`, the delta updates and the disk image, and then publishes it. A stable release becomes GitHub's latest release. A beta is a prerelease, and never the latest.
7. Prints the entry for the site's `releases.ts`. Add it to the top of the list, write the release's notes, and push the site.

If anything fails before the commit, the script puts the manifests back. If it fails after the tag is made, such as while uploading, run the same command again. With the tag already there, it resumes. It checks that the tag's commit has the version and that `target/publish/` still has the disk image, the delta updates the `.json` lists and the zip, signed as the `.json` says. Then it pushes again, finds the draft or creates it, uploads every file over any already there, and publishes it. It builds nothing again, and leaves a release that's already published as it is.

A dry run also stops before the commit. It puts the manifests back and leaves the zip, the `.json`, the delta updates and the disk image in `target/publish/` to inspect. It still notarises, so it checks the whole signing setup, and it uses a submission.

To check a dry run's zip:

```sh
ditto -x -k target/publish/Wren-1.2.0.zip /tmp/check
spctl -a -vv -t execute /tmp/check/Wren.app        # "Notarized Developer ID"
xcrun stapler validate /tmp/check/Wren.app
Frameworks/bin/sign_update --account wren --verify target/publish/Wren-1.2.0.zip <edSignature>
```

## The disk image

`scripts/dmg.ts` makes the disk image, for `publish` or on its own:

```sh
bun run dmg                                  # from Wren.app, into target/publish
bun run dmg --app /tmp/check/Wren.app --output /tmp/Wren.dmg
```

It holds the app and a link to Applications, in a Finder window arranged over a picture. Only the app inside is signed and notarised, because the image around it needs neither.

The picture is `branding/dmg/background.html`. Open it in a browser to work on it, and add `?version=1.2.0-beta.1` to set the version in its corner. The script draws it again for each image, with the version the app reports, and the volume's icon is the app's, so a beta's image says it's a beta without any change. If the picture changes size or the icons move, change `WIDTH`, `HEIGHT` and `ICONS` in the script to match.

The site's Download buttons link to the newest stable release's disk image (`download` in the site's `src/app/releases/releases.ts`).

## Signing on Windows

Windows builds are unsigned until Wren has more users, so SmartScreen warns about a downloaded `Setup.exe`. To sign them, set `WREN_WINDOWS_SIGN_COMMAND` to a command that signs files, which `cmd.exe` runs. Put `{files}` in it for every file to sign, quoted, or `{file}` to run it once for each file. Unset, nothing is signed.

The same command signs everything:

- `bun run build` passes it to `wren bundle --sign-command`, which signs `Wren.exe` and the DLLs in `Wren\` that aren't signed yet.
- `bun run installer` passes it to `vpk` as its sign template, which signs what Velopack adds: `Update.exe`, the launcher stub and `Setup.exe`. `vpk` skips files that are already signed, so a signed build isn't signed twice.

The command names its own timestamp server, such as signtool's `/tr`. For example, with Azure Trusted Signing, which is the expected service, its `metadata.json`, and `signtool` from the Windows SDK:

```powershell
$env:WREN_WINDOWS_SIGN_COMMAND = 'signtool sign /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib <path>\Azure.CodeSigning.Dlib.dll /dmdf <path>\metadata.json {files}'
```

`bun run build --identity` signs with a certificate in your store instead, so the two can't both be set. To check a command without signing anything, point it at a script that writes down its arguments, such as a `log.cmd` holding `echo %*>> "%~dp0signed.log"`, and run `bun run build --channel stable` and `bun run installer`.

## Publishing on Windows

Once the Mac's run has published the release, publish its Windows half on the Windows laptop, from a clean `main`, or the same `release/` branch:

```powershell
bun run publish --version 1.2.0 --dry-run   # everything but the upload
bun run publish --version 1.2.0
```

It needs the .NET 8 SDK, for `vpk` (`winget install Microsoft.DotNet.SDK.8`), and `gh` signed in, as on the Mac. Set `WREN_WINDOWS_SIGN_COMMAND` to sign it ([Signing on Windows](#signing-on-windows)). Without it, the release goes out unsigned, and the script warns at its start and its end.

The script refuses to start unless the working tree is clean, the branch is `main` or starts with `release/`, `gh` is signed in, the tag `v<version>` is on GitHub, and its release is published. Then it:

1. Checks out the tag in this checkout, builds the channel's app with `bun run build`, packs it with `vpk`, and goes back to the branch.
2. Leaves in `target/publish/` the installer, `Wren-<version>-windows-x64-Setup.exe`, and the full package, `Wren-<version>-windows-x64-full.nupkg`.
3. Makes the deltas ([Windows updates](#windows-updates)), each `Wren-<version>-windows-x64-from-<version>.nupkg`. It downloads each older release's full package from GitHub and checks it against that release's `.json`. Then it patches that package with the delta, to check that the new package comes out.
4. Writes `Wren-<version>-windows-x64.json`, the block for the site, and uploads them all to the release, the `.json` last.
5. Prints the release's `windows-x64` block for its entry in `releases.ts` ([The feed](#the-feed)). Add it to the entry the Mac's run printed, and push the site.

An entry without a `windows-x64` block offers nothing on Windows. So the Mac's half can go out first, and a Windows half that fails can run again later. Run again, the script uploads what `target/publish/` holds, as long as the `.json` and its files match, without building again. Once the release has the `.json`, the script only prints the entry again.

A dry run uploads nothing. It needs neither the tag nor the release: before the tag is made, it builds from this checkout with the version written in, as the Mac's does, and puts the manifests back.

## Windows updates

Velopack's feeds are `https://wrenbrowser.com/updates/windows-x64/releases.stable.json` and `releases.beta.json`, which the site builds from `releases.ts` ([The feed](#the-feed)). Each copy reads its channel's feed 10 seconds after it opens, once a day, and when Check for Updates… is chosen, and updates to the newest full package in it.

A Velopack delta doesn't say which release it starts from. A copy downloads every delta in its feed newer than itself, up to the newest release, and applies them in turn. So each feed has one delta for each release, from the release before it in that feed:

- **Stable's feed** lists the stable releases, each with a delta from the stable release before it.
- **Beta's feed** lists every release, each with a delta from the release of any kind before it. So a stable release that follows a beta has a second delta, from that beta, listed only in Beta's feed.

Only releases with Windows files count. If a release's Windows half never ran, the next release's delta starts from the release before it. If a delta can't be made, the script stops, as a feed with a link missing would patch some copies from the wrong release. A copy with no package of its own to patch takes the full package. Between two builds that differ only in their version, the delta was 315 KB, against a full package of 223 MB, and a copy patched it in 9 seconds.

## Delta updates

A delta update is a patch from one release to another, which Sparkle downloads in place of the whole zip. From 0.5.0 to 0.6.0 the zip is 182 MB and the patch is 5 MB. A release that moves to a newer Chromium makes a much larger patch, since most of the app is Chromium.

`scripts/publish/deltas.ts` makes them while `publish` runs. It downloads the zips of up to three releases from GitHub, checks each against the signature in its `.json`, and runs Sparkle's `BinaryDelta` from each to the new app. It applies each patch once to check that the new app comes out, signs it as it signs the zip, and writes `Wren-<version>-from-<build>.delta`, where the build is the older release's. The three are the newest stable releases, and the newest beta too while no stable release has followed it.

If a patch can't be made, such as when an older release's zip doesn't download, the script says so and goes on without it. Copies on that release take the zip.

Sparkle applies a patch only to a copy that is the older release file for file, by a hash of the whole app that the patch carries, and it checks the app that comes out in the same way. A copy that isn't takes the zip. That includes one with a file changed, one whose release no patch was made from, and one the patch fails on. Nothing in the app chooses between them.

The site's feed offers a release's patches only once they're in its entry in `releases.ts`. Leave `deltas` out of an entry, and every copy takes the zip.

## Versions and builds

The version people see is `CFBundleShortVersionString`, such as `1.2.0`, or `1.2.0-beta.1` for a beta. The tag is `v` and the version. The Update Complete! card's See What's New opens `https://wrenbrowser.com/releases/<version>`.

Sparkle compares the build, `CFBundleVersion`, which the script works out from the version:

```
major × 1,000,000 + minor × 10,000 + patch × 100 + (beta number, or 99 for a release)
```

| Version        | Build   |
| -------------- | ------- |
| `0.2.0`        | 20099   |
| `1.2.0-beta.1` | 1020001 |
| `1.2.0-beta.3` | 1020003 |
| `1.2.0`        | 1020099 |
| `1.2.1`        | 1020199 |

Builds sort as versions do. A beta comes before its release, and Sparkle never offers a stable fix of an older version to someone on a newer beta. Minor and patch go up to 99, and beta numbers up to 98.

## Channels

Stable and Beta are the same app, with one bundle ID and one data folder, so moving between them is an update like any other.

- A stable release is on no Sparkle channel, so every copy takes it.
- A beta is on the channel `beta`. In Settings, under General, choose Beta in Update Channel to receive betas too. Beta builds start with Beta selected.
- Choosing Stable never goes back to an older version. A copy on a beta stays on it until a newer stable release comes out.

Dev builds have no feed and no updater, and their Check for Updates… is greyed out.

## Pulling a bad release

Add `pulled: true` to its entry in the site's `releases.ts` and push, and never delete the entry. Once the site has deployed, the appcast and both Windows feeds stop offering the release, and its notes page goes too. Copies that already installed it stay on it, so publish a fix with a higher version.

The Windows feeds still list a pulled release's deltas, without its full package. The fix's delta starts from the pulled release, and without them it would be applied to copies on the release before it. A new release's deltas start from a pulled release as from any other.

## The feed

The site builds the feeds, in the wrenbrowser.com repository, from `releases` in `src/app/releases/releases.ts`. Each release has one entry, newest first, with the fields both platforms share and a block for each platform it came out on. Each half of `bun run publish` prints its block:

```ts
{
  version: "1.2.0",
  date: "2026-12-21",
  "macos-arm64": {
    build: "1020099",
    edSignature: "…",
    length: 183688133,
    minimumSystemVersion: "13.0",
    deltas: [{ from: "1010099", edSignature: "…", length: 55537982 }],
  },
  "windows-x64": {
    setup: "Wren-1.2.0-windows-x64-Setup.exe",
    full: { fileName: "Wren-1.2.0-windows-x64-full.nupkg", sha1: "…", sha256: "…", size: 223283754 },
    deltas: [
      { from: "1.1.0", fileName: "Wren-1.2.0-windows-x64-from-1.1.0.nupkg", sha1: "…", sha256: "…", size: 314808 },
    ],
  },
}
```

The Mac's run prints the whole entry, and the Windows run prints its block to add to that entry. A release out on one platform has only that platform's block. A Mac delta's `from` is the older release's build, and a Windows delta's is its version.

The site puts `https://github.com/MultiboxLabs/wren-browser/releases/download/v<version>/` in front of each Windows file name, and works out the Mac's from the version (`Wren-<version>.zip`, `Wren-<version>.dmg`, `Wren-<version>-from-<build>.delta`). So each file must be on the release under that name.

| Feed                                        | Lists                                                      |
| ------------------------------------------- | ---------------------------------------------------------- |
| `/appcast.xml`, Sparkle's                   | every release with a `macos-arm64` block, a beta on `beta` |
| `/updates/windows-x64/releases.stable.json` | every stable release with a `windows-x64` block            |
| `/updates/windows-x64/releases.beta.json`   | every release with a `windows-x64` block                   |

Velopack's feeds are `{ "Assets": [ … ] }`, with `PackageId` `dev.multibox.wren`, which must be the `bundleId` the installer is packed with. For each feed, the site takes each release's delta from the release before it in that feed ([Windows updates](#windows-updates)), and fails to build if one is missing. A delta it has no use for is left out.

In the appcast, `sparkle:version` is `build`, `sparkle:shortVersionString` is `version`, the `enclosure` is the zip with its `edSignature` and `length`, and `sparkle:deltas` has an `enclosure` for each delta, with `from` as `sparkle:deltaFrom`. The key `macos-arm64` gives `sparkle:hardwareRequirements` `arm64`, and `sparkle:fullReleaseNotesLink` is the release's page on wrenbrowser.com.

For downloads, the site offers each platform's newest stable release that isn't pulled: the Mac's disk image, and Windows' `setup`.

## Testing an update locally

To try an update without publishing, serve a feed from your own machine.

### On a Mac

1. Make two builds at two versions. Bundle them outside the repository so they don't replace `Wren.app`, each from a copy of `wren-app.dev.json`, with a higher `version` and `build` in one.
2. Zip the newer build into a folder, and write its feed with `Frameworks/bin/generate_appcast --account wren --download-url-prefix http://127.0.0.1:8123/ <folder>`.
3. Serve the folder with `python3 -m http.server 8123 --bind 127.0.0.1`.
4. Point Wren at it with `defaults write dev.multibox.wren.dev SUFeedURL http://127.0.0.1:8123/appcast.xml`. Dev builds have no feed of their own, so they take this one.
5. Quit any other Wren on the same channel, because the test build shares its data. Then open the older build and choose Check for Updates….

Afterwards, delete Sparkle's settings and put Dev's last version back, or the next `bun run dev` shows Update Complete!:

```sh
for key in $(defaults read dev.multibox.wren.dev 2>/dev/null | grep -oE '^ *"?SU[A-Za-z]+' | tr -d ' "'); do
  defaults delete dev.multibox.wren.dev "$key"
done
sqlite3 ~/Library/Application\ Support/Wren\ Dev/wren.sqlite \
  "UPDATE settings SET value = '\"0.1.0\"' WHERE key = 'lastVersion'"
```

### On Windows

Only a copy the installer put in place has an updater, so the test installs Wren. It is Stable, and it shares Stable's data. Only a debug build reads `WREN_UPDATE_URL`, so build both versions with `--debug`.

1. Build Stable with `bun run build --channel stable --debug`, and pack it into a folder of its own with `bun run installer --output <folder>`.
2. Run the folder's `dev.multibox.wren-stable-Setup.exe`, which installs that version and opens it. Quit it.
3. Raise `version` in `wren-app.json` and `Cargo.toml`, then build and pack again into the same folder. `vpk` adds the newer full package to the folder's `releases.stable.json`, with a delta from the older one, and replaces `Setup.exe` with the newer version's. Put both versions back afterwards.
4. Serve the folder with `python -m http.server 8123 --bind 127.0.0.1`.
5. Open the older version, pointed at the feed, from PowerShell:

   ```powershell
   $env:WREN_UPDATE_URL = "http://127.0.0.1:8123/"
   & "$env:LOCALAPPDATA\dev.multibox.wren\current\Wren.exe"
   ```

   It checks 10 seconds after it opens, or when you choose Check for Updates…. With Automatic Updates on, it downloads what it finds. Restart installs the update and opens the new version, and quitting installs it without opening it.

The feed's `FileName`s can be bare names, as `vpk` writes them, or full URLs, as the site's are. To try a full URL, change one to `http://127.0.0.1:8123/<name>`. Afterwards, uninstall Wren in Settings › Apps, which keeps `%LOCALAPPDATA%\Wren\`.

## Updating Sparkle

`scripts/bundle/sparkle.ts` downloads the Sparkle release pinned in it, checks its SHA-256, and unpacks it into `Frameworks/`, which isn't in Git. `bun run dev` and `bun run build` run it. To move to a newer Sparkle, change `VERSION` and `SHA256` there. Then compare its `SPUUserDriver` and `SPUUpdaterDelegate` headers with `src/main/platform/macos/updater/`. Sparkle never calls a method whose name it changed, and nothing reports it. Leave `FORMAT` in `scripts/publish/deltas.ts` as it is until every copy that a patch is made from has the newer Sparkle, because the Sparkle in the copy being updated is the one that reads the patch.
