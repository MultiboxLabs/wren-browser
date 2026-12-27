// What a window says of the database when it did not open as the user left it
// (components/window/recovery-notice.tsx).

use wren::WebView;

use super::contract::{contract, on};
use super::{WindowRef, broadcast};
use crate::app::State;
use crate::features::recovery::{self, Notice};

contract! {
    /// What the window says of the database, if anything.
    call GetNotice = "recovery.notice" {} -> Option<Notice>;
    event NoticeChanged = "recovery.noticeChanged" (Option<Notice>);
    /// Read: a backup's notice goes, in every window.
    call Dismiss = "recovery.dismiss" {} -> ();
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetNotice| {
        Ok(recovery::notice(&*page.state()?))
    });

    on(web_view, window, |page, _: Dismiss| {
        recovery::dismiss(&*page.state()?);
        Ok(())
    });
}

/// Tells every window what to say of the database.
pub fn broadcast_recovery_notice(state: &State) {
    broadcast::<NoticeChanged>(state, &recovery::notice(state));
}
