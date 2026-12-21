// What Velopack's installer asks of a launch of Wren.exe. It runs the app
// with `--veloapp-install`, `--veloapp-updated` or `--veloapp-uninstall` and
// a version, and waits for the process to end: 30 s on an install, 15 s on
// an update. Starting files just unpacked can take 8 s of that, so a hook
// has little time to spare. Each hook runs before Wren_Main and ends the
// process itself, so the version never reaches a running copy as a link to
// open, and no Chromium starts.
//
// The hooks register Wren with Windows (Wren Runtime's `register_app`), from
// the manifest: Default Apps, Open With, Windows' list of browsers, and the
// name and icon its notifications show. Velopack goes on whatever a hook
// does, so a failure is only logged.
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
        // Velopack starts the app only after this hook, and Windows keeps the
        // name and icon of an app's first notification, so registering here
        // shows them from the first.
        .on_after_install_fast_callback(|_version| register())
        // Again, which replaces the last registration, for a new name,
        // description or icon.
        .on_after_update_fast_callback(|_version| register())
        // Keeping the registry key of Chromium's state, as uninstalling keeps
        // Wren's data.
        .on_before_uninstall_fast_callback(|_version| {
            if let Err(error) = wren::windows::unregister_app(false) {
                eprintln!("Wren could not remove its registration with Windows: {error}");
            }
        })
        .run();
}

fn register() {
    if let Err(error) = wren::windows::register_app() {
        eprintln!("Wren could not register with Windows: {error}");
    }
}
