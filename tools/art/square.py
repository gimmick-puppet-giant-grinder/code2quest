"""What fills the square of Thornwick on a market day: stalls two tiles across, on the frame of
Reedholm's fish stall (reedholm.stall), each 32x32 and cut into _l and _r.

  veg_stall_l, _r           an awning of green and cream; cabbages, turnips and onions
  veg_stall_shut_l, _r      the same, its awning let down for the night
  cloth_stall_l, _r         rust and cream; rolls of cloth, and a small piece with ducklings on it
                            hanging over the front
  cloth_stall_shut_l, _r    the same, its awning let down for the night, the piece with the
                            ducklings showing under it
  empty_stall_l, _r         pale cloth, faded but clean; a bare counter that nobody uses
  eel_stall_l, _r           the same stall while the eel seller is there: smoked eels hung in a row from
                            a rod
  eel_barrel                16x24, a barrel standing beside it, shut, a stone on its lid

And for the days when people only meet there:

  bunting                   80x48, five cells wide: little flags on a string between two poles, high
                            enough to walk under; the poles stand on the two end cells
  notice_board_out          16x32, a board under a small roof on two posts, notes pinned on it
  cauldron                  16x32, an iron pot of soup over a low fire, steaming (f0 f1 f2); at night
                            only embers (n0 n1)

The open awnings and the bunting have two more frames, w1 and w2, for the wind: a pixel each way.

Light from the top left. Standard library only."""
from buildings import DARKER, ink, put, rect
from common import grid, settle, sprite_text
from reedholm import half, stall

OUT = 'assets/sprites/tiles/square.sprite'
GREEN = ('I', 'i', 'j')
RUST = ('N', 'M', 'q')
WIND = (('base', 0), ('w1', 1), ('w2', -1))

CABBAGE = ['..jJj..', '.jJJjj.', 'jjJjjjI', 'IjJjjII', '.IIIIi.', '..iii..']
TURNIP = ['h.h.h', '.hIh.', '.vPP.', 'vPPPp', 'WWWWx', '.WWx.', '..x..']
ONION = ['..Z..', '.LYy.', 'LYYYy', 'YYYYy', '.yyy.']
DUCK = ['..LY.', '..YFO', 'LYYY.', '.YYy.']


def lay(g, x0, y0, rows):
    for y, r in enumerate(rows):
        for x, c in enumerate(r):
            if c != '.':
                put(g, x0 + x, y0 + y, c)


def set_out(g, x0, y0, rows):
    """Something standing on the counter, inked round so that it parts from what is behind it."""
    for y, r in enumerate(rows):
        for x, c in enumerate(r):
            if c != '.':
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    X, Y = x + dx, y + dy
                    if not (0 <= Y < len(rows) and 0 <= X < len(r) and rows[Y][X] != '.') and 3 <= x0 + X <= 28:
                        put(g, x0 + X, y0 + Y, 'm')
    lay(g, x0, y0, rows)


def veg_stall(wind=0):
    g = stall(GREEN, wind=wind)
    for x, y, rows in ((4, 15, CABBAGE), (14, 14, TURNIP), (24, 15, ONION),
                       (8, 19, CABBAGE), (19, 17, TURNIP), (24, 20, ONION)):
        set_out(g, x, y, rows)
    return ink(g, 'm')


def roll(g, x, y, w, face, shade, light):
    """A roll of cloth lying on the counter, its end to the west with the turns showing."""
    rect(g, x + 2, y, x + w, y, light); rect(g, x + 2, y + 1, x + w, y + 1, face); rect(g, x + 2, y + 2, x + w, y + 2, shade)
    lay(g, x, y, ['.W', 'WU', '.x'])


def ducklings(g, y0, rows):
    """The small piece with the ducklings, `rows` of it, hanging over the front of the counter."""
    for y in range(rows):
        rect(g, 11, y0 + y, 20, y0 + y, 'C'); put(g, 20, y0 + y, 'c')
    lay(g, 11, y0 + 1, DUCK); lay(g, 15, y0 + 3, DUCK)
    rect(g, 11, y0 + rows - 1, 20, y0 + rows - 1, 'W')


def cloth_stall(wind=0):
    g = stall(RUST, wind=wind)
    roll(g, 3, 16, 11, 'B', 'b', 'c'); roll(g, 16, 16, 11, 'h', 'G', 'H')
    roll(g, 4, 20, 9, 'R', 'r', 'o'); roll(g, 20, 20, 8, 'Y', 'y', 'L')
    ducklings(g, 21, 9)
    return ink(g, 'm')


