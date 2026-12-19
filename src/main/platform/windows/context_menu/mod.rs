// Native Win32 WinUI 3 Fluent context menu (`WS_POPUP | WS_EX_NOACTIVATE` with
// live Acrylic blur via `ACCENT_ENABLE_ACRYLICBLURBEHIND`, `DWMWCP_ROUND` 8px
// corners, Direct2D + DirectWrite rendering, cascading child popup HWNDs, full
// keyboard navigation, per-monitor DPI scaling, and monitor edge clamping).
//
// Files:
// - mod.rs: session lifecycle, public API, cascading submenu stack, selection;
// - popup.rs: Win32 popup HWND creation, DWM Acrylic/corners/cloak, teardown;
// - input.rs: popup WndProc, hover/click/scroll/open animation, thread hooks;
// - layout.rs: WinUI 3 metrics, DirectWrite sizing, work-area edge clamping;
// - render.rs: Direct2D/DirectWrite/WIC premultiplied BGRA painting;
// - theme.rs: WinUI 3 Fluent 2 light/dark palettes and OS theme queries.

mod input;
mod layout;
mod popup;
mod render;
mod theme;

use std::cell::{Cell, RefCell};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{ClientToScreen, InvalidateRect};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use wren::{MainThread, NativeView};

use crate::platform::{ContextMenuAnchor, ContextMenuEntry, ContextMenuHandle};
use input::{Hooks, install_hooks, uninstall_hooks};
use layout::{
    CONTAINER_PAD_Y, MonitorMetrics, PanelLayout, SUBMENU_OVERLAP_X, compute_panel_layout,
    place_root, place_submenu,
};
use popup::{
    animations_enabled, create_popup_hwnd, destroy_hwnds, initial_open_bounds, register_class,
    show_popup_hwnd,
};
use render::Renderer;
use theme::{Palette, is_dark_for_menu};

const SUBMENU_OPEN_TIMER: usize = 1;
const SUBMENU_CLOSE_TIMER: usize = 2;
const OPEN_ANIM_TIMER: usize = 3;
const SUBMENU_OPEN_DELAY_MS: u32 = 160;
const SUBMENU_CLOSE_DELAY_MS: u32 = 240;
const OPEN_ANIM_DURATION_MS: f32 = 150.0;

type DoneCallback = Box<dyn FnOnce(Option<String>)>;

thread_local! {
    static NEXT_HANDLE: Cell<u64> = const { Cell::new(0) };
    static ACTIVE: RefCell<Option<Session>> = const { RefCell::new(None) };
}

struct Panel {
    hwnd: HWND,
    entries: Vec<ContextMenuEntry>,
    layout: PanelLayout,
    dpi: u32,
    acrylic: bool,
    scroll_y: f32,
    active_index: Option<usize>,
    pressed_index: Option<usize>,
    open_submenu_index: Option<usize>,
    pending_submenu_index: Option<usize>,
    tracking_mouse: bool,
    opened_upward: bool,
    final_rect: RECT,
    current_height_px: i32,
    open_started: Option<Instant>,
    open_progress: f32,
}

struct Session {
    handle: ContextMenuHandle,
    mt: MainThread,
    owner: HWND,
    palette: Palette,
    renderer: Renderer,
    anchor: POINT,
    panels: Vec<Panel>,
    hooks: Hooks,
    keyboard_focus: bool,
    last_mouse_screen: Option<POINT>,
    done: Option<DoneCallback>,
}

/// Current physical screen cursor position, for anchoring mouse/touch menus.
pub fn cursor_screen_pos() -> Option<(i32, i32)> {
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt) }.ok().map(|()| (pt.x, pt.y))
}

