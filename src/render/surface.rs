//! Where pixel art ends up. The cells only carry the text: art is sent as images at full
//! resolution, shown under the text grid at a whole number of device pixels per art pixel,
//! and the cells it covers are left as holes the image shows through. Text can also lie over
//! the art on a veil: a background the art shows through, dimmed.

use super::canvas::Canvas;
use super::png::{CH, CW};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::cell::RefCell;

/// The symbol of a cell that shows the image beneath it.
pub const HOLE: &str = "\u{E000}";

/// How opaque a veiled cell's background is, out of 255: the art under it shows, dimmed.
pub const VEIL_ALPHA: u8 = 184;

/// The least art, in pixels, an image area shows across and down: twenty 16 px tiles by
/// twelve. The zoom is the largest whole number that still leaves this much.
pub const AIM: (u32, u32) = (20 * 16, 12 * 16);
/// The same for a map shown wide (`MapFile::wide`): thirty tiles by eighteen.
pub const AIM_WIDE: (u32, u32) = (30 * 16, 18 * 16);

/// An image under the cells of `area`, `zoom` device pixels per art pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub area: Rect,
    pub zoom: u32,
    pub canvas: Canvas,
}

#[derive(Debug)]
pub struct Surface {
    /// Device pixels per cell, across and down.
    cell: (u32, u32),
    /// The page's window in device pixels: up to a cell more than the grid each way.
    window: (u32, u32),
    layers: RefCell<Vec<Layer>>,
    veils: RefCell<Vec<Rect>>,
}

impl Default for Surface {
    /// Cells of the bitmap font at scale 2, until the page says its size.
    fn default() -> Surface {
        Surface {
            cell: (CW as u32 * 2, CH as u32 * 2),
            window: (0, 0),
            layers: RefCell::default(),
            veils: RefCell::default(),
        }
    }
}

impl Surface {
    /// Cells of `w` x `h` device pixels; a zero size is ignored.
    pub fn set_cell_size(&mut self, (w, h): (u32, u32)) {
        if w > 0 && h > 0 {
            self.cell = (w, h);
        }
    }

    /// The page's window is `size` device pixels.
    pub fn set_window(&mut self, size: (u32, u32)) {
        self.window = size;
    }

    /// Device pixels per cell, across and down.
    pub fn cell(&self) -> (u32, u32) {
        self.cell
    }

    /// Device pixels per art pixel for an image over `area` that shows at least `aim` art
    /// pixels (`AIM` or `AIM_WIDE`).
    fn zoom(&self, area: Rect, (aim_w, aim_h): (u32, u32)) -> u32 {
        let (cw, ch) = self.cell;
        let (w, h) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        (w / aim_w).min(h / aim_h).max(1)
    }

    /// The size in art pixels of the canvas to draw for `area`, aiming at `aim`.
    pub fn size(&self, area: Rect, aim: (u32, u32)) -> (i32, i32) {
        let (cw, ch) = self.cell;
        let z = self.zoom(area, aim);
        (
            (u32::from(area.width) * cw / z) as i32,
            (u32::from(area.height) * ch / z) as i32,
        )
    }

    /// `size` rounded up: drawn at this size, a canvas painted over `area` covers all of it,
    /// running less than an art pixel past its edges.
    pub fn size_covering(&self, area: Rect) -> (i32, i32) {
        let (cw, ch) = self.cell;
        let z = self.zoom(area, AIM);
        (
            (u32::from(area.width) * cw).div_ceil(z) as i32,
            (u32::from(area.height) * ch).div_ceil(z) as i32,
        )
    }

    /// Show `canvas`, drawn at `size(area, aim)`, in `area`.
    pub fn paint(&self, buf: &mut Buffer, area: Rect, aim: (u32, u32), canvas: &Canvas) {
        self.push(buf, area, self.zoom(area, aim), canvas.clone());
    }

