//! The window that shows something the party just received: its picture, large, its name and
//! how many, and the first sentence of what it is. Conversations and won battles open it.

use super::App;
use super::kit::{CARD_HI, LINE, big_text, wrap};
use super::menu::item_icon;
use crate::game::Received;
use crate::render::Canvas;
use crate::render::png::{CH, CW};
use crate::ui::icons::Icon;
use crate::ui::{self, LEMON, PANEL, TEXT};
use ratatui::buffer::Buffer;

/// Characters across the window's words.
const COLS: usize = 42;
/// The picture's tile: 16 art pixels at four times their size, and a rim around them.
const PICTURE: i32 = 64;
const RIM: i32 = 4;
const TILE: i32 = PICTURE + 2 * RIM;

/// The words up to the end of the first sentence, a quotation closed again if it was cut.
pub fn first_sentence(text: &str) -> String {
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let last = chars.peek().is_none_or(|(_, n)| n.is_whitespace());
        if matches!(c, '.' | '!' | '?') && last {
            let cut = &text[..i + c.len_utf8()];
            let open = cut.starts_with('\'') && cut.len() < text.len();
            return format!("{cut}{}", if open { "'" } else { "" });
        }
    }
    text.to_string()
}

/// The picture on its tile, one art pixel to a pixel of the text font.
fn picture(app: &App, what: &Received) -> Canvas {
    let mut tile = Canvas::new(TILE as usize, TILE as usize, LINE);
    tile.fill_rect(1, 1, TILE - 2, TILE - 2, CARD_HI);
    let (art, k) = match &what.item {
        Some(id) => (item_icon(app, id, CARD_HI), PICTURE / 16),
        // The coin is 11 pixels across: at six times its size it is as large as an item.
        None => {
            let mut c = Canvas::new(11, 11, CARD_HI);
            Icon::Coin.draw(&mut c, 0, 0);
            (c, 6)
        }
    };
    let at = (TILE - art.width as i32 * k) / 2;
    for y in 0..art.height as i32 {
        for x in 0..art.width as i32 {
            let ink = art.get(x as usize, y as usize);
            tile.fill_rect(at + x * k, at + y * k, k, k, ink);
        }
    }
    tile
}

/// Draw the window in the middle of the screen, the panel beside the map included, at twice
/// its size where there is room.
pub fn draw(app: &App, buf: &mut Buffer, what: &Received) {
    let area = buf.area;
    let content = &app.ctx.content;
    let about = match (&what.item, app.session.as_ref()) {
        (Some(id), Some(s)) => {
            let d = content.item(id);
            first_sentence(s.g.text_now(&d.description, &d.description_when, content))
        }
        _ => String::new(),
    };
    let (cw, ch) = (CW as i32, CH as i32);
    // Rows: the picture, the name, a space, the words, the mark.
    let size = |k: usize| {
        let cols = COLS.min(usize::from(area.width.saturating_sub(4)) / k);
        let lines = wrap(&about, cols.max(1));
        let gap = usize::from(!lines.is_empty());
        let rows = k * (TILE as usize / CH + 3 + gap + lines.len()) + 1;
        (cols, rows, lines)
    };
    let fits = |k: usize| {
        let (cols, rows, _) = size(k);
        cols == COLS && rows + 2 <= usize::from(area.height)
    };
    let k = if fits(2) { 2 } else { 1 };
    let (cols, rows, lines) = size(k);
    let rect = ui::centered(area, (cols * k + 4) as u16, (rows + 2) as u16);
    app.hits
        .borrow_mut()
        .push((area, super::Click::Key(crate::input::Act::Confirm)));
    let inner = app.ctx.theme.frame(buf, rect, "");
    if inner.is_empty() {
        return;
    }
    let mut c = Canvas::new(
        usize::from(inner.width) * CW,
        usize::from(inner.height) * CH,
        PANEL,
    );
    let k = k as i32;
    let (w, h) = (c.width as i32, c.height as i32);
    let mut centred = |y: i32, text: &str, color, scale: i32| {
        let x = (w - text.chars().count() as i32 * cw * scale) / 2;
        big_text(&mut c, x, y, text, color, scale);
    };
    let top = TILE * k + ch * k / 2;
    let twice = what.title.chars().count() as i32 * cw * 2 * k <= w;
    let scale = if twice { 2 * k } else { k };
    centred(top + (2 * k - scale) * ch / 2, &what.title, LEMON, scale);
    for (i, l) in lines.iter().enumerate() {
        centred(top + (3 + i as i32) * ch * k, l, TEXT, k);
    }
    let tile = picture(app, what);
    let x0 = (w - TILE * k) / 2;
    for y in 0..TILE {
        for x in 0..TILE {
            let ink = tile.get(x as usize, y as usize);
            c.fill_rect(x0 + x * k, y * k, k, k, ink);
        }
    }
    if (app.frame / 12).is_multiple_of(2) {
        let (x, y) = (w - 3 * cw, h - ch);
        for r in 0..cw {
            c.fill_rect(x + r, y + r, 2 * (cw - r), 1, LEMON);
        }
    }
    app.surface.paint_fine(buf, inner, &c);
}

#[cfg(test)]
mod tests {
    use super::first_sentence;

    #[test]
    fn only_the_first_sentence_is_told() {
        for (text, first) in [
            ("One. Two.", "One."),
            ("Stamped 2.5 times! Then more.", "Stamped 2.5 times!"),
            ("No stop at all", "No stop at all"),
            ("'I came here. By sea. J. M.'", "'I came here.'"),
            ("", ""),
        ] {
            assert_eq!(first_sentence(text), first);
        }
    }
}
