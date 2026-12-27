// The calls a page makes that act on its Browser's tabs: open, switch and
// close, and what the app says of a tab beside the list: the link
// under the pointer, its picture, the colour along its page's top and the
// pages of its history. The tabs themselves, as the page draws them, are in
// tabs.rs, and what moves them in items.rs.

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, Error, MainThread, TabStatus, WebView};

use super::contract::{contract, on, on_later, send};
use super::{WindowRef, with_browser, with_window};
use crate::features::analytics::TabFrom;
use crate::features::tabs;
use crate::features::tabs::history::{self, OpenIn, Way};
use crate::features::windows::BrowserWindow;

contract! {
    /// The address of the link under the pointer in a tab's page, or null.
    call GetStatus = "browser.status" { id: i32 } -> Option<String>;
    /// Hears a tab's link under the pointer change; a tab its Browser does not
    /// show has none.
    event StatusChanged = "browser.status" (Status);
    /// A tab on an address, at the top.
    call Open = "browser.open" { url: String } -> ();
    /// Puts the active tab's address on the clipboard.
    call CopyLink = "browser.copyLink" {} -> ();
    call Activate = "browser.activate" { id: i32 } -> ();
    /// The tab used last before tab `id`, of those shown as tabs, not a peek;
    /// null if it is the only one.
    call UsedBefore = "browser.usedBefore" { id: i32 } -> Option<i32>;
    /// A picture of the tab's page as the app has it now: the ID it is served
    /// at (`previewUrl`), or null for none. One that may be out of date, or
    /// none, is taken again, and `onPreviewChanged` says once it is.
    call GetPreview = "browser.preview" { id: i32 } -> Option<String>;
    /// A new picture of a tab's page, taken as `preview` asked.
    event PreviewTaken = "browser.previewChanged" (PreviewChanged);
    /// Follows the colour along the top of the tab's page, or stops;
    /// `onTopColour` says it, soon after and as it changes.
    call FollowTopColour = "browser.followTopColour" { id: i32, follow: bool } -> ();
    event TopColourChanged = "browser.topColour" (TopColour);
    call Close = "browser.close" { id: i32 } -> ();
    /// Closes the tab and the other of its split, if it is in one: its row,
    /// which closes whole or not at all.
    call CloseRow = "browser.closeRow" { id: i32 } -> ();
    /// Closes the list's tabs but the active one, or the active one when it is
    /// the only one; the pins stay.
    call Clear = "browser.clear" {} -> ();
    call SetMuted = "browser.setMuted" { id: i32, muted: bool } -> ();
    /// Back, forward, reload and stop act on the active tab. Back with nothing
    /// to go back to closes the tab and returns to the tab that opened it.
    call Back = "browser.back" {} -> ();
    call Forward = "browser.forward" {} -> ();
    /// The pages back or forward from the one tab `id` is on, the nearest
    /// first.
    call History = "browser.history" { id: i32, way: Way } -> Vec<HistoryPage>;
    /// Goes to an entry of tab `id`'s history, or opens it as `openIn` says. A
    /// Mini Wren always goes there itself.
    call GoTo = "browser.goTo" { id: i32, entry: String, open_in: OpenIn } -> ();
    call Reload = "browser.reload" {} -> ();
    call Stop = "browser.stop" {} -> ();
}

/// A new picture of a tab's page.
#[derive(Serialize, TS)]
#[ts(rename = "TabPreviewChanged")]
pub struct PreviewChanged {
    tab: i32,
    /// The ID it is served at (`previewUrl`).
    preview: String,
}

/// The colour along the top of a tab's page.
#[derive(Serialize, TS)]
#[ts(rename = "TabTopColour")]
pub struct TopColour {
    tab: i32,
    /// As "#rrggbb".
    colour: String,
}

/// The address of the link under the pointer in a tab's page, or of the
/// link with the keyboard, which the page shows over it; null for none.
#[derive(Serialize, TS)]
#[ts(rename = "TabStatus")]
pub struct Status {
    tab: i32,
    link: Option<String>,
}

