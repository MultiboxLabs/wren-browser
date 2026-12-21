// What Velopack's installer asks of a launch of Wren.exe. It runs the app
// with `--veloapp-install`, `--veloapp-updated` or `--veloapp-uninstall` and
// a version, and waits for the process to end: 30 s on an install, 15 s on
// an update. Each hook runs before Wren_Main and ends the process itself, so
// the version never reaches a running copy as a link to open, and no
// Chromium starts.
//
// On any other launch of an installed copy, Velopack sets the process's
// taskbar ID to the one its shortcuts carry (`vpk pack --aumid`) and removes
// packages older than the version running. A copy that isn't installed,
// such as the `Wren\` folder `bun run build` makes, is left as it is.

use velopack::VelopackApp;

/// Runs the installer's hook this launch is for, and ends the process once
/// it has. Otherwise returns, for the app to start.
pub fn windows_installer_hooks() {
    VelopackApp::build()
        // An update installs as Wren quits or relaunches, never as it
        // launches, which would unpack it before any window shows.
        .set_auto_apply_on_startup(false)
        .on_after_install_fast_callback(|_version| {
            // TODO(Wren Runtime): register with Windows (Wren_WindowsRegisterApp),
            // then write the app's identity onto the Start menu shortcut Velopack
            // has just made (Wren_WindowsSetShortcutIdentity).
        })
        .on_after_update_fast_callback(|_version| {
            // TODO(Wren Runtime): register again (Wren_WindowsRegisterApp), which
            // takes up a new name, description or icon.
        })
        .on_before_uninstall_fast_callback(|_version| {
            // TODO(Wren Runtime): unregister (Wren_WindowsUnregisterApp), keeping
            // the state key, as uninstalling keeps Wren's data.
        })
        .run();
}
