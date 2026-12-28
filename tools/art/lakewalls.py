"""The walls and the windows of the houses of Reedholm, at the scale of the people (docs/ART_GUIDE.md):

  wall_boards            the walls of the houses on stilts: upright boards as on their fronts, with
                         every frame of a room (tools/art/walls.py).
  wall_blocks            the walls of the stone houses: large pale blocks in even courses, the same frames.
  window_lake            their window: a plain frame, the lake and the sky in it, no shutters.
  window_lake_shutters, window_lake_pots
                         the same window with shutters, or with pots on its sill.

Each window has its _night, the lake dark. The windows are overlays on the wall. Standard library only."""
import walls
from common import grid, sprite_text
from rooms import ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/lakewalls.sprite'

BOARDS = {'lit': 's', 'top': 'n', 'dark': 'U', 'face_lit': 'U', 'face': 'u', 'seam': 'm', 'step': 4,
          'high': {13: 9, 14: 10, 15: 11}, 'under': {0: 4, 1: 5, 2: 6}}
BOARDS_FACE = """
mmmmmmmmmmmmmmmm
uuuuuuuuuuuuuuuu
UzUUUzUUUUzUUUzU
ZXXzZXXzZZXzZXXz
ZXXzZXXzZXXzZXXz
ZXXzZXXzZXXzZXXz
ZXXzZXZzXXXzZXXz
ZXXzZXXzZXXzZXXz
ZXXzZXXzZXXzZXXz
ZXXzZXXzZXXzZXXz
ZXXzZXXzZXXzZZXz
ZXXzZXXzZXXzZXXz
ZXXzZXXzZXXzZXXz
nnnnnnnnnnnnnnnn
UUUUUUUUUUUUUUUU
mmmmmmmmmmmmmmmm
""".split()


def whole_wall(m, rows):
    """The face l c r, its two ends inked, and every frame of a room beside it."""
    c = [list(r) for r in rows]
    face = [('l', [['m'] + r[1:] for r in c]), ('c', c), ('r', [r[:15] + ['m'] for r in c])]
    return face + walls.room(m, face)


def wall_boards():
    return whole_wall(BOARDS, BOARDS_FACE)


BLOCKS = {'lit': '5', 'top': '4', 'dark': '3', 'face_lit': '3', 'face': '2', 'seam': 'm', 'step': 8,
          'high': {13: 9, 14: 10, 15: 11}, 'under': {0: 4, 1: 5, 2: 6}}
BLOCKS_FACE = """
mmmmmmmmmmmmmmmm
2222222222222222
3333333333333333
4555554345555443
5444443344444443
4444443344444433
3333333333333333
5543455555543455
4433544444443354
4433444444443344
3333333333333333
4555444345555543
4444443344444443
2222222222222222
1111111111111111
mmmmmmmmmmmmmmmm
""".split()


def wall_blocks():
    return whole_wall(BLOCKS, BLOCKS_FACE)


def window_lake(night=False):
    """16x24, its middle where window_inn has it. At night the lake is dark, a few stars over it and
    the moon broken up on the water."""
    g = grid(16, 24)
    rect(g, 2, 4, 13, 17, 'n'); rect(g, 2, 4, 13, 4, 'S'); rect(g, 13, 5, 13, 17, 'U')
    for y in range(6, 17):
        for x in range(4, 12):
            if night:
                put(g, x, y, 'b' if y < 11 else '1' if y % 3 else 'Q')
            else:
                put(g, x, y, 'W' if y < 8 and x < 7 else 'D' if y < 10 else 'C' if y == 10 else 'A' if y % 3 else 'T')
    if night:
        for x, y, c in ((5, 7, '5'), (10, 6, '4'), (9, 9, '5'), (10, 13, '4'), (9, 14, 'V'), (10, 15, '4'), (5, 15, 'V')):
            put(g, x, y, c)
    rect(g, 7, 5, 8, 17, 'U'); rect(g, 7, 5, 7, 17, 'n'); rect(g, 4, 11, 11, 11, 'U')
    rect(g, 1, 18, 14, 18, 'S'); rect(g, 1, 19, 14, 19, 'U')
    return ink(g)


def window_shutters(night=False):
    """The same window, narrower, a shutter open on each side: slate blue, two battens."""
    g = grid(16, 24)
    src = window_lake(night)
    for y in range(4, 18):                                             # its panes, two columns less a side
        for x, sx in zip(range(4, 12), (2, 4, 5, 7, 8, 10, 11, 13)):
            put(g, x, y, src[y][sx])
        put(g, 3, y, 'm'); put(g, 12, y, 'm')
        for x, c in ((1, 'V'), (2, 'Q'), (13, 'V'), (14, 'Q')):
            put(g, x, y, 'a' if y in (7, 14) else c)
    rect(g, 3, 18, 12, 18, 'S'); rect(g, 3, 19, 12, 19, 'U')
    return ink(g)


def window_pots(night=False):
    """The same window with two pots of geraniums on its sill."""
    g = [['.' if c == 'm' else c for c in r] for r in window_lake(night)]
    for x, flower in ((3, 'o'), (9, 'O')):
        rows_at(g, x, 11, ['.F.F'.replace('F', flower), 'jIjI', 'IjIi', '.Ii.', 'qNNM', '.NM.'])
    rect(g, 0, 17, 15, 17, 'S'); rect(g, 0, 18, 15, 18, 'U'); rect(g, 0, 19, 15, 19, '.')
    for x in range(16):
        g[19][x] = '.'
    return ink(g)


def sprites():
    out = [(OUT, sprite_text('wall_boards', 16, 16, wall_boards(),
                             'Upright boards, inside the houses on stilts: the face l c r, then the frames of a room.')),
           (OUT, sprite_text('wall_blocks', 16, 16, wall_blocks(),
                             'Pale blocks in even courses, inside the stone houses: the face l c r, then the frames of a room.'))]
    for name, draw, note in (('window_lake', window_lake, 'A window on the lake, for the homes of Reedholm.'),
                             ('window_lake_shutters', window_shutters, 'The window on the lake with its shutters.'),
                             ('window_lake_pots', window_pots, 'The window on the lake, geraniums on its sill.')):
        out.append((OUT, sprite_text(name, 16, 24, [('base', draw())], note)))
        out.append((OUT, sprite_text(name + '_night', 16, 24, [('base', draw(True))], 'The same at night.')))
    return out
