"""The bailiff's study, up the stairs of his house, in the dark wood of his other furniture
(tools/art/colours.py):

  desk_study_{l,r}    a big desk two cells long, 16x24 each: a letter begun and four more pushed
                      aside, an inkwell with its pen, a brass lamp.
  shelf_ledgers       a shelf of account books against the back wall, 16x32, all of one size.
  globe               a globe on its foot, 16x24.
  armchair_side_l     the red armchair of the lighthouse turned the other way, its back on the right.
  cushions_*          four cushions thrown about on the rug, cut into the cells they lie on: they are walked over.

Standard library only."""
import math

from common import grid, sprite_text
from furnish import cells, on_wall
from rooms import ink, put, rect, rows_at
from saltmere import armchair_side

OUT = 'assets/sprites/tiles/study.sprite'


def desk_study():
    g = grid(32, 24)
    rect(g, 1, 6, 30, 13, 'U'); rect(g, 1, 6, 30, 6, 'n')              # the top
    rect(g, 1, 13, 30, 13, 'k')
    rect(g, 2, 14, 29, 22, 'u'); rect(g, 28, 14, 29, 22, 'K')
    for x in (3, 20):                                                  # two banks of drawers
        for y in (15, 19):
            rect(g, x, y, x + 7, y + 2, 'U'); rect(g, x, y + 2, x + 7, y + 2, 'K')
            put(g, x + 3, y + 1, 'Y'); put(g, x + 4, y + 1, 'L')
    rect(g, 12, 15, 18, 22, 'K')                                       # room for the knees
    rows_at(g, 3, 8, ['5W5.', 'W4W5', '5WW5'])                         # letters given up, one over the other
    rows_at(g, 6, 7, ['.WWWW', 'W44WW', 'WWWWW', '.5555'])
    rows_at(g, 12, 7, ['WWWWWW', 'W444WW', 'WWWWWW', 'WWWWWW', 'WWWWWW'])   # the one begun: a line, and no more
    rows_at(g, 19, 5, ['....W', '...W5', '.b5..', 'bBb..', 'bbb..'])   # the inkwell and the pen
    rows_at(g, 25, 0, ['.WL.', '.LL.', 'YLOY', 'YOOY', '.YY.', '.yy.', '.Yy.', 'YYYy', 'yyyy'])   # the lamp
    return ink(g)


def shelf_ledgers():
    g = grid(16, 32)
    rect(g, 1, 1, 14, 23, 'u'); rect(g, 1, 1, 14, 2, 'U'); rect(g, 1, 1, 14, 1, 'n')      # case and cornice
    rect(g, 1, 3, 1, 23, 'U'); rect(g, 14, 3, 14, 23, 'K')
    for y, (c, dark) in ((4, 'Rr'), (11, 'iG'), (18, 'Mk')):
        rect(g, 2, y, 13, y + 4, 'K')
        for k in range(6):                                             # six spines, all alike, a label on each
            x = 2 + 2 * k
            rect(g, x, y, x, y + 4, c); rect(g, x + 1, y, x + 1, y + 4, dark)
            put(g, x, y + 1, 'E')
        rect(g, 2, y + 5, 13, y + 5, 'U')
    rect(g, 12, 18, 13, 22, 'K'); put(g, 12, 22, 'k'); put(g, 13, 21, 'M')                  # one taken down
    return on_wall(g)


def globe():
    g = grid(16, 24)
    for y in range(1, 14):
        for x in range(2, 14):
            dx, dy = x - 7.5, y - 7
            if dx * dx + dy * dy <= 34:
                lit = dx + dy
                put(g, x, y, 'D' if lit < -5 else 'd' if lit < 2 else 'A' if lit < 6 else 'a')
    rows_at(g, 4, 3, ['..HH...', '.HhhH..', '.hhh...', '..hG...', '...G.hh', '.....hG', '....GG.'])   # the land
    for x, y in ((8, 0), (11, 1), (13, 3), (14, 6), (14, 8), (13, 11), (11, 13), (8, 14), (12, 2), (14, 7), (12, 12), (14, 5), (14, 9), (13, 4), (13, 10), (9, 14), (10, 13), (9, 0), (10, 1)):
        put(g, x, y, 'Y')                                              # the brass half ring
    rect(g, 7, 15, 8, 18, 'n'); rect(g, 8, 15, 8, 18, 'U')
    rect(g, 4, 19, 11, 20, 'n'); rect(g, 5, 20, 11, 20, 'U')
    rect(g, 3, 21, 4, 22, 'U'); rect(g, 11, 21, 12, 22, 'u')
    return ink(g)