def shut(stripe, under=None):
    """A stall for the night: its awning let down in folds over the counter, in front of whatever
    `under` hangs there."""
    front = stall(stripe, down=10)
    g = [r[:] for r in front]
    if under:
        under(g)
        for y in range(26):
            for x in range(1, 31):
                if front[y][x] in 'Wxw' + ''.join(stripe):
                    g[y][x] = front[y][x]
    for x in range(4, 29, 4):                                        # its folds
        for y in range(8, 21):
            if g[y][x] in 'W' + stripe[0]:
                g[y][x] = {'W': 'w', stripe[0]: stripe[1]}[g[y][x]]
    return ink(g, 'm')


def empty_stall(wind=0):
    return ink(stall(('E', 'e', 'f'), wind=wind), 'm')


def bunting(wind=0):
    g = grid(80, 48)
    for px in (7, 71):                                              # the poles, a knob on top
        rect(g, px, 4, px, 46, 'n'); rect(g, px + 1, 4, px + 1, 46, 'U')
        rect(g, px, 2, px + 1, 3, 'Y'); put(g, px, 2, 'L')
        rect(g, px - 1, 45, px + 2, 46, 'U'); put(g, px - 1, 45, 'n')
    string = {x: 5 + round(8 * (1 - ((x - 40) / 31.5) ** 2)) for x in range(9, 71)}
    flags = (('R', 'r', 'o'), ('Y', 'y', 'L'), ('T', 't', 'D'), ('w', 'x', 'W'), ('I', 'i', 'j'))
    for i, x0 in enumerate(range(11, 66, 6)):                         # a flag every six pixels
        face, shade, light = flags[i % len(flags)]
        y0 = string[x0 + 2]
        for dy, (a, b) in enumerate(((0, 4), (0, 4), (0, 4), (1, 3), (1, 3), (2, 2))):
            for x in range(a, b + 1):
                put(g, x0 + x + (wind if dy > 1 else 0), y0 + 1 + dy, light if x == a and dy < 4 else shade if x == b else face)
    g = ink(g, 'm')
    for x, y in string.items():
        put(g, x, y, 'U')
    return g


def notice_board_out():
    g = grid(16, 32)
    for px in (2, 12):                                              # the posts
        rect(g, px, 6, px, 30, 'n'); rect(g, px + 1, 6, px + 1, 30, 'U')
    rect(g, 1, 4, 14, 4, 'q'); rect(g, 1, 5, 14, 6, 'N'); rect(g, 1, 7, 14, 7, 'M')     # a small roof of tiles
    for x in range(3, 14, 3):
        put(g, x, 6, 'M')
    rect(g, 3, 9, 12, 21, 'U'); rect(g, 3, 9, 12, 9, 'n'); rect(g, 3, 9, 3, 21, 'n')    # the frame
    rect(g, 4, 10, 11, 20, 'X'); rect(g, 4, 10, 11, 10, 'z')                           # the board, the roof's shade on it
    lay(g, 4, 11, ['WWWw', 'W44w', 'WWWw', 'W4Ww', 'wwww'])                          # the notes
    lay(g, 9, 12, ['WWw', 'W4w', 'www'])
    lay(g, 5, 17, ['WWw', 'WRw', 'www']); lay(g, 9, 16, ['ffE', 'f4E', 'f4E', 'EEE'])
    for x, y, c in ((5, 11, 'R'), (10, 12, 'O'), (10, 16, 'B')):                     # pins
        put(g, x, y, c)
    return ink(g, 'm')


# Puffs of steam, each (x, y, rows): they rise, spread and thin out.
EEL = ['.2.', '132', '143', '132', '12.', '.12', '.13', '12.', '1..']


def eel_stall(wind=0):
    g = stall(('E', 'e', 'f'), wind=wind)
    rect(g, 3, 14, 28, 14, 'U')                                      # the rod
    for i, x in enumerate((4, 8, 12, 16, 20, 24)):
        lay(g, x, 15 + (i % 2), EEL); put(g, x + 1, 14, 'x')          # a loop of string on the rod
    return ink(g, 'm')


def eel_barrel():
    g = grid(16, 24)
    lay(g, 2, 7, ['.nnnnnnnnnU.', 'nnnnnnnnnnUU', '.UUUUUUUUUu.'])       # the lid
    for y in range(10, 22):                                          # the staves, rounder in the middle
        a, b = (2, 13) if 12 <= y <= 19 else (3, 12)
        for x in range(a, b + 1):
            put(g, x, y, 'u' if x % 3 == 1 else 'n' if x < 7 else 'U')
    for y in (11, 19):                                               # two hoops
        rect(g, 2, y, 13, y, '3'); rect(g, 3, y, 5, y, '4'); rect(g, 11, y, 13, y, '2')
    lay(g, 5, 4, ['.554..', '55443.', '544332'])                     # the stone
    return ink(g, 'm')


STEAM = [[(4, 9, ['.WW.', 'WWW5', '.544']), (7, 4, ['WW.', 'W54', '.4.']), (4, 0, ['.5', '4.'])],
         [(5, 7, ['.WW.', 'WWW5', '.544']), (6, 2, ['WW.', 'W54', '.4.']), (8, 10, ['WW', '54'])],
         [(6, 5, ['.WW.', 'WWW5', '.544']), (4, 1, ['WW', '54']), (5, 10, ['.WW', 'W54'])]]
