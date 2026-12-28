# Wren Browser

Wren is a browser for macOS and Windows that keeps each part of your life in its own space. It runs on Chromium, so sites, DevTools and Chrome extensions work as expected, while its windows, menus and dialogs follow each system's own look.

Most browsers dump work, home and everything else into one row of tabs and leave you to juggle windows or sign in and out of accounts. In Wren, each space holds its own tabs, pins, theme and profile. Your work accounts stay signed in next to your personal ones, and one swipe or keystroke moves between them.

**[Download Wren](https://wrenbrowser.com)** for macOS 13 or later on Apple silicon, and Windows 10 or later on x64.

## Features

- **Spaces and profiles.** Give work, home or a project its own tabs, pins and theme. Each space belongs to a profile with its own cookies, history, passwords and extensions. Swipe the sidebar, or press ⌃1 to ⌃9 on macOS and Alt+1 to Alt+9 on Windows, to switch.
- **A sidebar for tabs, pins and splits.** Keep Favourites at the top across spaces in a profile, organise pins in folders, group tabs under a name and colour, or open two pages in split view, side by side or stacked. Hide the sidebar when you want the whole window, and put the address bar in the sidebar or above the page.
- **Peek and Mini Wren.** Click a link to another site in a pinned tab, or Shift-click any link, to open it in a Peek card over your current page, then close it, expand it into a tab or split it beside the page behind. Links from other apps open in Mini Wren, a compact window you can also open with ⌥⌘N on macOS or Alt+Shift+N on Windows.
- **Tabs that tidy themselves.** Unpinned tabs archive automatically after 12 hours untouched, or after 24 hours, 7 days or 30 days. Clear closes the other unpinned tabs in a space in one click.
- **Command bar with bangs.** Search the web, history, open tabs and quick sums from one box, with over 10,000 bangs such as `!yt` and `!w`.
- **Themes that fit each system.** Mix up to three colours with grain, match the address bar to the top of the page, or leave a space blank to follow light and dark mode. On macOS, Wren uses translucent windows, Liquid Glass, a native menu bar, passkeys and native Sign in with Apple. On Windows, it uses Mica and Acrylic, Fluent menus and controls, and Windows 11 Snap Layouts. Dialogs and Picture-in-Picture follow each system's look.
- **Ad blocking built in.** uBlock Origin comes bundled and turned on in every new profile and incognito window, with a toggle per profile in Library.
- **Chrome extensions and passwords.** Install anything from the Chrome Web Store, pin extensions where you want them, and save passwords and autofill in each profile.
- **Customisable shortcuts.** Rebind any command in Settings, search shortcuts by pressing keys, and decide whether Wren or a website gets a shortcut first.
- **Import from your old browser.** Bring over bookmarks, history and cookies, and spaces, pins and extensions where supported, from Arc, Brave, Chrome, Dia, Edge, Firefox, Helium, Opera, Vivaldi, Zen, and Safari on macOS.
- **Picks up where you left off.** Reopens your windows and tabs across restarts, lets you drag downloads out of the shelf or Library into other apps, and updates in the background on both macOS and Windows.

## Privacy

Wren never sends what you browse. Release builds send anonymous feature counts, basic setup and crash reports so we can see what breaks and what gets used. Turn off Help Improve Wren in Settings to send nothing.

## Requirements

- macOS 13 or later on Apple silicon
- Windows 10 or later on x64

Linux is planned.

## Build from source

Install Bun, Rust 1.85 or later, and Wren Runtime's `wren` command. On Windows, you also need Visual Studio Build Tools with the C++ desktop workload and CMake.

On macOS:

```sh
curl -fsSL https://wrenbrowser.com/runtime/cli/install.sh | sh
bun install
bun run dev
```

On Windows, in PowerShell:

```powershell
irm https://wrenbrowser.com/runtime/cli/install.ps1 | iex
bun install
bun run dev
```

[docs/development.md](docs/development.md) covers building release apps, making the Windows installer, running the test suites and working on the codebase.

## Contributing

Report bugs and request features in [issues](https://github.com/MultiboxLabs/wren-browser/issues). Report security vulnerabilities privately, as [SECURITY.md](SECURITY.md) explains.

Pull requests are welcome. Each one asks you to agree to the [Contributor Licence Agreement](CLA.md) by ticking a box in its description. Read [AGENTS.md](AGENTS.md) for the project's conventions, and run `bun run check` before you commit.

## Licence

Copyright 2026 Avocado and Bear Limited, trading as Multibox Labs.

Wren Browser is under the [Mozilla Public License 2.0](LICENSE). These are not:

- the name Wren, and the logos and icons in `branding/`, which are trademarks that [TRADEMARKS.md](TRADEMARKS.md) says how you may use;
- Wren Runtime, which has its [own licence](https://github.com/MultiboxLabs/wren-runtime/blob/main/LICENSE);
- `extensions/uBlock0.crx`, uBlock Origin, under the GPL 3.0;
- `src/renderer/data/bangs.json`, from Kagi's bangs, under the MIT licence in `bangs.LICENSE` beside it.

Wren Runtime isn't open source. Its licence lets you build, run, change and contribute to Wren Browser, but not distribute builds of it.
