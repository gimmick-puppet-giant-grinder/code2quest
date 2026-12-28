"""The hill under the ruins, in the north west of the Vale: rolling meadow to walk on, with no edge that blocks.

A ground takes its pixels by their place on the map, 128 x 128 of them over and over (terrain.py draws the grass so). A slope
is the same grass, pixel for pixel, a tone darker where it turns from the light and a tone lighter where it faces it: a
meadow and a slope beside it meet with no seam. Each ground here is the grass (or the path) of one window of 8 x 8 cells:

  grass_hill_<x>_<y>    the grass of the window x, y, counted from FIRST: a cell takes the one it is in (window())
  path_hill_<x>_<y>     the path of the same window, where it climbs
  hill_steps_<flight>_<n or s>   the two flights of old stone steps, `ruins` under the ruins and `foot` at the foot of the hill:
                        slabs of the ruins' own stone, worn, with grass between them, set in the path that goes on under them

A ground spills a few pixels past its cells, on the edge of a path or a beach: there it must not cross into another window
while on a slope. FIRST puts the sides of the windows where the path is on the flat.

A hill is a wavy oval: its middle and half axes in cells, how wide its slope is on the south, at the sides and on the north
(seen from the south, the far side is short), and how strong its shades are. Standard library only."""
import math
import random

import terrain
from common import bayer, grid, sprite_text

OUT = 'assets/sprites/tiles/hills.sprite'
WHOLE_FILES = True
SIZE = 128
FIRST = (60, 17)                # the cell at the top left of window 0, 0
AREA = (52, 17, 100, 53)        # the cells the hills can reach: x and y of the first, x and y past the last
HILLS = [                       # middle, half axes, slope (south, sides, north), strength, how it waves
    ((74.0, 28.8), (13.6, 8.2), (2.3, 1.9, 1.0), 1.0, 1),       # the hill, up to its first terrace
    ((72.9, 26.4), (8.8, 4.9), (1.9, 1.6, 0.9), 1.0, 2),        # its top, with the ruins
    ((92.2, 31.0), (5.6, 3.3), (1.6, 1.4, 0.8), 0.8, 3),        # the low ones round it
    ((79.5, 47.3), (5.6, 2.5), (1.5, 1.3, 0.7), 0.8, 4),
    ((62.6, 39.4), (4.3, 3.0), (1.5, 1.3, 0.8), 0.8, 5),
    ((90.0, 23.4), (4.4, 2.1), (1.3, 1.2, 0.7), 0.7, 6),
]
DARKER = {False: {'f': 'J', 'J': 'j', 'j': 'I', 'I': 'i'}, True: {'f': 'e', 'E': 'e', 'Z': 'X', 'X': 'z'}}
LIGHTER = {False: {'i': 'I', 'I': 'j', 'j': 'J'}, True: {'z': 'X', 'X': 'Z'}}
GROUNDS = {False: terrain.grass(), True: terrain.path()}


def slope(hill, x, y):
    """Where the point x, y (in cells) is on a hill's slope: 0 at the brow, 1 at the foot, below 0 on the top; and which way
    the slope faces there, south and east."""
    (cx, cy), (rx, ry), (south, side, north), _, wave = hill
    dx, dy = (x - cx) / rx, (y - cy) / ry
    a = math.atan2(dy, dx)
    wavy = 1 + .05 * math.sin(3 * a + wave * 1.7) + .035 * math.sin(5 * a + wave * 2.9) + .02 * math.sin(9 * a + wave)
    nx, ny = math.cos(a) / rx, math.sin(a) / ry
    n = math.hypot(nx, ny)
    nx, ny = nx / n, ny / n
    far = (math.hypot(dx, dy) / wavy - 1) / math.hypot(nx / rx, ny / ry)
    return far / ((south if ny > 0 else north) * ny * ny + side * nx * nx) + 1, ny, nx


def hashed(x, y):
    n = (x * 374761393 + y * 668265263) & 0xffffffff
    n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff
    return ((n ^ (n >> 16)) & 0xffff) / 65536


