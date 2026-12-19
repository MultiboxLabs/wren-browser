#[cfg(target_os = "macos")]
fn main() {
    std::process::exit(match wren_browser::run() {
        wren::ExitStatus::Normal => 0,
        status => status as i32,
    });
}

// On Windows the app is the package's DLL (lib.rs).
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("wren-browser: on Windows the app is wren_browser.dll");
    std::process::exit(2);
}