/// Shows a native WinUI 3 Fluent context menu owned by `owner_view`'s top-level
/// window and anchored at `anchor`.
pub fn show(
    mt: MainThread,
    owner_view: NativeView,
    anchor: ContextMenuAnchor,
    force_dark: bool,
    entries: Vec<ContextMenuEntry>,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<ContextMenuHandle, String> {
    if entries.is_empty() {
        mt.later(move |_| done(None));
        return Ok(next_handle());
    }

    // Dismiss any previously open native context menu cleanly first.
    finish_session(None, true);

    register_class();

    let view_hwnd = HWND(owner_view.as_ptr());
    if view_hwnd.is_invalid() || !unsafe { IsWindow(Some(view_hwnd)) }.as_bool() {
        return Err("Target view is no longer valid.".into());
    }
    let owner = unsafe { GetAncestor(view_hwnd, GA_ROOT) };
    let owner = if owner.is_invalid() { view_hwnd } else { owner };

    let anchor = match anchor {
        ContextMenuAnchor::Screen(x, y) => POINT { x, y },
        ContextMenuAnchor::Client(x, y) => {
            let view_dpi = unsafe { GetDpiForWindow(view_hwnd) }.max(96);
            let view_scale = f64::from(view_dpi) / 96.0;
            let mut pt = POINT {
                x: (x * view_scale).round() as i32,
                y: (y * view_scale).round() as i32,
            };
            let _ = unsafe { ClientToScreen(view_hwnd, &mut pt) };
            pt
        }
    };

    let renderer = Renderer::new()?;
    let dark = is_dark_for_menu(force_dark);
    let palette = Palette::for_mode(dark);
    let monitor = MonitorMetrics::for_point(anchor);
    let layout = compute_panel_layout(
        &entries,
        monitor.max_menu_height_dip(),
        |s| renderer.measure_label(s),
        |s| renderer.measure_shortcut(s),
    );
    let scale = monitor.scale();
    let width_px = (layout.width_dip * scale).ceil() as i32;
    let height_px = (layout.view_height_dip * scale).ceil() as i32;
    let pos = place_root(anchor, width_px, height_px, monitor.work);

    let final_rect = RECT {
        left: pos.x,
        top: pos.y,
        right: pos.x + width_px,
        bottom: pos.y + height_px,
    };
    let animate = animations_enabled();
    let opened_upward = pos.y + height_px <= anchor.y + 4;
    let (start_y, start_h) = initial_open_bounds(final_rect, opened_upward, animate);

    let (hwnd, acrylic) = create_popup_hwnd(owner, pos.x, start_y, width_px, start_h, palette)?;
    let hooks = install_hooks();
    let handle = next_handle();

    let root_panel = Panel {
        hwnd,
        entries,
        layout,
        dpi: monitor.dpi,
        acrylic,
        scroll_y: 0.0,
        active_index: None,
        pressed_index: None,
        open_submenu_index: None,
        pending_submenu_index: None,
        tracking_mouse: false,
        opened_upward,
        final_rect,
        current_height_px: start_h,
        open_started: None,
        open_progress: if animate { 0.0 } else { 1.0 },
    };

    ACTIVE.with(|cell| {
        *cell.borrow_mut() = Some(Session {
            handle,
            mt,
            owner,
            palette,
            renderer,
            anchor,
            panels: vec![root_panel],
            hooks,
            keyboard_focus: false,
            last_mouse_screen: None,
            done: Some(Box::new(done)),
        });
    });

    show_popup_hwnd(hwnd, pos.x, start_y, width_px, start_h, animate);
    Ok(handle)
}

/// Updates an open native context menu in place (for dynamic Chromium updates).
pub fn update(handle: ContextMenuHandle, entries: Vec<ContextMenuEntry>) {
    if entries.is_empty() {
        close(handle);
        return;
    }

    let resized = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        if session.handle != handle {
            return None;
        }
        // Close any open submenus when root entries change so indices stay valid.
        let to_destroy: Vec<HWND> = session.panels.drain(1..).map(|p| p.hwnd).collect();
        let monitor = MonitorMetrics::for_point(session.anchor);
        let layout = compute_panel_layout(
            &entries,
            monitor.max_menu_height_dip(),
            |s| session.renderer.measure_label(s),
            |s| session.renderer.measure_shortcut(s),
        );
        let scale = monitor.scale();
        let width_px = (layout.width_dip * scale).ceil() as i32;
        let height_px = (layout.view_height_dip * scale).ceil() as i32;
        let pos = place_root(session.anchor, width_px, height_px, monitor.work);

        let root = &mut session.panels[0];
        let prev_active = root.active_index;
        root.entries = entries;
        root.layout = layout;
        root.dpi = monitor.dpi;
        root.open_submenu_index = None;
        root.pending_submenu_index = None;
        root.pressed_index = None;
        root.scroll_y = root.scroll_y.clamp(0.0, root.layout.max_scroll());
        root.active_index = prev_active.filter(|&i| is_selectable(&root.entries, i));
        root.final_rect = RECT {
            left: pos.x,
            top: pos.y,
            right: pos.x + width_px,
            bottom: pos.y + height_px,
        };
        root.current_height_px = height_px;
        root.open_started = None;
        root.open_progress = 1.0;
        Some((root.hwnd, pos, width_px, height_px, to_destroy))
    });

    if let Some((hwnd, pos, width_px, height_px, to_destroy)) = resized {
        destroy_hwnds(&to_destroy);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                pos.x,
                pos.y,
                width_px,
                height_px,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

/// Closes an open native context menu without invoking its `done` callback.
pub fn close(handle: ContextMenuHandle) {
    let matches = ACTIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .is_some_and(|session| session.handle == handle)
    });
    if matches {
        finish_session(None, false);
    }
}

