"""What stands and hops about the square of Thornwick on a market day, beside the stalls of square.py:

  sparrow                   16x16, smaller than the crow and brown, a pale breast; it has the crow's
                            frames: f0 (f1 pecks, f2 looks back, f3 hops), n0 n1 asleep, the walk,
                            react_0..2 and the flight (see walkers.py)
  apple_barrel              16x24, an open barrel heaped with red and yellow apples; the one in front has
                            a small bite out of it
  scale_table               16x24, a small table with a pair of scales, an onion in the low pan
  market_cart_l, _r         32x32 cut in two, a handcart of cabbages and hay, its shafts on the ground to
                            the east
  bowls_crate               16x16, a crate with three bowls and a ladle on it

Light from the top left. Standard library only."""
from buildings import ink, put, rect
from common import grid, sprite_text
from objects import anim, breathe
from reedholm import half
from square import CABBAGE, ONION, lay
from walkers import E, flight, mirror

OUT = 'assets/sprites/tiles/market.sprite'


# ---- the sparrow: brown, a pale breast, a dark bib; drawn facing west -------------------------

def pose(top, *rows):
    """A 16x16 drawing from its first drawn row on, the rows filled out to the full width."""
    out = [E] * top + [r.ljust(16, '.') for r in rows]
    out += [E] * (16 - len(out))
    assert len(out) == 16 and all(len(r) == 16 for r in out), rows
    return out


SIDE = ["....mmm",
        "...mUUUm",
        ".myUmWUnmm",
        "..muWWnUnUmmm",
        "..mWWWWnUnUuum",
        "...mWWWSnmmmm",
        "....mmmmm"]
LEFT_0 = pose(8, *SIDE, ".....y.y")
LEFT_1 = pose(8, *SIDE, "....y...y")
FRONT = ["......mmmm",
         ".....mUUUUm",
         ".....m1yy1m",
         ".....mWuuWm",
         "....mnWuuWnm",
         "....mUWWWWUm",
         "....mmWWSWmm",
         "......mmmm"]
DOWN_0 = pose(7, *FRONT, "......y..y")
DOWN_1 = pose(7, *FRONT, ".....y..y")
BACK = ["......mmmm",
        ".....mUUUUm",
        ".....mUUUUm",
        ".....mnUUnm",
        "....mnUnUUnm",
        "....mUnUUnUm",
        "....mmUuuUmm",
        "......muum"]
UP_0 = pose(7, *BACK, "......y..y")
UP_1 = pose(7, *BACK, ".....y..y")

PECK = pose(10,
            "......mmmm",
            "....mmUnUnmmm",
            "..mmUUnUnUuuum",
            "..mUmWWWWSmmm",
            "..myuWmmmm",
            "...y...y.y")
LOOK_BACK = pose(8,
                 "....mmm",
                 "...mUUUm",
                 "...mnUWmym",
                 "..mWWWuUmmmm",
                 *SIDE[4:], ".....y.y")
HOP = LEFT_0[1:15] + [E, E]
ASLEEP = pose(10,
              ".....mmmm",
              "....mUUUnmm",
              "...mUmmWnUnmm",
              "...mWWWWUnUuum",
              "...mWWWWSnmmm",
              "....mmmmmm")

FLY = [pose(3,                                  # wings up
            ".......mm",
            "......mnUm",
            "......mnUUm",
            "....mmmnUum",
            "...mUUUnUmm",
            ".myUmWUnUnmmm",
            "..muWWWnnUUuum",
            "...mmWWWSmmmm",
            ".....mmmm"),
       pose(6,                                  # level
            "....mmm",
            "...mUUUmmmmm",
            ".myUmWnnUUUUum",
            "..muWWWmmmmUuum",
            "...mmWWWSmmmm",
            ".....mmmm"),
       pose(6,                                  # down
            "....mmm",
            "...mUUUmm",
            ".myUmWUnUnmmm",
            "..muWWnnUnUuum",
            "...mmmnUUmmmm",
            "......mnUm",
            "......mnum",
            ".......mm"),
       pose(6,                                  # held out for a glide
            "....mmm..mmm",
            "...mUUUmmnUum",
            ".myUmWnnnUUummm",
            "..muWWWWUUmUuum",
            "...mmWWWSmmmm",
            ".....mmmm")]


