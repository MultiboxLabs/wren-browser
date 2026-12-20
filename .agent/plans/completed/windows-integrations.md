# Windows integrations

A record of a completed plan. Every Plan 1 Windows stub except `updater.rs` is now a native Windows implementation, and browser import works on Windows with locked-database handling and `v10` cookie decryption. `git log -p -- .agent/plans/windows-integrations.md` has the plan itself.

- **Commits.** `b3933fe` (apps, global shortcut, tab switcher keys), `cb498b8` (Shell thumbnails, `SHGetImageList` icons, kinds, WIC PNG encoder), `20fe20b` (installed app lookup and DPAPI + AES-256-GCM cookie decryption), `8e67446` (Windows browser import, `Snapshot::drop` fix, locked-database UX, and second-reader structure-review fixes), `439c503` (MSIX prefix folder resolution and Arc `global` container pairing).
- **Settled.**
  1. Windows `v10` cookie decryption uses `aes-gcm = "0.11"` under `[target.'cfg(target_os = "windows")'.dependencies]`; PNG encoding uses WIC and base64 decoding is in-tree.
  2. Exclusively locked databases on Windows map through `platform::is_file_in_use` to `ReadError::InUse` and `access: "browserOpen"`, showing a calm retry banner while still allowing unlocked items to import.
  3. Windows `SOURCES` lists Arc, Brave, Chrome, Dia, Edge, Firefox, Helium, Opera, Vivaldi, and Zen (omitting Safari); `platform/windows/installed_apps.rs` stays browser-agnostic via generic app locators.
- **Verified and deferred.** All Windows checks (`bun run format`, `bun run check`, `bun run test:ts`, `bun run test:cargo` with 239 tests, `bun run build --quick`) passed and the user verified `Alt+Shift+N` Mini Wren, `Ctrl+Tab` switcher, download thumbnails/icons/kinds, and Edge import live in `Wren\Wren.exe`. Still unverified: macOS compile/tests (`macos/files.rs` and `import/`), and live Windows imports from browsers not installed on the Windows laptop (notably Arc and Dia's `tabs.db` key derivation). Deferred to later plans: Windows updater, E2E/perf scripts on Windows, installer, signing, and publishing.
