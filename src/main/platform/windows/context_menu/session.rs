// The menu open now, if one is: its panels, the root's and each open submenu's
// in turn, and who hears what was chosen. Opening one ends the last.
//
// Win32 calls back into the menu's own procedure and hooks as a window is made,
// moved, drawn at once or destroyed. So the session is borrowed only to read or
// change it, and each of those is done once it is not (`with`).

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, IsWindow};
use wren::{ContextMenu, MainThread, NativeView};

use super::entries::{Choice, Entry};
use super::hooks::Hooks;
use super::panel::{Panel, Placed};
use super::popup::{self, Timer};
use super::render::Renderer;
use super::selection;
use super::theme::{Palette, is_dark_for_menu};
use super::{MenuStyle, PageMenu};
use crate::platform::{MenuLook, PageMenuList};

pub(super) type DoneCallback = Box<dyn FnOnce(Option<Choice>)>;

thread_local! {
    static ACTIVE: RefCell<Option<Session>> = const { RefCell::new(None) };
}

pub(super) struct Session {
    mt: MainThread,
    /// The top-level window the menu is over.
    pub owner: HWND,
    pub palette: Palette,
    pub renderer: Renderer,
    anchor: POINT,
    /// The root's, then each open submenu's, inside the one before.
    pub panels: Vec<Panel>,
    /// The keyboard moved last, so the active row has a focus ring.
    pub keyboard_focus: bool,
    pub last_pointer: Option<POINT>,
    hooks: Hooks,
    done: DoneCallback,
    page: Option<PageMenu>,
}

impl Session {
    /// How deep the panel with window `hwnd` is, if it is one of the menu's.
    pub fn depth_of(&self, hwnd: HWND) -> Option<usize> {
        self.panels
            .iter()
            .position(|panel| panel.popup.hwnd == hwnd)
    }

    pub fn panel_of(&mut self, hwnd: HWND) -> Option<&mut Panel> {
        self.panels
            .iter_mut()
            .find(|panel| panel.popup.hwnd == hwnd)
    }

    // Takes the panels past `depth` out, for `close`.
    fn take_after(&mut self, depth: usize) -> Vec<Panel> {
        self.panels.split_off(self.panels.len().min(depth + 1))
    }
}

/// Runs `change` on the menu open now; None if there is none. Nothing in it may
/// make, move, draw at once or destroy a window.
pub(super) fn with<R>(change: impl FnOnce(&mut Session) -> R) -> Option<R> {
    ACTIVE.with(|active| active.borrow_mut().as_mut().map(change))
}

/// `with`, for what Win32 may call at any time, even as the session is
/// borrowed: then there is no answer.
pub(super) fn peek<R>(read: impl FnOnce(&Session) -> R) -> Option<R> {
    ACTIVE.with(|active| active.try_borrow().ok()?.as_ref().map(read))
}

/// A menu to open.
pub(super) struct Opening {
    pub mt: MainThread,
    pub owner: NativeView,
    /// From the top left of `owner`, in logical DIPs.
    pub point: (f64, f64),
    pub look: MenuLook,
    pub entries: Vec<Entry>,
    pub page: Option<PageMenu>,
    /// Runs once, from the event loop, after the menu closes.
    pub done: DoneCallback,
}

/// Opens a menu as the one open, over the top-level window of its owner.
pub(super) fn open(opening: Opening) -> Result<(), String> {
    // Ends the menu open now, if any, which hears that nothing was chosen.
    finish(None);
    let Opening {
        mt,
        owner,
        point,
        look,
        entries,
        page,
        done,
    } = opening;
    if entries.is_empty() {
        mt.later(move |_| done(None));
        return Ok(());
    }

    let view = HWND(owner.as_ptr());
    if view.is_invalid() || !unsafe { IsWindow(Some(view)) }.as_bool() {
        return Err("Target view is no longer valid.".into());
    }
    let root = unsafe { GetAncestor(view, GA_ROOT) };
    let owner = if root.is_invalid() { view } else { root };

    let anchor = on_screen(view, point);
    let renderer = Renderer::new()?;
    let palette = Palette::for_mode(is_dark_for_menu(look == MenuLook::Dark));
    let placed = Placed::at(anchor, &entries, &renderer);
    let upward = placed.is_above(anchor);
    let panel = Panel::new(owner, entries, placed, upward, &palette)?;
    let hwnd = panel.popup.hwnd;
    let session = Session {
        mt,
        owner,
        palette,
        renderer,
        anchor,
        panels: vec![panel],
        keyboard_focus: false,
        last_pointer: None,
        hooks: Hooks::install(),
        done,
        page,
    };
    ACTIVE.with(|active| *active.borrow_mut() = Some(session));
    show(hwnd);
    Ok(())
}