def armchair_side_l():
    return [r[::-1] for r in armchair_side()]


# On the rug, 48x48: the middle, half a side, the turn in degrees, square or round, its colours (light, face,
# shade, piping), and whether it is striped. The later ones lie on the earlier.
CUSHIONS = [(25.0, 8.0, 6.6, 17, True, 'LYyR', False), (38.3, 20.5, 6.4, -38, True, 'oRrO', False),
            (22.0, 37.0, 6.4, 0, False, 'vPpY', False), (33.5, 37.6, 6.2, 58, True, 'W54R', True)]
RUG = ('nw', 'n', 'ne', 'w', 'c', 'e', 'sw', 's', 'se')


def cushions():
    """The cushions as they fell: none straight, none in the middle, one leaning on another."""
    g = grid(48, 48)
    for cx, cy, h, turn, square, (light, face, shade, trim), striped in CUSHIONS:
        a = math.radians(turn)

        def where(x, y):
            """How far (x, y) is from the middle, 1 at the rim, and where it is along the cushion."""
            dx, dy = x - cx, (y - cy) / .86                            # seen a little from the front
            u, v = dx * math.cos(a) + dy * math.sin(a), dy * math.cos(a) - dx * math.sin(a)
            if not square:
                return math.hypot(u, v) / h, u, v
            big, small = max(abs(u), abs(v)), min(abs(u), abs(v))
            return big / (h - .9 * (1 - (small / h) ** 2)), u, v      # the corners drawn out
        mine = grid(48, 48)
        for y in range(48):
            for x in range(48):
                r, u, v = where(x, y)
                low = where(x, y - 2)[0] <= 1
                if r <= 1:
                    c = light if (x - cx) + (y - cy) < -4 and r > .35 else shade if (x - cx) + (y - cy) > 6 else face
                    if striped and int(u + 20) % 4 == 0:
                        c = trim
                    if square and min(abs(u), abs(v)) > h - 1.9:
                        c = trim                                       # a tassel at each corner
                    put(mine, x, y, c)
                elif low:
                    put(mine, x, y, shade)                             # its side, underneath
        if not striped:
            put(mine, round(cx), round(cy), trim); put(mine, round(cx) + 1, round(cy), shade)
        mine = ink(mine)
        for y in range(48):
            for x in range(48):
                put(g, x, y, mine[y][x])
    return g


def cushion_cells():
    """[(piece of the rug, its 16x16 drawing)], where a cushion lies."""
    g = cushions()
    out = []
    for k, name in enumerate(RUG):
        x, y = k % 3 * 16, k // 3 * 16
        part = [r[x:x + 16] for r in g[y:y + 16]]
        if any(c != '.' for r in part for c in r):
            out.append((name, part))
    return out


def sprites():
    out = [(OUT, sprite_text(name, 16, len(g), [('base', g)], 'A desk with letters begun and given up.'))
           for name, g in cells(desk_study(), [('desk_study_l', 'desk_study_r')])]
    return (out + [(OUT, sprite_text('shelf_ledgers', 16, 32, [('base', shelf_ledgers())], 'Account books.')),
                  (OUT, sprite_text('globe', 16, 24, [('base', globe())], 'A globe on its foot.')),
                  (OUT, sprite_text('armchair_side_l', 16, 16, [('base', armchair_side_l())], 'The red armchair, its back on the right.'))]
            + [(OUT, sprite_text('cushions_' + n, 16, 16, [('base', g)], 'Cushions on the rug.')) for n, g in cushion_cells()])
