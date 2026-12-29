// Downloads, as the page draws them (features/downloads/): the indicator
// on the Library button while they run, the shelf of the latest above it,
// and the Library's Downloads. A window shows the downloads downloads/ lists
// for its Browser in front.

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, Download, MainThread, Profile, WebView};

use super::contract::{contract, on, on_later_try, send};
use super::{WindowRef, with_browser};
use crate::app::State;
use crate::features::downloads::{self, Action, Indicator, Item, shelf, thumbnails};
use crate::features::windows::BrowserWindow;
use crate::menus;

contract! {
    /// The downloads the shelf lists, Chrome's bubble's (the last 24 hours, at
    /// most 30): on the record every open profile's, off it its own; each
    /// profile's in progress first, then paused, then the rest, newest first.
    call GetList = "downloads.list" {} -> Vec<Item>;
    event ListChanged = "downloads.list" (Vec<Item>);
    /// The downloads the Library lists: the same profiles' whole history, as
    /// chrome://downloads has it, each profile's newest first.
    call GetHistory = "downloads.history" {} -> Vec<Item>;
    event HistoryListed = "downloads.history" (Vec<Item>);
    /// Hears downloads of the history whose progress or state changed, each
    /// whole, while the history's list stays as it was.
    event HistoryChanged = "downloads.historyChanged" (Vec<Item>);
    /// Looks whether the files of finished downloads are still there. Those
    /// moved or deleted come as changes to the lists.
    call CheckFiles = "downloads.checkFiles" {} -> ();
    /// Null while no download runs.
    call GetIndicator = "downloads.indicator" {} -> Option<Indicator>;
    event IndicatorChanged = "downloads.indicator" (Option<Indicator>);
    /// Each download that starts in the window the user is in, after the list
    /// that has it.
    event DownloadStarted = "downloads.started" (Started);
    /// The ID its thumbnail is served by (`iconUrl`): its file's once done,
    /// else its type's icon; null for none. The page asks again as the
    /// download ends.
    call GetThumbnail = "downloads.thumbnail" { id: String } -> Option<String>;
    /// One of the download's `actions`.
    call Perform = "downloads.perform" { id: String, action: Action } -> ();
    /// Drags the download's file out of the page, to any app that takes files,
    /// while the pointer is pressed; answers once the drag is over.
    call Drag = "downloads.drag" { id: String } -> ();
    /// Shows the download's context menu at a point in the page; the app does
    /// what is chosen, then answers with its ID.
    call Menu = "downloads.menu" { id: String, x: f64, y: f64 } -> Option<String>;
    /// All downloads are done, and the shelf shows them for a few seconds, as
    /// Chrome's bubble does; answer `shelfDone` as it goes.
    event ShowShelf = "downloads.showShelf" (());
    /// The shelf `onShowShelf` showed has gone.
    call ShelfDone = "downloads.shelfDone" {} -> ();
    /// Opens the Library at the downloads, at the one with this ID if one is
    /// named.
    event Reveal = "downloads.reveal" (Option<String>);
}