// `point` of `view`, in logical DIPs, in physical screen pixels.
fn on_screen(view: HWND, (x, y): (f64, f64)) -> POINT {
    let scale = f64::from(unsafe { GetDpiForWindow(view) }.max(96)) / 96.0;
    let mut point = POINT {
        x: (x * scale).round() as i32,
        y: (y * scale).round() as i32,
    };
    let _ = unsafe { ClientToScreen(view, &mut point) };
    point
}

// Shows the panel with window `hwnd`, which then opens, if menus animate. Its
// clock starts once it shows, so waiting for DWM never takes its first frames.
fn show(hwnd: HWND) {
    let Some((bounds, opens)) = with(|session| Some(session.panel_of(hwnd)?.start())).flatten()
    else {
        return;
    };
    popup::show(hwnd, bounds);
    if opens {
        with(|session| {
            if let Some(panel) = session.panel_of(hwnd) {
                panel.begin_opening();
            }
        });
    }
}

/// What lists page menu `menu`, if it is the menu open.
pub(super) fn page_listing(menu: ContextMenu) -> Option<(MenuStyle, PageMenuList)> {
    peek(|session| {
        let page = session.page.as_ref()?;
        (page.menu == menu).then(|| (page.style.clone(), page.list))
    })
    .flatten()
}

/// Has the open menu list `entries`, in place. Its submenus close, as the rows
/// they are for may have gone.
pub(super) fn update(entries: Vec<Entry>) {
    if entries.is_empty() {
        return finish(None);
    }
    let updated = with(|session| {
        let submenus = session.take_after(0);
        let placed = Placed::at(session.anchor, &entries, &session.renderer);
        let root = &mut session.panels[0];
        (root.popup.hwnd, root.list(entries, placed), submenus)
    });
    if let Some((hwnd, bounds, submenus)) = updated {
        close(submenus);
        popup::place(hwnd, bounds);
        popup::invalidate(hwnd);
    }
}

/// Ends the open menu, if any, and runs its `done` with `choice` from the event
/// loop.
pub(super) fn finish(choice: Option<Choice>) {
    let Some(session) = ACTIVE.with(|active| active.borrow_mut().take()) else {
        return;
    };
    let Session {
        mt,
        panels,
        hooks,
        done,
        ..
    } = session;
    drop(hooks);
    close(panels);
    mt.later(move |_| done(choice));
}

// Destroys the panels' windows, the innermost first.
fn close(mut panels: Vec<Panel>) {
    while panels.pop().is_some() {}
}

/// Opens the submenu of the row at `index` of the panel at `depth`, in place of
/// any open there. `focus_first`: the keyboard opens it, and goes to its first
/// row.
pub(super) fn open_submenu(depth: usize, index: usize, focus_first: bool) {
    let made = with(|session| {
        let parent = session.panels.get(depth)?;
        if parent.selection.open == Some(index) && session.panels.len() > depth + 1 {
            if focus_first {
                focus_first_row(session, depth + 1);
            }
            return None;
        }
        let entries = selection::submenu(&parent.entries, index)?.to_vec();
        let placed = Placed::beside(parent, index, &entries, &session.renderer);
        let replaced = session.take_after(depth);
        let parent = &mut session.panels[depth];
        parent.selection.open = Some(index);
        parent.selection.pending = None;
        let hwnd = parent.popup.hwnd;
        popup::stop_timer(hwnd, Timer::OpenSubmenu);
        popup::stop_timer(hwnd, Timer::CloseSubmenu);
        Some((
            session.owner,
            session.palette,
            hwnd,
            entries,
            placed,
            replaced,
        ))
    });
    let Some((owner, palette, parent, entries, placed, replaced)) = made.flatten() else {
        return;
    };
    close(replaced);
    let Ok(panel) = Panel::new(owner, entries, placed, false, &palette) else {
        return;
    };
    let hwnd = panel.popup.hwnd;
    // Given back if the menu closed meanwhile, to go once nothing is borrowed.
    let mut panel = Some(panel);
    with(|session| {
        if session.panels.len() > depth {
            session.panels.extend(panel.take());
            if focus_first {
                focus_first_row(session, depth + 1);
            }
        }
    });
    if panel.is_some() {
        return;
    }
    popup::invalidate(parent);
    show(hwnd);
}

fn focus_first_row(session: &mut Session, depth: usize) {
    session.keyboard_focus = true;
    let panel = &mut session.panels[depth];
    panel.selection.active = selection::first(&panel.entries);
    if let Some(first) = panel.selection.active {
        panel.select(first);
    }
}

/// Closes the submenus open from the panel at `depth`.
pub(super) fn close_submenus(depth: usize) {
    let closed = with(|session| {
        let submenus = session.take_after(depth);
        let parent = session.panels.get_mut(depth)?;
        parent.selection.open = None;
        popup::stop_timer(parent.popup.hwnd, Timer::CloseSubmenu);
        Some((parent.popup.hwnd, submenus))
    });
    if let Some((parent, submenus)) = closed.flatten() {
        close(submenus);
        popup::invalidate(parent);
    }
}
