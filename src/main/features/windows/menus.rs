// What a context menu needs from the window it opens over: the view that
// owns it, and its look, dark over a window off the record as the window is.

use wren::{ContextMenuHost, ContextMenuRequest, NativeView, WebViewId};

use super::{BrowserWindow, Place};
use crate::app::{PageKind, State, for_each_page_window};
use crate::platform::MenuLook;

/// How a menu over `window` looks.
pub fn menu_look(window: &BrowserWindow) -> MenuLook {
    let off_the_record = matches!(
        window.place(),
        Some(Place::Profile {
            off_the_record: true,
            ..
        })
    );
    if off_the_record {
        MenuLook::Dark
    } else {
        MenuLook::System
    }
}

/// The view a page's menu opens in, and its look: the window of a tab or a
/// side panel, or the window whose own page asked. None for a page Wren
/// shows in no window of its own, such as DevTools or an extension's popup.
pub fn page_menu_owner(
    state: &State,
    request: &ContextMenuRequest,
) -> Option<(NativeView, MenuLook)> {
    match request.host {
        ContextMenuHost::Tab | ContextMenuHost::SidePanel => {
            let window = state.windows.of(request.browser.as_ref()?)?;
            Some((window.page.web_view.view(), menu_look(&window)))
        }
        ContextMenuHost::WebView => web_view_owner(state, request.web_view?),
        _ => None,
    }
}

fn web_view_owner(state: &State, id: WebViewId) -> Option<(NativeView, MenuLook)> {
    if let Some(window) = state
        .windows
        .all()
        .into_iter()
        .find(|window| window.page.web_view.id() == id)
    {
        return Some((window.page.web_view.view(), menu_look(&window)));
    }
    let mut found = None;
    for_each_page_window(state, |kind, page| {
        if found.is_none()
            && matches!(
                kind,
                PageKind::Settings | PageKind::Onboarding | PageKind::Visualiser
            )
            && page.web_view.id() == id
        {
            found = Some((page.web_view.view(), MenuLook::System));
        }
    });
    found
}
