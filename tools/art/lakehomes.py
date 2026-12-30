"""Pieces for the homes of Reedholm, at the scale of the people (docs/ART_GUIDE.md):

  kettle_stove           a little iron cooker without a pipe, a copper kettle on it, steaming;
  kettle_stove_low       the same at night, the coals low and the kettle quiet.
  net_mended_{n,s}       a net hung over a trestle, two cells long, more patches than net.
  lost_shelf_{l,r}       a low shelf two cells long with what was left in the boat: a glove,
                         an open umbrella, another glove.

The cooker is an overlay on the wall. The walls and the windows are in tools/art/lakewalls.py. Standard library only."""
from common import grid, sprite_text
from furnish import cells
from rooms import box, ink, put, rect, rows_at

OUT = 'assets/sprites/tiles/lakehomes.sprite'


def kettle_stove(lit=True, step=0):
    """16x32 on the wall's row: iron legs, a door on the coals, the kettle on the plate."""
    g = grid(16, 32)
    rect(g, 1, 18, 14, 19, '3'); rect(g, 1, 18, 13, 18, '4')          # the hot plate
    rect(g, 2, 20, 13, 28, '2'); rect(g, 2, 20, 2, 28, '3'); rect(g, 12, 20, 13, 28, '1')
    rect(g, 4, 22, 10, 26, 'K')                                       # the grate
    if lit:
        for x in range(5, 10):
            put(g, x, 25, 'o'); put(g, x, 26, 'R')
            put(g, x, 24, 'O' if (x + step) % 2 else 'o')
            if (x + step) % 3 == 0:
                put(g, x, 23, 'L')
    else:
        for x in range(5, 10):
            put(g, x, 26, 'R' if x % 2 else 'r')
    rect(g, 4, 22, 4, 26, '3'); rect(g, 7, 22, 7, 23, '3')
    put(g, 11, 24, 'Y')
    rect(g, 2, 29, 3, 30, '1'); rect(g, 12, 29, 13, 30, '1')
    rows_at(g, 2, 8, [
        '....nnnn...',
        '...n....n..',
        '...n....n..',
        '....NNNN...',
        '..NqqNNNN..',
        's.qSqNNNMM.',
        'sNqSqNNNMM.',
        '.sNqNNNNMM.',
        '..NNNNNMMM.',
        '..MMMMMMM..'])
    g = ink(g)
    if lit:                                                          # steam from the spout, no ink round it
        for x, y in (((1, 10), (2, 8), (1, 6), (2, 5), (3, 3)) if step == 0 else ((1, 11), (0, 9), (1, 7), (2, 6), (1, 4), (2, 2))):
            put(g, x, y, 'W'); put(g, x + 1, y, '5')
    return g


PATCHES = [(3, 12, 4, 4, 'R', 'o'), (8, 11, 4, 3, 'B', 'c'), (7, 16, 5, 4, 'Y', 'L'), (3, 19, 3, 5, 'h', 'H'),
           (9, 22, 4, 3, 'N', 'q'), (5, 26, 4, 4, 'V', 'T'), (10, 28, 3, 4, 'P', 'v'), (3, 31, 3, 2, 'R', 'o')]


def net_mended():
    """16x40 over two cells: two posts and a bar, the net over it down to the floor, its patches."""
    g = grid(16, 40)
    rect(g, 1, 6, 2, 37, 'n'); rect(g, 2, 7, 2, 37, 'U')
    rect(g, 13, 6, 14, 37, 'n'); rect(g, 14, 7, 14, 37, 'U')
    rect(g, 1, 8, 14, 9, 'n'); rect(g, 1, 8, 14, 8, 'S')
    for y in range(10, 35):
        for x in range(3, 13):
            put(g, x, y, '4' if (x + y) % 4 == 0 else '3' if (x - y) % 4 == 0 else 'm')
    for x, y, w, h, c, lit in PATCHES:                                # each its own cloth, stitched on
        y += 1
        rect(g, x, y, x + w - 1, y + h - 1, c)
        rect(g, x, y, x + w - 1, y, lit)
        for a in range(0, w, 2):                                      # big careless stitches
            put(g, x + a, y + h, 'W')
    for x in range(3, 13):                                            # corks along the hem
        put(g, x, 35, 'O' if x % 3 == 0 else '3')
    return ink(g)


def lost_shelf():
    """32x24: a long low shelf seen from the front and above, the lost things on it and under it."""
    g = grid(32, 24)
    box(g, 1, 30, 9, 5, 9)
    rect(g, 3, 16, 14, 21, 'u'); rect(g, 17, 16, 27, 21, 'u')         # two open bays
    rect(g, 3, 16, 14, 16, 'K'); rect(g, 17, 16, 27, 16, 'K')
    glove = ['....a.a..', '..a.b.b..', '..b.b.b.a', '..b.b.b.b', '..b.b.b.b', 'a.bbbbbbd', 'babbbbbbd',
             '.bbbbbbbd', '...bbbd..', '..WWWW5..']
    for x, tones in ((1, 'oRr'), (21, 'cBb')):                        # a red glove, and a blue one: not a pair
        rows_at(g, x, 3, [r.translate(str.maketrans('abd', tones)) for r in glove])
    rows_at(g, 10, 1, [                                               # the umbrella, open to dry
        '.....Y.....', '...HhhGG...', '.HhhHhGGGg.', 'HhhHhhhGGgg', 'Hh.hhhGG.gg', '.....n.....', '.....n.....',
        '.....n.....', '.....n.....', '...n.n.....', '...nnn.....'])
    rows_at(g, 5, 18, ['.Yyy.', 'YLYyY', 'YYyYy', 'yYyyy'])           # a basket of the smaller things
    rows_at(g, 19, 18, ['WW.qq', '5W5Nq', '444NM', '444MM'])
    return ink(g)


def sprites():
    out = [(OUT, sprite_text('kettle_stove', 16, 32, [('f0', kettle_stove(True, 0)), ('f1', kettle_stove(True, 1))],
                             'A small cooker with no pipe, the kettle whistling.')),
           (OUT, sprite_text('kettle_stove_low', 16, 32, [('base', kettle_stove(False))], 'The same at night, the coals low.'))]
    for name, g in cells(net_mended(), [('net_mended_n',), ('net_mended_s',)]):
        out.append((OUT, sprite_text(name, 16, len(g), [('base', g)], 'A mended net over a trestle.')))
    for name, g in cells(lost_shelf(), [('lost_shelf_l', 'lost_shelf_r')]):
        out.append((OUT, sprite_text(name, 16, len(g), [('base', g)], 'Things left behind in a boat.')))
    return out