FIRE = [['..Y...Y...', '.YLY.YLYO.', 'OYLLYLLYOo'],
        ['...Y...Y..', '.OYLY.YLY.', 'oOYLLYLLYO'],
        ['.Y...Y....', 'YLYO.YLY..', 'OLLYOYLLYo']]
EMBERS = [['..........', '..o....o..', '.oOoroOoro'], ['..........', '..r....o..', '.orOoroOor']]


def cauldron(fire, steam):
    g = grid(16, 32)
    for y, a, b in ((14, 3, 12), (15, 2, 13), (16, 2, 13), (17, 1, 14), (18, 1, 14), (19, 1, 14), (20, 1, 14), (21, 2, 13),
                    (22, 2, 13), (23, 3, 12), (24, 5, 10)):           # the pot, round, lit on its left
        for x in range(a, b + 1):
            put(g, x, y, '1' if x > b - 3 or y > 22 else '3' if x < a + 3 and y < 21 else '2')
    put(g, 3, 17, '4'); put(g, 3, 18, '4')
    rect(g, 3, 13, 12, 13, '3'); rect(g, 2, 14, 13, 14, '3'); rect(g, 4, 14, 11, 14, 'n')     # the rim and the soup
    for x, c in ((5, 'q'), (7, 'Y'), (8, 'q'), (10, 'h')):
        put(g, x, 14, c)
    rect(g, 2, 15, 13, 15, '4'); rect(g, 11, 15, 13, 15, '3')
    rect(g, 11, 9, 11, 13, 'n'); put(g, 12, 8, 'n'); put(g, 12, 9, 'U')                       # a ladle left in it
    for px in (2, 13):                                               # its feet
        rect(g, px, 23, px, 27, '1')
    rect(g, 4, 28, 11, 28, 'U'); rect(g, 5, 29, 10, 29, 'u')          # the logs
    lay(g, 3, 25, fire)
    for x, y, c in ((1, 28, '4'), (3, 29, '3'), (6, 30, '4'), (9, 30, '3'), (12, 29, '3'), (14, 28, '2')):   # a ring of stones
        put(g, x, y, c); put(g, x + (1 if x < 14 else -1), y, '2')
    g = ink(g, 'm')
    for x, y, rows in steam:                                         # with no outline
        lay(g, x, y, rows)
    return g


# The seed of each stall's foot: an awning let down leaves the same foot as the open one, and the eels
# take the place of the empty stall.
FEET = {'veg_stall': 41, 'cloth_stall': 42, 'empty_stall': 43, 'eel_stall': 43}


def stand(name, g):
    """Settle a stall's legs in the paving, a pixel at most: they are only four pixels tall."""
    return settle(g, DARKER, seed=FEET[name.removesuffix('_shut')], deep=1)


def sprites():
    out = [(OUT, sprite_text('bunting', 80, 48, [(f, bunting(w)) for f, w in WIND], 'Little flags on a string between two poles, five cells wide; people walk under it.')),
           (OUT, sprite_text('notice_board_out', 16, 32, [('base', notice_board_out())], 'A notice board outdoors, on two posts under a small roof.')),
           (OUT, sprite_text('eel_barrel', 16, 24, [('base', eel_barrel())], 'A barrel, shut, a stone on its lid.')),
           (OUT, sprite_text('cauldron', 16, 32, [(f'f{i}', cauldron(FIRE[i], STEAM[i])) for i in range(3)]
                             + [(f'n{i}', cauldron(EMBERS[i], [])) for i in range(2)], 'A pot of soup over a low fire; at night only embers.'))]
    for name, draw, what in (('veg_stall', veg_stall, 'A stall of cabbages, turnips and onions'),
                             ('cloth_stall', cloth_stall, 'A stall of cloth'),
                             ('empty_stall', empty_stall, 'A stall that nobody uses, clean and bare'),
                             ('eel_stall', eel_stall, 'The same stall, smoked eels hung from a rod')):
        for side, where in (('l', 'west'), ('r', 'east')):
            out.append((OUT, sprite_text(f'{name}_{side}', 16, 32, [(f, half(stand(name, draw(w)), side)) for f, w in WIND], f'{what}, its {where} half.')))
    for name, g, what in (('veg_stall_shut', shut(GREEN), 'The stall of vegetables, its awning down'),
                          ('cloth_stall_shut', shut(RUST, lambda g: ducklings(g, 21, 9)), 'The stall of cloth, its awning down')):
        for side, where in (('l', 'west'), ('r', 'east')):
            out.append((OUT, sprite_text(f'{name}_{side}', 16, 32, [('base', half(stand(name, g), side))], f'{what}, its {where} half.')))
    return out
