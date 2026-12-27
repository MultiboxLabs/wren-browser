// A panel's opening: it grows to its full height out of the edge at the pointer,
// as its rows fade in and slide into place (draw.rs).

use std::time::Duration;

use windows::Win32::Foundation::RECT;

const LASTS_MS: f32 = 150.0;
const START_RATIO: f32 = 0.72;
// A panel no taller than this shows at its full height at once.
const LEAST_HEIGHT: i32 = 40;

#[derive(Clone, Copy, Debug)]
pub(super) struct OpenAnimation {
    full: RECT,
    /// It is above the pointer, and grows up.
    upward: bool,
    height: i32,
    /// From 0 to 1, eased.
    progress: f32,
}

impl OpenAnimation {
    /// The opening of a panel that ends up at `full`, or with `animate` off, is
    /// there from the start.
    pub fn new(full: RECT, upward: bool, animate: bool) -> OpenAnimation {
        OpenAnimation {
            full,
            upward,
            height: if animate {
                start_height(full)
            } else {
                full.bottom - full.top
            },
            progress: if animate { 0.0 } else { 1.0 },
        }
    }

    /// Where the panel is now.
    pub fn bounds(&self) -> RECT {
        let mut bounds = self.full;
        if self.upward {
            bounds.top = bounds.bottom - self.height;
        } else {
            bounds.bottom = bounds.top + self.height;
        }
        bounds
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn is_upward(&self) -> bool {
        self.upward
    }

    pub fn is_over(&self) -> bool {
        self.progress >= 1.0
    }

    /// Goes to where it is `elapsed` after it began, and answers whether that
    /// changed the panel's bounds.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        let linear = (elapsed.as_secs_f32() * 1000.0 / LASTS_MS).clamp(0.0, 1.0);
        self.progress = 1.0 - (1.0 - linear).powi(3);
        let (start, end) = (start_height(self.full), self.full.bottom - self.full.top);
        let height = start + ((end - start) as f32 * self.progress).round() as i32;
        std::mem::replace(&mut self.height, height) != height
    }
}

fn start_height(full: RECT) -> i32 {
    let height = full.bottom - full.top;
    if height <= LEAST_HEIGHT {
        return height;
    }
    ((height as f32 * START_RATIO).round() as i32).clamp(LEAST_HEIGHT, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: RECT = RECT {
        left: 10,
        top: 100,
        right: 210,
        bottom: 300,
    };

    #[test]
    fn grows_out_of_the_edge_at_the_pointer() {
        for upward in [false, true] {
            let mut opening = OpenAnimation::new(FULL, upward, true);
            let start = opening.bounds();
            assert_eq!(start.bottom - start.top, 144);
            let still = if upward { start.bottom } else { start.top };
            assert_eq!(still, if upward { FULL.bottom } else { FULL.top });
            assert!(opening.advance(Duration::from_millis(75)));
            assert!(!opening.is_over());
            assert!(opening.advance(Duration::from_millis(150)));
            assert!(opening.is_over());
            assert_eq!(opening.bounds(), FULL);
            assert!(!opening.advance(Duration::from_secs(1)));
        }
    }

    #[test]
    fn is_there_at_once_without_animations_or_room_to_grow() {
        let still = OpenAnimation::new(FULL, false, false);
        assert!(still.is_over());
        assert_eq!(still.bounds(), FULL);
        let short = RECT {
            bottom: 136,
            ..FULL
        };
        assert_eq!(OpenAnimation::new(short, false, true).bounds(), short);
    }
}