    /// Show `canvas` from the top left of `area` with square art pixels half a cell tall,
    /// two to a cell down and one across: small art such as portraits and the minimap.
    /// Whatever does not fit is cut off, and the cells right of or below it are left alone.
    pub fn paint_small(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) {
        let cols = canvas.width.min(usize::from(area.width));
        let rows = (canvas.height / 2).min(usize::from(area.height));
        if cols == 0 || rows == 0 {
            return;
        }
        let mut cut = Canvas::new(cols, rows * 2, canvas.get(0, 0));
        cut.blit(canvas, 0, 0);
        let (cw, ch) = self.cell;
        let zoom = cw.min(ch / 2).max(1);
        let area = Rect::new(area.x, area.y, cols as u16, rows as u16);
        self.push(buf, area, zoom, cut);
    }

    /// Show `canvas` centred on the cells of `area`, one art pixel to a pixel of the text
    /// font: a canvas of `area.width * CW` x `area.height * CH` covers its cells exactly, and
    /// art drawn on rows 2 to 8 of a cell lines up with the capitals and digits of its text.
    /// For the interface's own small art: icons, bars and portraits.
    pub fn paint_fine(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) {
        let zoom = (self.cell.0 / CW as u32).max(1);
        self.push(buf, area, zoom, canvas.clone());
    }