/// A page Back or Forward leads to.
#[derive(Serialize, TS)]
pub struct HistoryPage {
    /// Its entry in the tab's history, as text: a u64, which a JS number
    /// cannot hold. Null for the page of the tab that opened this one, which
    /// `browser.back` returns to.
    entry: Option<String>,
    title: String,
    url: String,
    /// Its favicon's icon ID (`iconUrl`), if it has one.
    favicon: Option<String>,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |page, of: GetStatus| {
        with_browser(page, |_, browser| Ok(link(tab(mt, browser, of.id)?)))
    });

    on(web_view, window, |page, open: Open| {
        with_browser(page, |_, browser| {
            tabs::open(&*page.state()?, browser, &open.url, Some(TabFrom::Sidebar))
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: CopyLink| {
        with_browser(page, |_, browser| {
            let tab = browser.active_tab().ok_or("There is no tab.")?;
            tabs::copy_link(browser, tab).map_err(|error| error.to_string())
        })
    });

    // tabs/previews.rs takes them.
    on(web_view, window, move |page, of: GetPreview| {
        with_browser(page, |_, browser| {
            let asking = page.clone();
            let taken = move |preview: Option<String>| {
                let Some(preview) = preview else { return };
                let _ = with_window(&asking, |window| {
                    let changed = PreviewChanged {
                        tab: of.id,
                        preview,
                    };
                    send::<PreviewTaken>(&window.page.web_view, &changed);
                    Ok(())
                });
            };
            let tab = tab(mt, browser, of.id)?;
            Ok(tabs::previews::request(&*page.state()?, tab, taken))
        })
    });

    // tabs/top_colour.rs follows it. Any of the window's Browsers can have the
    // tab, as the window can switch spaces before its page hears of it.
    on(web_view, window, move |page, call: FollowTopColour| {
        with_window(page, |window| {
            if !call.follow {
                tabs::top_colour::unwatch(window, call.id);
                return Ok(());
            }
            let tab = window_tab(mt, window, call.id)?;
            let asking = page.clone();
            tabs::top_colour::watch(window, tab, move |colour| {
                let _ = with_window(&asking, |window| {
                    let top = TopColour {
                        tab: call.id,
                        colour,
                    };
                    send::<TopColourChanged>(&window.page.web_view, &top);
                    Ok(())
                });
            })
            .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, of: UsedBefore| {
        with_browser(page, |_, browser| {
            let tab = tab(mt, browser, of.id)?;
            Ok(tabs::used_before(&*page.state()?, browser, tab).map(BrowserTab::id))
        })
    });

    on(web_view, window, move |page, of: Activate| {
        with_browser(page, |_, browser| {
            let tab = tab(mt, browser, of.id)?;
            tabs::activate(&*page.state()?, tab).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, set: SetMuted| {
        with_window(page, |window| {
            let tab = window_tab(mt, window, set.id)?;
            tabs::set_muted(tab, set.muted).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, of: Close| {
        with_browser(page, |_, browser| {
            let tab = tab(mt, browser, of.id)?;
            tabs::closes::try_close(
                &*page.state()?,
                browser,
                &[tab],
                tabs::closes::CloseOptions::counted(TabFrom::Sidebar),
            )
            .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, of: CloseRow| {
        with_browser(page, |_, browser| {
            let row = tabs::with_split(tab(mt, browser, of.id)?);
            tabs::closes::try_close(
                &*page.state()?,
                browser,
                &row,
                tabs::closes::CloseOptions::counted(TabFrom::Sidebar),
            )
            .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: Clear| {
        with_browser(page, |_, browser| {
            tabs::clear(&*page.state()?, browser).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: Back| {
        with_window(page, |window| tabs::back::go_back(&page.state()?, window))
    });

    on_later(web_view, window, move |page, of: History, answer| {
        let icons = match page.state() {
            Ok(state) => state.pages.icons.clone(),
            Err(error) => return answer.give(Err(error.into())),
        };
        let pages = move |pages: Vec<history::Page>| {
            answer.give(Ok(pages
                .into_iter()
                .map(|page| HistoryPage {
                    entry: page.entry.map(|entry| entry.to_string()),
                    title: page.title,
                    url: page.url,
                    favicon: page.favicon.map(|png| icons.id(png)),
                })
                .collect()));
        };
        // A history that is not read drops `pages`, and with it the answer,
        // which fails the call.
        let read = with_browser(page, |window, browser| {
            history::pages(window, tab(mt, browser, of.id)?, of.way, pages)
        });
        if let Err(error) = read {
            eprintln!("Wren read no tab's history: {error}");
        }
    });

    on(web_view, window, move |page, to: GoTo| {
        with_browser(page, |window, browser| {
            let tab = tab(mt, browser, to.id)?;
            let entry = to.entry.parse().map_err(|_| "There is no such page.")?;
            history::go_to(&*page.state()?, window, tab, entry, to.open_in)
        })
    });

    on(web_view, window, |page, _: Forward| {
        in_active_tab(page, BrowserTab::go_forward)
    });
    on(web_view, window, |page, _: Reload| {
        in_active_tab(page, BrowserTab::reload)
    });
    on(web_view, window, |page, _: Stop| {
        in_active_tab(page, BrowserTab::stop)
    });
}

fn in_active_tab(
    page: &WindowRef,
    run: impl FnOnce(BrowserTab) -> Result<(), Error>,
) -> Result<(), String> {
    with_browser(page, |_, browser| {
        run(browser.active_tab().ok_or("There is no tab.")?).map_err(|error| error.to_string())
    })
}

/// Tells the page the link under the pointer in a tab's page changed.
pub fn send_status(window: &BrowserWindow, tab: BrowserTab) {
    let status = Status {
        tab: tab.id(),
        link: link(tab),
    };
    send::<StatusChanged>(&window.page.web_view, &status);
}

// The address of the link Chrome's status bubble shows for a tab, if it
// shows one; not its loading line.
fn link(tab: BrowserTab) -> Option<String> {
    tab.state()
        .is_ok_and(|state| state.status == TabStatus::Link)
        .then(|| tab.status_text())
        .filter(|text| !text.is_empty())
}

// The tab an ID from the page names, if it is the Browser's.
pub(super) fn tab(mt: MainThread, browser: &Browser, id: i32) -> Result<BrowserTab, String> {
    BrowserTab::from_id(mt, id)
        .filter(|tab| tab.browser().as_ref() == Some(browser))
        .ok_or_else(|| "There is no such tab.".into())
}

// The tab an ID from the page names, in any of the window's Browsers: for what
// may be asked of a tab of another space, as the sidebar's media player does.
pub(super) fn window_tab(
    mt: MainThread,
    window: &BrowserWindow,
    id: i32,
) -> Result<BrowserTab, String> {
    BrowserTab::from_id(mt, id)
        .filter(|tab| {
            tab.browser()
                .is_some_and(|browser| window.has_browser(&browser))
        })
        .ok_or_else(|| "There is no such tab.".into())
}
