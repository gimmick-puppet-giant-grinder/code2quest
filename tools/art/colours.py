"""Pieces of the homes told apart by colour and by wealth (docs/ART_GUIDE.md):

  carpet_{blue,green,teal}_{nw..se}      the zone carpet of interior.py in another ramp.
  bed_{green,ochre,teal}{_head,}         the single bed under another blanket.
  bed_double_{blue,teal}_{nw,ne,sw,se}   the double one.
  sideboard_rich, dresser_rich, wardrobe_rich, nightstand_rich
                                         the bailiff's furniture: dark even wood, a cornice, brass handles;
                                         as large as sideboard_tall, dresser_low, wardrobe_wall, nightstand_wall.
  stall_rail                             a low boarded partition for a stall indoors, 16x20, repeated in a row.

Standard library only."""
import topdown
from common import grid, sprite_text
from furnish import cells, on_wall, to_edge
from homes import bed_double
from interior import CARPET
from rooms import ink, plate, put, rect, rows_at

OUT = 'assets/sprites/tiles/colours.sprite'
#            field     edge      line and lozenge
CARPETS = {'blue': {'N': 'B', 'M': 'b', 'q': 'c'},
           'green': {'N': 'G', 'M': 'g', 'q': 'G'},
           'teal': {'N': 'V', 'M': 't', 'q': 'T'}}
#          cloth     shade     dots and hem
BEDS = {'blue': {'R': 'B', 'r': 'b', 'o': 'c'},
        'green': {'R': 'G', 'r': 'g', 'o': 'g'},
        'ochre': {'R': 'Y', 'r': 'y', 'o': 'L'},
        'teal': {'R': 'V', 'r': 't', 'o': 'T'}}


def recolour(rows, ramp):
    return [[ramp.get(c, c) for c in r] for r in rows]


# ---------- the bailiff's furniture ----------
def cornice(g, y):
    rect(g, 1, y, 14, y, 'n'); rect(g, 1, y + 1, 14, y + 1, 'U')


def panel(g, x0, y0, x1, y1):
    """A door or a drawer: a frame in the lighter wood round a dark panel."""
    rect(g, x0, y0, x1, y1, 'U'); rect(g, x0 + 1, y0 + 1, x1 - 1, y1 - 1, 'u')


def handles(g, *at):
    """Brass handles two pixels tall, a glint on the first only."""
    for i, (x, y) in enumerate(at):
        put(g, x, y, 'Y' if i else 'L'); put(g, x, y + 1, 'Y')


def sideboard_rich():
    g = grid(16, 40)
    cornice(g, 1)
    rect(g, 2, 3, 13, 16, 'u')
    for cx in (4, 7, 10):
        plate(g, cx, 5)
    rect(g, 2, 8, 13, 8, 'U')
    rows_at(g, 3, 10, ['qq.qq', 'QQ.QQ', 'QQ.QQ'])                  # cups
    rows_at(g, 9, 10, ['nnnn', 'yUUy', '.yy.'])                     # a bowl
    rect(g, 1, 14, 14, 15, 'U'); rect(g, 1, 16, 14, 16, 'n')        # the top of the cupboard
    rect(g, 1, 17, 14, 30, 'u')
    panel(g, 2, 18, 7, 29); panel(g, 8, 18, 13, 29)
    handles(g, (6, 22), (9, 22))
    return on_wall(g)


def dresser_rich():
    g = grid(16, 32)
    cornice(g, 3)
    rect(g, 1, 5, 14, 7, 'U'); rect(g, 1, 8, 14, 8, 'n')
    rect(g, 1, 9, 14, 22, 'u')
    for y in (9, 14, 19):
        panel(g, 2, y, 13, y + 3)
        put(g, 5, y + 1, 'Y'); put(g, 10, y + 1, 'Y')
    put(g, 5, 10, 'L')
    return on_wall(g)


def wardrobe_rich():
    g = grid(16, 40)
    cornice(g, 1)
    rect(g, 2, 3, 13, 30, 'u')
    for x in (2, 8):
        panel(g, x, 4, x + 5, 15); panel(g, x, 17, x + 5, 28)
    handles(g, (6, 16), (9, 16))
    rect(g, 1, 30, 14, 30, 'U')
    return on_wall(g)


def nightstand_rich():
    g = grid(16, 24)
    rect(g, 1, 7, 13, 7, 'n'); rect(g, 1, 8, 13, 9, 'U')
    rect(g, 2, 10, 12, 18, 'u')
    panel(g, 3, 11, 11, 17)
    handles(g, (7, 13))
    rows_at(g, 6, 4, ['.W.', '.x.', 'YYy'])
    return to_edge(ink(g))


# ---------- the stalls ----------
def stall_rail():
    g = grid(16, 20)
    for x in range(16):
        for y, c in ((3, 'm'), (4, 'S'), (5, 'n'), (6, 'U'), (7, 'm'), (8, 'n'), (9, 'n'), (10, 'U'), (11, 'u'),
                     (12, 'n'), (13, 'n'), (14, 'U'), (15, 'u'), (16, 'U'), (17, 'u'), (18, 'm')):
            g[y][x] = c
    for x, y0, y1 in ((3, 9, 9), (4, 9, 9), (10, 13, 13), (11, 13, 13), (12, 13, 13)):
        rect(g, x, y0, x, y1, 'U')
    rect(g, 6, 2, 9, 18, 'n'); rect(g, 9, 2, 9, 18, 'U'); rect(g, 6, 2, 8, 2, 'S')            # the post
    rect(g, 5, 2, 5, 18, 'm'); rect(g, 10, 2, 10, 18, 'm'); rect(g, 6, 1, 9, 1, 'm'); rect(g, 6, 19, 9, 19, 'm')
    return g


def sprites():
    out = []

    def one(name, rows, what=None):
        out.append((OUT, sprite_text(name, len(rows[0]), len(rows), [('base', rows)], what)))
    for ramp, swap in CARPETS.items():
        for part, rows in CARPET.items():
            one(f'carpet_{ramp}_{part}', recolour(rows, swap), f'The zone carpet in {ramp}, nine pieces.' if part == 'nw' else None)
    for ramp in ('green', 'ochre', 'teal'):
        b = recolour(topdown.rows('bed_long'), BEDS[ramp])
        one(f'bed_{ramp}_head', b[:16], f'The single bed under a blanket in {ramp}: the head, and the foot.')
        one(f'bed_{ramp}', b[16:])
    for ramp in ('blue', 'teal'):
        for name, rows in cells(recolour(bed_double(), BEDS[ramp]), [[f'bed_double_{ramp}_nw', f'bed_double_{ramp}_ne'],
                                                                      [f'bed_double_{ramp}_sw', f'bed_double_{ramp}_se']]):
            one(name, rows, f'The double bed in {ramp}, four cells.' if name.endswith('nw') else None)
    one('sideboard_rich', sideboard_rich(), "The bailiff's dresser for the plates: dark wood, a cornice, brass.")
    one('dresser_rich', dresser_rich(), 'His chest of drawers.')
    one('wardrobe_rich', wardrobe_rich(), 'His wardrobe.')
    one('nightstand_rich', nightstand_rich(), 'His bedside table, its candle out.')
    one('stall_rail', stall_rail(), 'A low boarded partition for a stall, repeated in a row.')
    return out