fn next_handle() -> ContextMenuHandle {
    NEXT_HANDLE.with(|cell| {
        let next = cell.get().wrapping_add(1).max(1);
        cell.set(next);
        ContextMenuHandle(next)
    })
}

fn finish_session(choice: Option<String>, notify: bool) {
    let Some(mut session) = ACTIVE.with(|cell| cell.borrow_mut().take()) else {
        return;
    };
    uninstall_hooks(&session.hooks);
    let hwnds: Vec<HWND> = session.panels.iter().map(|p| p.hwnd).collect();
    destroy_hwnds(&hwnds);
    if notify && let Some(done) = session.done.take() {
        session.mt.later(move |_| done(choice));
    }
}

fn is_menu_hwnd(hwnd: HWND) -> bool {
    ACTIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .is_some_and(|session| session.panels.iter().any(|p| p.hwnd == hwnd))
    })
}

fn panel_index_of(session: &Session, hwnd: HWND) -> Option<usize> {
    session.panels.iter().position(|p| p.hwnd == hwnd)
}

fn is_selectable(entries: &[ContextMenuEntry], index: usize) -> bool {
    match entries.get(index) {
        Some(ContextMenuEntry::Item { enabled, .. })
        | Some(ContextMenuEntry::Submenu { enabled, .. }) => *enabled,
        _ => false,
    }
}

fn is_enabled_submenu(entries: &[ContextMenuEntry], index: usize) -> bool {
    matches!(
        entries.get(index),
        Some(ContextMenuEntry::Submenu {
            enabled: true,
            items,
            ..
        }) if !items.is_empty()
    )
}

fn first_selectable(entries: &[ContextMenuEntry]) -> Option<usize> {
    (0..entries.len()).find(|&i| is_selectable(entries, i))
}

fn last_selectable(entries: &[ContextMenuEntry]) -> Option<usize> {
    (0..entries.len())
        .rev()
        .find(|&i| is_selectable(entries, i))
}

fn step_selectable(
    entries: &[ContextMenuEntry],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = entries.len();
    if len == 0 {
        return None;
    }
    let start = match current {
        Some(i) => i as isize,
        None => {
            return if delta >= 0 {
                first_selectable(entries)
            } else {
                last_selectable(entries)
            };
        }
    };
    for step in 1..=len {
        let candidate = ((start + delta * step as isize).rem_euclid(len as isize)) as usize;
        if is_selectable(entries, candidate) {
            return Some(candidate);
        }
    }
    None
}

fn next_matching_letter(
    entries: &[ContextMenuEntry],
    current: Option<usize>,
    ch: char,
) -> Option<usize> {
    let len = entries.len();
    if len == 0 {
        return None;
    }
    let target = ch.to_ascii_lowercase();
    let start = current.map_or(0, |i| (i + 1) % len);
    for offset in 0..len {
        let idx = (start + offset) % len;
        if !is_selectable(entries, idx) {
            continue;
        }
        let label = match &entries[idx] {
            ContextMenuEntry::Item { label, .. } | ContextMenuEntry::Submenu { label, .. } => {
                label.as_str()
            }
            ContextMenuEntry::Separator => continue,
        };
        if label
            .chars()
            .next()
            .is_some_and(|first| first.to_ascii_lowercase() == target)
        {
            return Some(idx);
        }
    }
    None
}

// --- Submenu stack management -----------------------------------------------

