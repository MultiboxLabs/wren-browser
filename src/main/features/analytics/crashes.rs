// Crash capture for analytics: watching UI page crashes, hooking Rust panics,
// and sanitising build-machine file paths so no personal directory names leave
// the device.

use std::panic;
use std::path::PathBuf;
use std::rc::Rc;

use super::{Event, UiPage, record, sends};
use crate::app::State;
use crate::app::channel::Channel;
use crate::db::{self, PendingCrash};
use crate::features::updates::VERSION;
use crate::platform::PageWindow;

/// Records `Event::PageCrashed` if the UI page hosted by `page`, which is
/// `of`, crashes.
pub fn watch_page_crashes(state: &Rc<State>, page: &PageWindow, of: UiPage) {
    let weak = Rc::downgrade(state);
    page.watch_crash(move || {
        if let Some(state) = weak.upgrade() {
            record(&state, Event::PageCrashed { page: of });
        }
    });
}

/// Keeps where the app panics, if this build sends, for the next run to
/// report (`app_crashed`). The panic goes on as it would.
pub fn catch_panics(data: PathBuf, channel: Channel, perf: bool) {
    if !sends(channel, perf) {
        return;
    }
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location() {
            let location = format!("{}:{}", source_file(location.file()), location.line());
            let crash = PendingCrash {
                location,
                version: Some(VERSION.into()),
                channel: Some(channel.name().into()),
            };
            let _ = db::record_crash(&data, &crash);
        }
        previous(info);
    }));
}

fn strip_drive(path: &str) -> Option<&str> {
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        Some(&path[2..])
    } else {
        None
    }
}

// Strips an absolute root prefix (Unix `/`, Windows drive `C:\` or `C:/`,
// Windows UNC `\\server\share\`, or extended-length `\\?\...`), returning the
// path segments after the root. Returns `None` for relative paths.
fn absolute_parts(file: &str) -> Option<Vec<&str>> {
    if let Some(rest) = file
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| file.strip_prefix("//?/UNC/"))
    {
        return Some(
            rest.split(['/', '\\'])
                .filter(|p| !p.is_empty())
                .skip(2)
                .collect(),
        );
    }
    if let Some(rest) = file
        .strip_prefix(r"\\?\")
        .or_else(|| file.strip_prefix(r"\\.\"))
        .or_else(|| file.strip_prefix("//?/"))
        .or_else(|| file.strip_prefix("//./"))
    {
        let rest = strip_drive(rest).unwrap_or(rest);
        return Some(rest.split(['/', '\\']).filter(|p| !p.is_empty()).collect());
    }
    if file.starts_with(r"\\") || file.starts_with("//") {
        // UNC path (`\\server\share\...`): drop `server` and `share` so
        // host/share names are never mistaken for crate names.
        return Some(
            file.split(['/', '\\'])
                .filter(|p| !p.is_empty())
                .skip(2)
                .collect(),
        );
    }
    if let Some(rest) = strip_drive(file) {
        return Some(rest.split(['/', '\\']).filter(|p| !p.is_empty()).collect());
    }
    if matches!(file.as_bytes().first(), Some(b'/' | b'\\')) {
        return Some(file.split(['/', '\\']).filter(|p| !p.is_empty()).collect());
    }
    None
}

// A file of the app's own is named from the repository's root (`src/main/
// lib.rs`); one of a dependency's is a path on the machine it was built on,
// of which only the crate's folder and the file are kept.
fn source_file(file: &str) -> String {
    let Some(parts) = absolute_parts(file) else {
        return file.replace('\\', "/");
    };
    match parts.iter().rposition(|part| *part == "src") {
        Some(src) if src > 0 => parts[src - 1..].join("/"),
        _ => parts.last().copied().unwrap_or_default().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_dependency_by_its_crate() {
        assert_eq!(source_file("src/main/app.rs"), "src/main/app.rs");
        assert_eq!(source_file(r"src\main\app.rs"), "src/main/app.rs");
        assert_eq!(
            source_file("/Users/a/.cargo/registry/src/index/ureq-3.4.2/src/agent.rs"),
            "ureq-3.4.2/src/agent.rs"
        );
        assert_eq!(
            source_file("/rustc/abc/library/core/src/option.rs"),
            "core/src/option.rs"
        );
        assert_eq!(
            source_file(r"C:\Users\alice\.cargo\registry\src\index\ureq-3.4.2\src/agent.rs"),
            "ureq-3.4.2/src/agent.rs"
        );
        assert_eq!(
            source_file("C:/Users/alice/.cargo/registry/src/index/ureq-3.4.2/src/agent.rs"),
            "ureq-3.4.2/src/agent.rs"
        );
        assert_eq!(source_file(r"C:\Users\alice\foo.rs"), "foo.rs");
        assert_eq!(source_file(r"C:\src\foo.rs"), "foo.rs");
        assert_eq!(
            source_file(r"C:\rustc\abc\library\core\src\option.rs"),
            "core/src/option.rs"
        );
        assert_eq!(
            source_file(r"\rustc\abc\library\core\src\option.rs"),
            "core/src/option.rs"
        );
        assert_eq!(
            source_file(r"\\server\share\.cargo\registry\src\index\ureq-3.4.2\src\agent.rs"),
            "ureq-3.4.2/src/agent.rs"
        );
        assert_eq!(source_file(r"\\server\share\src\lib.rs"), "lib.rs");
        assert_eq!(
            source_file(r"\\?\C:\Users\alice\.cargo\registry\src\index\ureq-3.4.2\src\agent.rs"),
            "ureq-3.4.2/src/agent.rs"
        );
    }
}
