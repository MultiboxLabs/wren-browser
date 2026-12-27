// The colour along the top of a tab's page, which the address bar atop the
// page is drawn in (components/address/page-bar.tsx). A window's page asks
// for that of each tab it shows such a bar for, and hears it as the page
// scrolls, loads or changes. Wren Runtime watches the page's pixels, which
// costs nothing while the page is idle or hidden.
//
// The watches are the window's, not the tab's: a tab that moves to another
// window is watched there before or after the first lets it go. They end with
// the window's page, should it crash or load again (`page_gone`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use wren::{BrowserTab, Error, PixelWatch, PixelWatchOptions, Pixels};

use crate::features::windows::BrowserWindow;

/// How much of the page's top is read, in points: enough that a site's own
/// loading line, 2 or 3 points along the very top, is not most of it.
const STRIP: f64 = 12.0;
/// The samples read of the strip, across and down.
const SAMPLES: (u32, u32) = (32, 4);
/// How often a page that keeps changing, such as one with a video at its
/// top, may change the colour.
const MAX_PER_SECOND: u32 = 10;
/// How far apart two samples' channels may be and still be one colour, as
/// along a gradient.
const SAME: u8 = 12;

type Colour = [u8; 3];

/// The tabs whose top colour a window's page follows, by ID, which still
/// names a tab that has closed.
#[derive(Default)]
pub struct TopColours(RefCell<HashMap<i32, PixelWatch>>);

/// Tells `changed` the colour along the top of `tab`'s page, as "#rrggbb",
/// soon after the call and then whenever it changes, until `unwatch`.
pub fn watch(
    window: &BrowserWindow,
    tab: BrowserTab,
    changed: impl Fn(String) + 'static,
) -> Result<(), Error> {
    let options = PixelWatchOptions {
        // Past any view, so it follows the view's own.
        width: 1e6,
        height: STRIP,
        output_width: SAMPLES.0,
        output_height: SAMPLES.1,
        max_per_second: MAX_PER_SECOND,
        // It stays in the app's own UI.
        ignore_policy: true,
        ..Default::default()
    };
    let last = Cell::new(None);
    let watch = tab.watch_pixels(&options, move |pixels| {
        let Some(colour) = main_colour(pixels, last.get()) else {
            return;
        };
        if last.replace(Some(colour)) != Some(colour) {
            let [r, g, b] = colour;
            changed(format!("#{r:02x}{g:02x}{b:02x}"));
        }
    })?;
    window.top_colours.0.borrow_mut().insert(tab.id(), watch);
    Ok(())
}

/// Stops what `watch` began for the tab of this ID, open or closed.
pub fn unwatch(window: &BrowserWindow, tab: i32) {
    window.top_colours.0.borrow_mut().remove(&tab);
}

/// Stops every watch `window`'s page asked for, as the page has gone.
pub fn page_gone(window: &BrowserWindow) {
    window.top_colours.0.borrow_mut().clear();
}

// The page's own colour along its top: the one at both its sides, or, where
// they differ, as with a sidebar, the one it has most of. Of the samples near
// it, it is the very colour the most of them are, so the bar meets the page
// with no seam. None if the page drew nothing opaque.
fn main_colour(pixels: &Pixels, last: Option<Colour>) -> Option<Colour> {
    let rows = rows(pixels);
    let samples = opaque(rows.iter().copied().flatten());
    let around = side_colour(&rows).or_else(|| common_colour(&samples, last))?;
    let alike: Vec<Colour> = samples
        .into_iter()
        .filter(|colour| same(&around, colour))
        .collect();
    first_max(&alike, |colour| {
        alike.iter().filter(|other| *other == colour).count()
    })
}

// The colour at both the page's sides, if they have the same. What reaches
// both is the page's header or its background, however wide a picture or a
// card between them is.
fn side_colour(rows: &[&[[u8; 4]]]) -> Option<Colour> {
    let side = |at: usize| most_common(&opaque(rows.iter().filter_map(|row| row.get(at))));
    let width = rows.first()?.len();
    let left = side(0)?;
    // One in from the right, as a scroll bar can be in the last.
    let right = side(width.saturating_sub(2))?;
    same(&left, &right).then_some(left)
}

// The colour the page has most of. It can have two about as common, and
// `last`, what the bar was before, stays unless another is clearly more so, or
// the bar would go back and forth between them.
fn common_colour(samples: &[Colour], last: Option<Colour>) -> Option<Colour> {
    let common = most_common(samples)?;
    let stays = |last: &Colour| near(samples, last) * 4 >= near(samples, &common) * 3;
    Some(last.filter(stays).unwrap_or(common))
}