def tone(px, py, path=False):
    """The colour of the map's pixel px, py on the hills, on grass or on the path."""
    g = GROUNDS[path]
    c = g[py % len(g)][px % len(g)]
    darker, lighter = DARKER[path], LIGHTER[path]
    # Blades of grass three or four pixels tall, so the shade is of strokes and not of a mesh.
    blade = hashed(px, (py + int(hashed(px, 7) * 4)) // 4)
    at = .5 * bayer(px, py) + .5 * blade if not path else bayer(px, py)
    for hill in HILLS:
        t, south, east = slope(hill, (px + .5) / 16, (py + .5) / 16)
        if not -.12 < t < 1.15:
            continue
        lit = -(east * .62 + south * .78)                        # the light comes from the top left
        if t < 0:                                                # the brow catches it
            if lit < .35 and at < .6 * (1 + t / .12):
                c = lighter.get(c, c)
            continue
        much = hill[3] * min(1, t / .12) * (1 if t < .55 else max(0, (1.12 - t) / .57))
        if lit < 0:
            dark = -lit * much * 1.6
            if at < dark - .85:
                c = darker.get(c, c)
            if at < dark:
                c = darker.get(c, c)
        elif at < lit * much * .85:
            c = lighter.get(c, c)
    return c


def window(x, y):
    """The window of the cell x, y."""
    return (x - FIRST[0]) // 8, (y - FIRST[1]) // 8


def shaded(x, y, path=False):
    """Whether a hill changes any pixel of the cell x, y."""
    g = GROUNDS[path]
    n = len(g)
    return any(tone(px, py, path) != g[py % n][px % n]
               for py in range(y * 16, y * 16 + 16) for px in range(x * 16, x * 16 + 16))


def ground(wx, wy, path=False):
    """The ground of a window, each pixel where the map takes it."""
    x0, y0 = (FIRST[0] + wx * 8) * 16, (FIRST[1] + wy * 8) * 16
    g = grid(SIZE, SIZE)
    for py in range(y0, y0 + SIZE):
        for px in range(x0, x0 + SIZE):
            g[py % SIZE][px % SIZE] = tone(px, py, path)
    return g


def name(wx, wy, path=False):
    return f'{"path" if path else "grass"}_hill_{"abcdefgh"[wx + 1]}{wy}'


# The windows with a slope on them, by row; a window with a single cell just touched by a shade stays plain grass.
WINDOWS = {False: [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (-1, 2), (0, 2), (1, 2), (2, 2),
                   (3, 2), (4, 2), (0, 3), (1, 3), (2, 3), (3, 3), (2, 4)],
           True: [(1, 1), (1, 2)]}



# The slabs of a flight, from the top: the first and last pixel across, and the joint between its two stones.
SLABS = [(3, 12, 8), (1, 13, 5), (2, 14, 10), (1, 14, 6), (2, 13, 9), (0, 14, 5)]
FLIGHTS = {'ruins': 0, 'foot': 1}


def steps(flight):
    """16x32: a flight of steps two cells tall, on the path. Each slab bends with the slope: the brow above is level under the
    ruins, and falls to the east at the foot of the hill."""
    g, r = grid(16, 32), random.Random(23 + flight * 7)

    def put(x, y, c):
        if 0 <= x < 16 and 0 <= y < 32:
            g[y][x] = c

    def bend(x):
        d = (x - 7.5) / 7.5
        return round(1.2 * d - .6 * d * d + .3) if flight else round(-1.6 * d * d + .4)

    for i, y0 in enumerate((1, 7, 13, 19, 26)):
        first, last, joint = SLABS[(i * 5 + 2) % 6 if flight else i]
        chip = r.choice((first, last))
        for x in range(first, last + 1):
            y, end = y0 + bend(x), x in (first, last)
            top = '5' if (i + (x < joint)) % 2 else '4'
            if not end:
                put(x, y, top if r.random() < .85 else 'W' if top == '5' else '3')
            put(x, y + 1, '3' if x == last else '5' if x == first else top if r.random() < .6 else '4')
            put(x, y + 2, '3' if x == last or r.random() < .25 else '4')
            if not (x == chip and i % 2):
                put(x, y + 3, '2')
            put(x, y + 4, 'z' if end else 'm')
            if x == joint:                                       # grass in the joint
                for k, c in enumerate('jGG1'):
                    put(x, y + k, c)
        for x in range(first + 1, last):                         # moss on the front
            if r.random() < .14:
                put(x, y0 + bend(x) + 3, 'G')
        for x in (first - 1, last + 1):                          # tufts at the sides
            y = y0 + bend(x)
            if r.random() < .75:
                put(x, y + 2, 'I')
                put(x, y + 1, 'j' if r.random() < .5 else 'I')
                if r.random() < .5:
                    put(x, y + 3, 'i')
        for x in range(first, last + 1):                         # and in the earth under a slab
            if r.random() < .2:
                put(x, y0 + bend(x) + 5, 'I')
    return g


def sprites():
    blocks = []
    for path, note in ((False, 'The grass'), (True, 'The path')):
        for wx, wy in WINDOWS[path]:
            x, y = FIRST[0] + wx * 8, FIRST[1] + wy * 8
            blocks.append(sprite_text(name(wx, wy, path), SIZE, SIZE, [('base', ground(wx, wy, path))],
                                      f'{note} on the slopes of the Vale, from ({x}, {y}) to ({x + 7}, {y + 7}) (tools/art/hills.py)'))
    for flight, k in FLIGHTS.items():
        g = steps(k)
        for half, rows in (('n', g[:16]), ('s', g[16:])):
            blocks.append(sprite_text(f'hill_steps_{flight}_{half}', 16, 16, [('base', rows)],
                                      'Old stone steps on the path up to the ruins (tools/art/hills.py)'))
    return [(OUT, '\n'.join(b.rstrip('\n') + '\n' for b in blocks))]