fn open_submenu_at(parent_depth: usize, row_index: usize, focus_first: bool) {
    struct SubmenuSpec {
        owner: HWND,
        parent_hwnd: HWND,
        palette: Palette,
        entries: Vec<ContextMenuEntry>,
        layout: PanelLayout,
        dpi: u32,
        pos: POINT,
        width_px: i32,
        height_px: i32,
        to_destroy: Vec<HWND>,
    }

    let spec = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        if parent_depth >= session.panels.len() {
            return None;
        }
        if session.panels[parent_depth].open_submenu_index == Some(row_index)
            && session.panels.len() > parent_depth + 1
        {
            if focus_first {
                let child = &mut session.panels[parent_depth + 1];
                child.active_index = first_selectable(&child.entries);
                if let Some(idx) = child.active_index {
                    child.scroll_y = child.layout.scroll_into_view(idx, child.scroll_y);
                }
                session.keyboard_focus = true;
                let hwnd = child.hwnd;
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            }
            return None;
        }

        let child_entries = match session.panels[parent_depth].entries.get(row_index) {
            Some(ContextMenuEntry::Submenu {
                enabled: true,
                items,
                ..
            }) if !items.is_empty() => items.clone(),
            _ => return None,
        };

        let parent = &session.panels[parent_depth];
        let parent_hwnd = parent.hwnd;
        let mut parent_rect = RECT::default();
        let _ = unsafe { GetWindowRect(parent_hwnd, &mut parent_rect) };
        let parent_scale = parent.dpi as f32 / 96.0;
        let row_top_dip = parent.layout.rows[row_index].y - parent.scroll_y;
        let row_top_screen_y = parent_rect.top + (row_top_dip * parent_scale).round() as i32;

        let monitor = MonitorMetrics::for_point(POINT {
            x: parent_rect.right,
            y: row_top_screen_y,
        });
        let layout = compute_panel_layout(
            &child_entries,
            monitor.max_menu_height_dip(),
            |s| session.renderer.measure_label(s),
            |s| session.renderer.measure_shortcut(s),
        );
        let child_scale = monitor.scale();
        let width_px = (layout.width_dip * child_scale).ceil() as i32;
        let height_px = (layout.view_height_dip * child_scale).ceil() as i32;
        let pad_top_px = (CONTAINER_PAD_Y * child_scale).round() as i32;
        let overlap_px = (SUBMENU_OVERLAP_X * child_scale).round() as i32;
        let pos = place_submenu(
            parent_rect,
            row_top_screen_y,
            pad_top_px,
            overlap_px,
            width_px,
            height_px,
            monitor.work,
        );

        let to_destroy: Vec<HWND> = session
            .panels
            .drain((parent_depth + 1)..)
            .map(|p| p.hwnd)
            .collect();

        let parent_mut = &mut session.panels[parent_depth];
        parent_mut.open_submenu_index = Some(row_index);
        parent_mut.pending_submenu_index = None;

        Some(SubmenuSpec {
            owner: session.owner,
            parent_hwnd,
            palette: session.palette,
            entries: child_entries,
            layout,
            dpi: monitor.dpi,
            pos,
            width_px,
            height_px,
            to_destroy,
        })
    });

    let Some(spec) = spec else {
        return;
    };

    unsafe {
        let _ = KillTimer(Some(spec.parent_hwnd), SUBMENU_OPEN_TIMER);
        let _ = KillTimer(Some(spec.parent_hwnd), SUBMENU_CLOSE_TIMER);
    }
    destroy_hwnds(&spec.to_destroy);

    let final_rect = RECT {
        left: spec.pos.x,
        top: spec.pos.y,
        right: spec.pos.x + spec.width_px,
        bottom: spec.pos.y + spec.height_px,
    };
    let animate = animations_enabled();
    let (start_y, start_h) = initial_open_bounds(final_rect, false, animate);

    let Ok((hwnd, acrylic)) = create_popup_hwnd(
        spec.owner,
        spec.pos.x,
        start_y,
        spec.width_px,
        start_h,
        spec.palette,
    ) else {
        return;
    };

    let active_index = focus_first
        .then(|| first_selectable(&spec.entries))
        .flatten();
    let inserted = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return false;
        };
        if parent_depth >= session.panels.len() {
            return false;
        }
        if focus_first {
            session.keyboard_focus = true;
        }
        session.panels.push(Panel {
            hwnd,
            entries: spec.entries,
            layout: spec.layout,
            dpi: spec.dpi,
            acrylic,
            scroll_y: 0.0,
            active_index,
            pressed_index: None,
            open_submenu_index: None,
            pending_submenu_index: None,
            tracking_mouse: false,
            opened_upward: false,
            final_rect,
            current_height_px: start_h,
            open_started: None,
            open_progress: if animate { 0.0 } else { 1.0 },
        });
        true
    });

    if !inserted {
        destroy_hwnds(&[hwnd]);
        return;
    }

    unsafe {
        let _ = InvalidateRect(Some(spec.parent_hwnd), None, false);
    }
    show_popup_hwnd(hwnd, spec.pos.x, start_y, spec.width_px, start_h, animate);
}

fn close_submenus_after(parent_depth: usize) {
    let cleanup = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        if parent_depth >= session.panels.len() {
            return None;
        }
        let to_destroy: Vec<HWND> = session
            .panels
            .drain((parent_depth + 1)..)
            .map(|p| p.hwnd)
            .collect();
        let parent = &mut session.panels[parent_depth];
        parent.open_submenu_index = None;
        Some((parent.hwnd, to_destroy))
    });

    if let Some((parent_hwnd, to_destroy)) = cleanup {
        unsafe {
            let _ = KillTimer(Some(parent_hwnd), SUBMENU_CLOSE_TIMER);
        }
        destroy_hwnds(&to_destroy);
        unsafe {
            let _ = InvalidateRect(Some(parent_hwnd), None, false);
        }
    }
}
