//! Windows keep their share of the screen: on every screen the browser may run on, the grid
//! the page picks still gives the menu most of the room, and the making of the hero no less
//! than it has now.

use code2quest::app::{Ctx, demo};
use code2quest::web::proto::grid_for;
use ratatui::buffer::Buffer;

/// (device width, height, pixel ratio %): laptops, 1080p, 1440p, 4K at 1x and 2x, an
/// ultrawide, a 4652x2738 display and a nearly square window on it.
const SCREENS: [(u32, u32, u32); 11] = [
    (1440, 900, 100),
    (2880, 1800, 200),
    (1920, 1080, 100),
    (2560, 1440, 100),
    (5120, 2880, 200),
    (3840, 2160, 100),
    (3840, 2160, 200),
    (2560, 1080, 100),
    (4652, 2738, 200),
    (2702, 2276, 200),
    (1280, 1024, 100),
];

/// Width and height, in cells, of the window whose top border carries `title`, with round
/// corners or square ones.
fn window(buf: &Buffer, title: &str) -> (u16, u16) {
    let (w, h) = (buf.area.width, buf.area.height);
    let sym = |x: u16, y: u16| buf[(x, y)].symbol();
    for y in 0..h {
        let row: String = (0..w).map(|x| sym(x, y)).collect();
        let Some(at) = row.find(title) else { continue };
        let at = row[..at].chars().count() as u16;
        let left = (0..at)
            .rev()
            .find(|&x| matches!(sym(x, y), "╭" | "┌"))
            .expect("a corner");
        let right = (at..w)
            .find(|&x| matches!(sym(x, y), "╮" | "┐"))
            .expect("a corner");
        let bottom = (y..h)
            .find(|&b| matches!(sym(left, b), "╰" | "└"))
            .expect("a corner");
        return (right - left + 1, bottom - y + 1);
    }
    panic!("no window titled {title}");
}

#[test]
fn windows_keep_their_share_of_every_screen() {
    let ctx = || Ctx::boot(None).expect("content loads");
    let menu = demo::screen(ctx(), "menu");
    for (sw, sh, ratio) in SCREENS {
        let (cols, rows, _) = grid_for(sw, sh, ratio, 0);
        let pct = |part: u16, whole: u16| u32::from(part) * 100 / u32::from(whole);

        let (w, h) = window(&demo::render(&menu, cols, rows), "Menu");
        assert!(
            pct(w, cols) >= 35 && pct(h, rows) >= 60,
            "{sw}x{sh}: menu {w}x{h} on {cols}x{rows}"
        );
    }
}

/// The least of each of `SCREENS`, in the same order, that the making of the hero covers:
/// width and height in percent. It grows by whole sizes of the font, so not all alike.
const CREATOR: [(u32, u32); SCREENS.len()] = [
    (90, 86),
    (67, 64),
    (67, 71),
    (76, 80),
    (63, 66),
    (67, 71),
    (67, 71),
    (50, 71),
    (69, 71),
    (96, 68),
    (100, 76),
];

#[test]
fn the_making_of_the_hero_keeps_its_share_of_every_screen() {
    let app = demo::screen(Ctx::boot(None).expect("content loads"), "create");
    for ((sw, sh, ratio), (least_w, least_h)) in SCREENS.into_iter().zip(CREATOR) {
        let (cols, rows, _) = grid_for(sw, sh, ratio, 0);
        app.surface.take_layers();
        demo::render(&app, cols, rows);
        let layers = app.surface.take_layers();
        assert_eq!(layers.len(), 1, "{sw}x{sh}: one picture");
        let page = layers[0].area;
        let w = u32::from(page.width) * 100 / u32::from(cols);
        let h = u32::from(page.height) * 100 / u32::from(rows);
        assert!(
            w >= least_w && h >= least_h,
            "{sw}x{sh}: {w}% x {h}%, not {least_w}% x {least_h}%"
        );
    }
}