def sparrow():
    out = anim(LEFT_0, PECK, LOOK_BACK, HOP, night=(ASLEEP, breathe(ASLEEP, 13)))
    for name, poses in (('walk_down', (DOWN_0, DOWN_1)), ('walk_up', (UP_0, UP_1)),
                        ('walk_left', (LEFT_0, LEFT_1)), ('walk_right', (mirror(LEFT_0), mirror(LEFT_1))),
                        ('react', (LEFT_1, FLY[0], FLY[2])), *flight('left', FLY)):
        for i, rows in enumerate(poses):
            out.append((name if name.startswith('glide') else f'{name}_{i}', [list(r) for r in rows]))
    return out


# ---- what stands about ------------------------------------------------------------------------

def inked(rows):
    """Rows with a line drawn round them, a pixel wider on every side."""
    w = len(rows[0])
    return [''.join(r) for r in ink([list('.' * (w + 2))] + [list(f'.{r}.') for r in rows] + [list('.' * (w + 2))], 'm')]


RED = [".oRR.", "oORRr", "oRRRr", "RRRrr", ".rrr."]
YELLOW = [".LYY.", "LWYYy", "LYYYy", "YYYyy", ".yyy."]
BITTEN = [".oRR...", "oORRW..", "oRRWW..", "oRRRWW.", "RRRRRr.", ".rRRr.."]


def apple_barrel():
    g = grid(16, 24)
    rect(g, 3, 8, 12, 12, 'u')                                      # the open mouth
    staves = 'nSnUnnUnUu'
    for y in range(12, 23):
        for i, c in enumerate(staves):
            put(g, 3 + i, y, c)
    for y in (12, 19):                                              # the hoops
        lay(g, 2, y, ['344444333322'])
    for y in (13, 14, 15, 16, 17, 18):
        put(g, 2, y, 'n'); put(g, 13, y, 'u')
    g = ink(g, 'm')
    for x, y, a in ((1, 3, RED), (8, 3, YELLOW), (4, 1, RED), (0, 7, YELLOW), (9, 7, RED), (4, 7, BITTEN)):
        lay(g, x, y, inked(a))
    return g


def scale_table():
    g = grid(16, 24)
    rect(g, 1, 13, 14, 16, 'n'); rect(g, 1, 13, 14, 13, 'S'); rect(g, 1, 17, 14, 18, 'U')      # the table
    for x in (2, 12):
        rect(g, x, 19, x, 22, 'U'); rect(g, x + 1, 19, x + 1, 22, 'u')
    rect(g, 7, 3, 7, 13, 'L'); rect(g, 8, 3, 8, 13, 'Y')                                       # the post
    rect(g, 6, 14, 9, 14, 'Y'); rect(g, 6, 15, 9, 15, 'y'); put(g, 7, 2, 'L'); put(g, 8, 2, 'Y')
    rect(g, 3, 5, 6, 5, 'L'); rect(g, 9, 4, 12, 4, 'Y')                                        # the beam, tipped west
    for x, y in ((1, 11), (10, 9)):                                                            # the pans
        rect(g, x, y, x + 4, y, 'L'); rect(g, x + 1, y + 1, x + 3, y + 1, 'y')
    g = ink(g, 'm')
    for x, y in ((3, 6), (12, 5)):                                                             # their cords
        for i, dx in enumerate((1, 1, 2, 2)):
            rect(g, x - 2, y + i, x + 2, y + i, ' ')
            put(g, x - dx, y + i, 'l'); put(g, x + dx, y + i, 'l')
    lay(g, 2, 9, ['.L.', 'LYy'])                                                          # an onion in the low pan
    return [['.' if c == ' ' else c for c in r] for r in g]