    fn push(&self, buf: &mut Buffer, area: Rect, zoom: u32, canvas: Canvas) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.reset();
                    cell.set_symbol(HOLE);
                }
            }
        }
        self.layers.borrow_mut().push(Layer { area, zoom, canvas });
    }

    /// Darken every image painted so far that lies wholly inside `area`, by `amount` toward
    /// black (0 leaves them, 1 makes them black): the world behind a window over it.
    pub fn dim(&self, area: Rect, amount: f32) {
        for layer in self.layers.borrow_mut().iter_mut() {
            if area.intersection(layer.area) == layer.area {
                layer.canvas.tint(crate::render::Rgb(0, 0, 0), amount);
            }
        }
    }

    /// The images painted since the last call, bottom first.
    pub fn take_layers(&self) -> Vec<Layer> {
        std::mem::take(&mut self.layers.borrow_mut())
    }

    /// Let the art under the cells of `area` show through their background, dimmed
    /// (`VEIL_ALPHA`). Their text stays solid. Holes under it stay holes.
    pub fn veil(&self, area: Rect) {
        if !area.is_empty() {
            self.veils.borrow_mut().push(area);
        }
    }

    /// The veiled areas since the last call.
    pub fn take_veils(&self) -> Vec<Rect> {
        std::mem::take(&mut self.veils.borrow_mut())
    }

    /// What a full-screen picture over `area` has to fill, in device pixels: the window, which
    /// leaves a strip narrower than a cell around the grid, or the grid while the window is
    /// not known.
    fn screen(&self, area: Rect) -> (u32, u32) {
        let fill = |cells: u16, cell: u32, window: u32| {
            let grid = u32::from(cells) * cell;
            if (grid..grid + cell).contains(&window) {
                window
            } else {
                grid
            }
        };
        (
            fill(area.width, self.cell.0, self.window.0),
            fill(area.height, self.cell.1, self.window.1),
        )
    }

    /// A full-screen picture of `art` pixels that must cover `area` like `object-fit: cover`:
    /// the smallest whole zoom at which it fills both the width and the height, and the canvas
    /// to draw at it, never larger than the picture. The browser centres it on the grid.
    pub fn cover(&self, area: Rect, art: (u32, u32)) -> (u32, (i32, i32)) {
        let (w, h) = self.screen(area);
        let zoom = w
            .div_ceil(art.0.max(1))
            .max(h.div_ceil(art.1.max(1)))
            .max(1);
        (zoom, (w.div_ceil(zoom) as i32, h.div_ceil(zoom) as i32))
    }

    /// The same for a picture that goes on sideways as far as it has to (the title): the
    /// smallest whole zoom at which `art_h` rows fill the height. The canvas reaches a cell
    /// past every edge.
    pub fn cover_height(&self, area: Rect, art_h: u32) -> (u32, (i32, i32)) {
        let (cw, ch) = self.cell;
        let (w, h) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        let zoom = h.div_ceil(art_h.max(1)).max(1);
        let size = |px: u32, cell: u32| (px + 2 * cell).div_ceil(zoom) as i32;
        (zoom, (size(w, cw), size(h, ch)))
    }

    /// Show `canvas` in `area` at `zoom` device pixels per art pixel, centred on it.
    pub fn paint_at(&self, buf: &mut Buffer, area: Rect, zoom: u32, canvas: &Canvas) {
        self.push(buf, area, zoom.max(1), canvas.clone());
    }

    /// Show `canvas` whole from the top left of `area`, at the largest whole zoom that fits
    /// (at least 1, cut to the area if even that does not fit): portraits and figures whose
    /// size depends on the art. Only the cells it covers become holes; the canvas is padded to
    /// whole cells with its top left colour, so draw it on its own background. Returns the cells
    /// it covers (empty when there is nothing to show).
    pub fn paint_fit(&self, buf: &mut Buffer, area: Rect, canvas: &Canvas) -> Rect {
        let (cw, ch) = self.cell;
        let (aw, ah) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        let (w, h) = (canvas.width as u32, canvas.height as u32);
        if w == 0 || h == 0 || aw == 0 || ah == 0 {
            return Rect::new(area.x, area.y, 0, 0);
        }
        let zoom = (aw / w).min(ah / h).max(1);
        let cols = (w * zoom).div_ceil(cw).min(u32::from(area.width));
        let rows = (h * zoom).div_ceil(ch).min(u32::from(area.height));
        let mut padded = Canvas::new(
            (cols * cw).div_ceil(zoom) as usize,
            (rows * ch).div_ceil(zoom) as usize,
            canvas.get(0, 0),
        );
        padded.blit(canvas, 0, 0);
        let area = Rect::new(area.x, area.y, cols as u16, rows as u16);
        self.push(buf, area, zoom, padded);
        area
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Rgb;

    #[test]
    fn browsers_get_full_resolution_at_a_whole_zoom() {
        let mut s = Surface::default();
        // 3 device pixels per cell pixel: cells of 18 x 36.
        s.set_cell_size((18, 36));
        // A map area of 226 x 76 cells is 4068 x 2736 device pixels: zoom 12 leaves
        // 339 x 228 art pixels, more than twenty tiles by twelve.
        let area = Rect::new(0, 0, 226, 76);
        assert_eq!(s.zoom(area, AIM), 12);
        assert_eq!(s.size(area, AIM), (339, 228));
        // Tiny areas still get one device pixel per art pixel.
        assert_eq!(s.zoom(Rect::new(0, 0, 2, 2), AIM), 1);
    }

    #[test]
    fn a_cover_by_height_spills_a_cell_past_each_edge() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        // 1920 x 1080: zoom 5 shows exactly 216 rows of art.
        let (z, (w, h)) = s.cover_height(Rect::new(0, 0, 160, 45), 216);
        assert_eq!(z, 5);
        assert_eq!((w, h), ((1920 + 24) / 5 + 1, (1080 + 48) / 5 + 1));
        // 1440 x 900: zoom 5 again, cut to 180 rows; never a smaller zoom that leaves a gap.
        let (z, _) = s.cover_height(Rect::new(0, 0, 120, 37), 216);
        assert_eq!(z, 5);
        assert!(888 / z <= 216);
        // A tiny area still draws.
        assert_eq!(s.cover_height(Rect::new(0, 0, 1, 1), 216).0, 1);
    }

    #[test]
    fn a_cover_fills_the_window_both_ways_and_is_never_larger_than_the_picture() {
        const ART: (u32, u32) = (384, 216);
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        // 1920 x 1080 to the pixel, and a tiny area.
        assert_eq!(s.cover(Rect::new(0, 0, 160, 45), ART), (5, (384, 216)));
        assert_eq!(s.cover(Rect::new(0, 0, 1, 1), ART).0, 1);
        for (window, zoom) in [
            ((1280, 720), 4),
            ((1366, 640), 4),
            ((1440, 900), 5),
            ((1920, 950), 5),
            // A few pixels taller than the picture at zoom 5: one step larger.
            ((1920, 1090), 6),
            ((2560, 1080), 7),
            ((3440, 1440), 9),
        ] {
            s.set_window(window);
            let area = Rect::new(0, 0, (window.0 / 12) as u16, (window.1 / 24) as u16);
            let (z, (w, h)) = s.cover(area, ART);
            assert_eq!(z, zoom, "{window:?}");
            let (w, h) = (w as u32, h as u32);
            assert!(w * z >= window.0 && h * z >= window.1, "{window:?}: no gap");
            assert!(w <= ART.0 && h <= ART.1, "{window:?}: {w} x {h}");
        }
        // A window that is not this grid's (another size on its way) is left out.
        s.set_window((5000, 5000));
        assert_eq!(s.cover(Rect::new(0, 0, 160, 45), ART), (5, (384, 216)));
    }

    #[test]
    fn veils_are_kept_until_taken() {
        let s = Surface::default();
        s.veil(Rect::new(1, 2, 3, 4));
        s.veil(Rect::new(0, 0, 0, 4));
        assert_eq!(s.take_veils(), vec![Rect::new(1, 2, 3, 4)]);
        assert!(s.take_veils().is_empty());
    }

    #[test]
    fn painting_leaves_holes_and_keeps_the_image() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let area = Rect::new(0, 0, 4, 2);
        let mut buf = Buffer::empty(Rect::new(0, 0, 6, 3));
        let (w, h) = s.size(area, AIM);
        let canvas = Canvas::new(w as usize, h as usize, Rgb(1, 2, 3));
        s.paint(&mut buf, area, AIM, &canvas);
        assert_eq!(buf[(3, 1)].symbol(), HOLE);
        assert_eq!(buf[(4, 1)].symbol(), " ");
        let layers = s.take_layers();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].canvas, canvas);
        assert!(s.take_layers().is_empty());
    }

    #[test]
    fn small_art_gets_square_pixels_half_a_cell_tall() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 10));
        // A 5 x 7 sprite: the odd last row does not fill a cell and is cut, as half blocks did.
        let canvas = Canvas::new(5, 7, Rgb(9, 9, 9));
        s.paint_small(&mut buf, Rect::new(2, 1, 16, 8), &canvas);
        assert_eq!(buf[(6, 3)].symbol(), HOLE);
        assert_eq!(buf[(7, 3)].symbol(), " ", "right of the art is left alone");
        assert_eq!(buf[(6, 4)].symbol(), " ", "below the art is left alone");
        let layers = s.take_layers();
        assert_eq!(layers[0].area, Rect::new(2, 1, 5, 3));
        assert_eq!(layers[0].zoom, 12);
        assert_eq!((layers[0].canvas.width, layers[0].canvas.height), (5, 6));
        // Bigger than the area: cut to it.
        s.paint_small(
            &mut buf,
            Rect::new(0, 0, 3, 2),
            &Canvas::new(16, 16, Rgb(1, 1, 1)),
        );
        let layers = s.take_layers();
        assert_eq!(layers[0].area, Rect::new(0, 0, 3, 2));
        assert_eq!((layers[0].canvas.width, layers[0].canvas.height), (3, 4));
    }

    #[test]
    fn fitted_art_takes_the_largest_whole_zoom() {
        let mut s = Surface::default();
        s.set_cell_size((12, 24));
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
        // A 16 x 16 portrait in 16 x 8 cells: zoom 12, the same as `paint_small`.
        let area = Rect::new(1, 1, 16, 8);
        s.paint_fit(&mut buf, area, &Canvas::new(16, 16, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (12, area));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (16, 16));
        // A 24 x 24 portrait in the same box: zoom 8, still the whole box.
        s.paint_fit(&mut buf, area, &Canvas::new(24, 24, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (8, area));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (24, 24));
        // 20 x 20 at zoom 9 is 180 x 180: 15 x 8 cells, padded to 20 x 22 art pixels.
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
        s.paint_fit(&mut buf, area, &Canvas::new(20, 20, Rgb(1, 1, 1)));
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (9, Rect::new(1, 1, 15, 8)));
        assert_eq!((l[0].canvas.width, l[0].canvas.height), (20, 22));
        assert_eq!(buf[(15, 8)].symbol(), HOLE);
        assert_eq!(buf[(16, 8)].symbol(), " ", "right of the art is left alone");
        // Too big even at zoom 1: cut to the area.
        s.paint_fit(
            &mut buf,
            Rect::new(0, 0, 2, 1),
            &Canvas::new(100, 100, Rgb(1, 1, 1)),
        );
        let l = s.take_layers();
        assert_eq!((l[0].zoom, l[0].area), (1, Rect::new(0, 0, 2, 1)));
    }
}