/// A download that has started in the window the user is in.
#[derive(Serialize, TS)]
#[ts(rename = "DownloadStarted")]
pub struct Started {
    id: String,
    /// Where the pointer was over the page as it did, in points from its top
    /// left; null if it was outside the window.
    at: Option<(f64, f64)>,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |page, _: GetList| {
        with_browser(page, |window, browser| {
            // Those that started before the page asked are no news to it.
            let list = downloads::list(&*page.state()?, browser);
            window.told.note_downloads(&list);
            Ok(list)
        })
    });

    on(web_view, window, move |page, _: GetHistory| {
        with_browser(page, |window, browser| {
            let history = downloads::history(&*page.state()?, browser);
            window.told.note_history(&history);
            Ok(history)
        })
    });

    on(web_view, window, |page, _: CheckFiles| {
        with_browser(page, |_, browser| {
            downloads::check_files(browser).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: GetIndicator| {
        with_browser(page, |_, browser| Ok(downloads::indicator(browser)))
    });

    on_later_try(web_view, window, move |page, of: GetThumbnail, answer| {
        with_browser(page, |_, browser| {
            let state = page.state()?;
            let download = downloads::find(browser, &of.id)?;
            thumbnails::thumbnail(&state, download, |thumbnail| {
                answer.give(Ok(thumbnail));
            });
            Ok(())
        })
    });

    on(web_view, window, move |page, perform: Perform| {
        with_browser(page, |_, browser| {
            let download = downloads::find(browser, &perform.id)?;
            downloads::perform(download, perform.action).map_err(|error| error.to_string())
        })
    });

    on_later_try(web_view, window, move |page, of: Drag, answer| {
        with_browser(page, |window, browser| {
            let download = downloads::find(browser, &of.id)?;
            downloads::drag(download, window.page.web_view.view(), |dragged| {
                answer.give(dragged);
            });
            Ok(())
        })
    });

    on_later_try(web_view, window, move |page, at: Menu, answer| {
        with_browser(page, |window, browser| {
            let info = downloads::find(browser, &at.id)?
                .info()
                .map_err(|error| error.to_string())?;
            let items = menus::download_menu_items(&info.state);
            let done = move |chosen: Option<String>| {
                let result = match chosen {
                    Some(chosen) => downloads::choose(&info, &chosen)
                        .map(|()| Some(chosen))
                        .map_err(|error| {
                            eprintln!("Wren could not perform the download menu action: {error}");
                            error.to_string()
                        }),
                    None => Ok(None),
                };
                answer.give(result);
            };
            super::show_menu(
                &*page.state()?,
                mt,
                window,
                (at.x, at.y),
                &items,
                None,
                done,
            )
        })
    });

    on(web_view, window, |page, _: ShelfDone| {
        shelf::done(&*page.state()?, page.id);
        Ok(())
    });
}

/// Tells `window`'s page of the downloads it lists, the shelf's and the
/// Library's history, each unless it is as it was told last: as they
/// change, and as another Browser comes in front. Each that has started
/// since, the window the user is in hears of too, after the shelf's list
/// that has it: it was started there, by what the pointer did, most likely.
pub fn send_downloads(state: &State, window: &BrowserWindow, browser: &Browser) {
    send_history(state, window, browser);
    send_list(state, window, browser);
}

/// Tells `window`'s page of `changed`, downloads whose progress or state
/// changed, each with its own Profile, while the lists they are in stay as
/// they were. A download's progress changes many times a second, and the
/// history may hold thousands, so the Library hears only the downloads that
/// changed (`HistoryChanged`). The shelf hears its list, as
/// `send_downloads` tells it.
pub fn send_download_changes(
    state: &State,
    window: &BrowserWindow,
    browser: &Browser,
    changed: &[(&Download, &Profile)],
) {
    if downloads::shows_history(window) {
        let items = downloads::items_of(state, browser, changed.iter().copied());
        match window.told.note_history_changes(items) {
            Some(news) if news.is_empty() => {}
            Some(news) => {
                send::<HistoryChanged>(&window.page.web_view, &news);
            }
            None => send_history(state, window, browser),
        }
    }
    send_list(state, window, browser);
}

// Tells `window`'s page of the Library's history, unless it is as it was
// told last.
fn send_history(state: &State, window: &BrowserWindow, browser: &Browser) {
    if !downloads::shows_history(window) {
        return;
    }
    let history = downloads::history(state, browser);
    if window.told.note_history(&history) {
        send::<HistoryListed>(&window.page.web_view, &history);
    }
}

// Tells `window`'s page of the shelf's list, unless it is as it was told
// last, and of each download that has started since, as `send_downloads`
// says.
fn send_list(state: &State, window: &BrowserWindow, browser: &Browser) {
    let list = downloads::list(state, browser);
    let Some(started) = window.told.note_downloads(&list) else {
        return;
    };
    let web_view = &window.page.web_view;
    send::<ListChanged>(web_view, &list);
    for (id, at) in downloads::started_notifications(window, started) {
        send::<DownloadStarted>(web_view, &Started { id, at });
    }
}

/// Tells `window`'s page of its indicator.
pub fn send_indicator(window: &BrowserWindow, browser: &Browser) {
    send::<IndicatorChanged>(&window.page.web_view, &downloads::indicator(browser));
}

/// Tells `window`'s page there is no indicator: its space has no Browser.
pub fn send_no_indicator(window: &BrowserWindow) {
    send::<IndicatorChanged>(&window.page.web_view, &None);
}

/// Opens `window`'s Library at the downloads, at `download`'s if it names
/// one, as Window ▸ Downloads does.
pub fn send_reveal(window: &BrowserWindow, download: Option<String>) {
    send::<Reveal>(&window.page.web_view, &download);
}

/// Shows the shelf in `window`'s page, for as long as the page keeps it.
pub fn send_show_shelf(window: &BrowserWindow) {
    send::<ShowShelf>(&window.page.web_view, &());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn download_ipc_payloads_round_trip() {
        let perform: Perform =
            serde_json::from_value(json!({ "id": "dl-1", "action": "showInFolder" })).unwrap();
        assert_eq!(perform.id, "dl-1");
        assert!(perform.action == Action::ShowInFolder);

        let started = Started {
            id: "dl-1".into(),
            at: Some((42.5, 18.0)),
        };
        assert_eq!(
            serde_json::to_value(&started).unwrap(),
            json!({ "id": "dl-1", "at": [42.5, 18.0] })
        );
    }
}