def cart():
    g = grid(32, 32)
    for x0, y0 in ((21, 14), (21, 20)):                             # the shafts, down to the ground
        for i in range(10):
            y = y0 + i
            put(g, x0 + i, y, 'n'); put(g, x0 + i, y + 1, 'U')
    rect(g, 29, 23, 29, 29, 'n'); rect(g, 30, 24, 30, 30, 'U')       # and the bar one pulls it by
    for y in range(6, 16):                                          # the hay, heaped at the east end
        a = max(0, 9 - y)
        for x in range(10 + a, 21 - a):
            g[y][x] = 'L' if (x * 3 + y * 5) % 7 == 0 else 'y' if (x + y * 3) % 6 == 0 or x > 18 - a else 'Y'
    rect(g, 2, 14, 20, 15, 'u')                                     # inside the bed
    g = ink(g, 'm')
    for x, y in ((5, 4), (1, 8), (7, 9)):
        lay(g, x - 1, y - 1, inked(CABBAGE))
    rect(g, 1, 15, 21, 15, 'S'); rect(g, 1, 16, 21, 18, 'n'); rect(g, 1, 19, 21, 19, 'U')      # the side, two planks
    rect(g, 1, 20, 21, 21, 'U'); rect(g, 1, 22, 21, 22, 'u')
    for x in (3, 19):
        rect(g, x, 15, x, 22, 'U'); put(g, x, 17, '4'); put(g, x, 21, '4')
    g = ink(g, 'm')
    near = lambda x, y: [g[y + dy][x + dx] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < 32 and 0 <= y + dy < 32]
    spare = [(x, y) for y in range(32) for x in range(32)           # one line round it, and the ground between the shafts
             if g[y][x] == 'm' and set(near(x, y)) <= {'m', '.'} and (x > 21 or '.' in near(x, y))]
    for x, y in spare:
        g[y][x] = '.'
    cx, cy = 10.5, 23.5
    for y in range(16, 32):                                         # the wheel
        for x in range(3, 19):
            dx, dy = x - cx, y - cy
            d = (dx * dx + dy * dy) ** .5
            if d < 7.3:
                spoke = abs(dx) < 1 or abs(dy) < 1 or abs(abs(dx) - abs(dy)) < .8
                g[y][x] = ('m' if d > 6.4 else ('n' if dx + dy < 0 else 'U') if d > 4.6
                           else '4' if d < 1.5 else 'n' if spoke else 'u')
    return g


BOWL = [".qqq.", "qMMMq", "NqqqN", ".NNM."]


def bowls_crate():
    g = grid(16, 16)
    rect(g, 1, 4, 14, 8, 'n'); rect(g, 1, 4, 14, 4, 'S'); rect(g, 1, 6, 14, 6, 'U')            # the lid
    rect(g, 1, 9, 14, 14, 'U'); rect(g, 1, 9, 14, 9, 'S'); rect(g, 1, 12, 14, 12, 'u')         # the front
    rect(g, 1, 10, 2, 14, 'n'); rect(g, 13, 10, 14, 14, 'n')
    g = ink(g, 'm')
    for x, y in ((0, 0), (5, 0), (2, 3)):
        lay(g, x, y, inked(BOWL))
    lay(g, 8, 0, inked(['.....5', '....5.', '....4.', '5554..', '434...', '.3....']))
    return g


def sprites():
    out = [(OUT, sprite_text('sparrow', 16, 16, sparrow(),
                             'A sparrow of the square, with the frames of the crow (tools/art/market.py).')),
           (OUT, sprite_text('apple_barrel', 16, 24, [('base', apple_barrel())],
                             'An open barrel of apples; the one in front has a small bite out of it.')),
           (OUT, sprite_text('scale_table', 16, 24, [('base', scale_table())], 'A small table with a pair of scales.')),
           (OUT, sprite_text('bowls_crate', 16, 16, [('base', bowls_crate())], 'A crate with three bowls and a ladle on it.'))]
    for side, where in (('l', 'west'), ('r', 'east')):
        out.append((OUT, sprite_text(f'market_cart_{side}', 16, 32, [('base', half(cart(), side))],
                                     f'A handcart of cabbages and hay, its {where} half.')))
    return out
