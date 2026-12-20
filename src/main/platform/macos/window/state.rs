// A page's window minimised into the Dock, zoomed to fill its screen as its
// zoom button does, or neither.

use wren::WindowState;

use super::PageWindow;

impl PageWindow {
    pub fn set_state(&self, state: WindowState) {
        let window = &self.window;
        match state {
            WindowState::Minimized => window.miniaturize(None),
            WindowState::Zoomed => {
                if window.isMiniaturized() {
                    window.deminiaturize(None);
                }
                // Full screen fills the screen already.
                if !self.is_full_screen() && !window.isZoomed() {
                    window.zoom(None);
                }
            }
            WindowState::Normal => {
                if window.isMiniaturized() {
                    window.deminiaturize(None);
                }
                if self.is_full_screen() {
                    self.set_full_screen(false);
                } else if window.isZoomed() {
                    window.zoom(None);
                }
            }
        }
    }

    pub fn request_close(&self) {
        self.window.performClose(None);
    }

    // Windows' alone: macOS zooms a window rather than maximising it, and
    // draws its own buttons.

    pub fn windows_is_maximized(&self) -> bool {
        false
    }

    pub fn windows_watch_maximized(&self, _changed: impl Fn(bool) + 'static) {}

    pub fn windows_set_maximize_button(&self, _rect: Option<(f64, f64, f64, f64)>) {}

    pub fn windows_is_maximize_hovered(&self) -> bool {
        false
    }

    pub fn windows_watch_maximize_hovered(&self, _changed: impl Fn(bool) + 'static) {}

    pub fn windows_show_system_menu(&self, _at: (f64, f64)) {}
}
