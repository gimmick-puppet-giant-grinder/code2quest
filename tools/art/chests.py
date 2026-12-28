"""The chests that open. Each closed chest keeps its own drawing; here are the open ones, and in the same
sprite the two moments between: lid1 the lid just off the box, lid2 half way up. "base" is the chest open for
good. The box never moves: from its rim down every frame is the closed chest, pixel for pixel.

  chest_open                             the strongbox of the dungeons and the woods
  blanket_chest_open                     the painted chest, a folded blanket in it
  long_chest_l_open + long_chest_r_open  the long chest, two cells, folded linen in it
  sea_chest_open                         the sea chest: nets, corks and two caps

Standard library only."""
from common import sprite_text
from rooms import blanket_chest, ink, put, rect, rows_at
from saltmere import sea_chest
import topdown

TOWN = 'assets/sprites/tiles/town.sprite'
ROOMS = 'assets/sprites/tiles/rooms.sprite'
SEA = 'assets/sprites/tiles/saltmere.sprite'

BOX = ['.KYYYYYYYYYYYyK.', '.KUuUUUYYUUUuuK.', '.KUUUUYLYyUUUuK.', '.KUUUUUyyUUUuuK.', '.KnUUUUyUUUUUuK.',
       '.KnUUUUyUUUUUuK.', '.KuuuuuyuuuuuuK.', '..KKKKKKKKKKKK..']      # the strongbox from its rim down
UP = ['.KUuUUUYYUUUuuK.', '.KUUUUY1YyUUUuK.']                                # its lock, the hasp gone with the lid
E16 = '.' * 16
STRONG = {
    'base': [E16, '...KKKKKKKKKK...', '..KnnnnnnnnnnK..', '.KnUUUUyUUUUUuK.', '.KnuuuuyuuuuuuK.', '.KYYYYYYYYYYYyK.',
             '.KY1111111111yK.', '.KY1111111111yK.', BOX[0], *UP, *BOX[3:]],
    'lid1': [E16, E16, '...KKKKKKKKKK...', '..KnnnnynnnnnK..', '.KnSSSSySSSSSnK.', '.KnnnnnynnnnnUK.', '.KYYYYYYYYYYYyK.',
             '.K111111111111K.', BOX[0], *UP, *BOX[3:]],
    'lid2': [E16, E16, '...KKKKKKKKKK...', '..KYYYYYYYYYYK..', '.KnuuuuyuuuuuuK.', '.KYYYYYYYYYYYyK.',
             '.KY1111111111yK.', '.KY1111111111yK.', BOX[0], *UP, *BOX[3:]],
}


def above(g, y):
    """The closed chest with everything over row y gone: what is left is the box."""
    for r in range(y):
        g[r] = ['.'] * 16
    return g


def bare(g):
    """The outline taken off, to be drawn again round the lid in its new place."""
    return [['.' if c == 'm' else c for c in r] for r in g]


def blanket(frame):
    if frame == 'base':
        return blanket_chest(True)
    g = bare(above(blanket_chest(), 9))
    if frame == 'lid1':
        rect(g, 1, 7, 14, 8, 'K')                                      # the dark under the lid
        rect(g, 1, 2, 14, 4, 'h'); rect(g, 1, 5, 14, 5, 'H'); rect(g, 1, 6, 14, 6, 'g')
        band = range(2, 7)
    else:
        rect(g, 1, 3, 14, 8, 'K')
        rect(g, 2, 5, 13, 6, 'C'); rect(g, 2, 7, 13, 7, 'c')           # the blanket
        rect(g, 1, 1, 14, 1, 'H'); rect(g, 1, 2, 14, 2, 'g'); rect(g, 1, 3, 14, 3, 'u')
        band = range(1, 3)
    for y in band:
        put(g, 3, y, '2'); put(g, 11, y, '2')
    return ink(g)


def long(part, frame):
    g = above(topdown.grid('long_chest_' + part), 10)
    west = part == 'l'
    a, b = (1, 15) if west else (0, 14)
    straps = (4, 13) if west else (1, 11)

    def row(y, c, strap=None):
        rect(g, a, y, b, y, c)
        for x in straps:
            if strap:
                put(g, x, y, strap)
        put(g, 0 if west else 15, y, 'm')

    def top(y):
        rect(g, a, y, b, y, 'm')

    if frame == 'lid1':
        top(1); row(2, 'S')
        for y in (3, 4, 5):
            row(y, 'n', '4')
        row(6, 'U', '3'); row(7, 'm'); row(8, 'K'); row(9, 'K')
        return g
    if frame == 'lid2':
        top(1); row(2, 'S', '4'); row(3, 'U', '3'); row(4, 'u')
        inside = 5
    else:
        top(0); row(1, 'n'); row(2, 'U', '3'); row(3, 'u', '3')
        inside = 4
    for y in range(inside, 10):
        row(y, 'K')
    x0, x1 = (3, 15) if west else (0, 12)                              # white linen, its creases
    rect(g, x0, 6, x1, 7, 'W'); rect(g, x0, 8, x1, 9, '5')
    fold = 9 if west else 5
    rect(g, fold, 6, fold, 9, '4')
    return g


def sea(frame):
    g = bare(above(sea_chest(), 8))
    if frame == 'lid1':
        rect(g, 1, 7, 14, 7, 'K')
        rect(g, 2, 2, 13, 2, 'n'); rect(g, 1, 3, 14, 5, 'n'); rect(g, 1, 6, 14, 6, 'U')
        for y in range(3, 7):
            put(g, 4, y, '2'); put(g, 11, y, '2')
        for x in range(2, 13, 3):
            put(g, x, 3, '4')                                          # the dust stays on the lid
        return ink(g)
    if frame == 'lid2':
        rect(g, 1, 2, 14, 2, 'n'); rect(g, 1, 3, 14, 3, 'u')
        put(g, 4, 2, '2'); put(g, 11, 2, '2')
        rect(g, 1, 4, 14, 7, 'K')
    else:
        rect(g, 2, 1, 13, 1, 'U'); rect(g, 1, 2, 14, 2, 'u')
        put(g, 4, 1, '2'); put(g, 11, 1, '2'); put(g, 4, 2, '2'); put(g, 11, 2, '2')
        rect(g, 1, 3, 14, 7, 'K')
    rows_at(g, 2, 4, ['.y.y.y', 'y.y.y.', '.y.Y.y', 'y.y.y.'])         # a net, its corks
    put(g, 3, 5, 'n'); put(g, 6, 6, 'n')
    rows_at(g, 8, 4, ['.VV.', 'VVVV', 'QQQQ'])                         # two caps, one smaller
    rows_at(g, 12, 6, ['VV', 'QQ'])
    return ink(g)


def sprites():
    F = ('base', 'lid1', 'lid2')

    def one(out, name, draw, note):
        return (out, sprite_text(name, 16, 16, [(f, draw(f)) for f in F], note))
    return [one(TOWN, 'chest_open', STRONG.get, None),
            one(ROOMS, 'blanket_chest_open', blanket, None),
            one(ROOMS, 'long_chest_l_open', lambda f: long('l', f), None),
            one(ROOMS, 'long_chest_r_open', lambda f: long('r', f), None),
            one(SEA, 'sea_chest_open', sea, "The sea chest open: nets, corks and two caps.")]