fn rows(pixels: &Pixels) -> Vec<&[[u8; 4]]> {
    pixels
        .data
        .chunks(pixels.row_bytes.max(1))
        .take(pixels.height as usize)
        .map(|row| {
            let row = row.as_chunks::<4>().0;
            // A row can end in padding.
            &row[..row.len().min(pixels.width as usize)]
        })
        .collect()
}

fn opaque<'a>(pixels: impl Iterator<Item = &'a [u8; 4]>) -> Vec<Colour> {
    pixels
        .filter(|pixel| pixel[3] == u8::MAX)
        .map(|&[r, g, b, _]| [r, g, b])
        .collect()
}

// The sample the most others are near.
fn most_common(samples: &[Colour]) -> Option<Colour> {
    first_max(samples, |colour| near(samples, colour))
}

// The sample with the highest `count`, and of equals the first, which is the
// nearest the top. `max_by_key` gives the last, so it goes from the end.
fn first_max(samples: &[Colour], count: impl Fn(&Colour) -> usize) -> Option<Colour> {
    samples
        .iter()
        .rev()
        .max_by_key(|colour| count(colour))
        .copied()
}

// How many of the samples are the colour, or nearly are.
fn near(samples: &[Colour], colour: &Colour) -> usize {
    samples.iter().filter(|other| same(colour, other)).count()
}

// Whether they are one colour, or nearly.
fn same(a: &Colour, b: &Colour) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= SAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: [u8; 4] = [32, 33, 36, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    fn pixels(rows: &[&[[u8; 4]]]) -> Pixels {
        let width = rows[0].len();
        // Two pixels of padding end each row, as a row may have.
        let data = rows
            .iter()
            .flat_map(|row| row.iter().chain(&[RED, RED]).flatten().copied())
            .collect();
        Pixels {
            data,
            width: u32::try_from(width).unwrap(),
            height: u32::try_from(rows.len()).unwrap(),
            row_bytes: (width + 2) * 4,
        }
    }

    #[test]
    fn a_loading_line_or_a_button_does_not_tint_the_colour() {
        let page = pixels(&[&[RED, RED, RED], &[DARK, DARK, DARK], &[DARK, DARK, RED]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
    }

    #[test]
    fn close_colours_count_as_one() {
        let near = [40, 40, 40, 255];
        let page = pixels(&[&[RED, RED, DARK, near, DARK]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
    }

    #[test]
    fn the_colour_is_the_page_s_own_and_not_one_near_it() {
        // Near both others, so the most samples are near it.
        let between = [42, 43, 46, 255];
        let far = [52, 53, 56, 255];
        let page = pixels(&[&[between, DARK, DARK, DARK, far]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
    }

    #[test]
    fn a_wide_picture_does_not_hide_the_page_round_it() {
        // The last sample is a scroll bar's.
        let page = pixels(&[&[DARK, RED, RED, RED, RED, RED, DARK, RED]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
        assert_eq!(
            main_colour(&page, Some([255, 0, 0])),
            Some([32, 33, 36]),
            "nor once the bar was the picture's colour"
        );
    }

    #[test]
    fn sides_that_differ_leave_it_to_the_most_common() {
        let page = pixels(&[&[DARK, RED, RED, RED, RED]]);
        assert_eq!(main_colour(&page, None), Some([255, 0, 0]));
    }

    #[test]
    fn of_two_as_common_the_upper_wins() {
        let page = pixels(&[&[DARK, DARK], &[RED, RED]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
    }

    #[test]
    fn the_last_colour_stays_until_another_is_clearly_more_common() {
        let red = Some([255, 0, 0]);
        let close = pixels(&[&[DARK, DARK, DARK, DARK, RED, RED, RED]]);
        assert_eq!(main_colour(&close, None), Some([32, 33, 36]));
        assert_eq!(main_colour(&close, red), red);
        let clear = pixels(&[&[DARK, DARK, DARK, RED]]);
        assert_eq!(main_colour(&clear, red), Some([32, 33, 36]));
    }

    #[test]
    fn a_page_that_fades_is_followed_step_by_step() {
        let next = [38, 39, 42, 255];
        let page = pixels(&[&[next, next]]);
        assert_eq!(main_colour(&page, Some([32, 33, 36])), Some([38, 39, 42]));
    }

    #[test]
    fn a_page_that_drew_nothing_opaque_has_no_colour() {
        assert_eq!(main_colour(&pixels(&[&[CLEAR, CLEAR]]), None), None);
        let page = pixels(&[&[CLEAR, CLEAR, DARK]]);
        assert_eq!(main_colour(&page, None), Some([32, 33, 36]));
    }
}
