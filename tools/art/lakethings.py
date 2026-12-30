"""What each home of Reedholm has and no other does, at the scale of the people (docs/ART_GUIDE.md):

  name_hooks_{l,m,r}     four hooks on the wall with four names, what each of them left there. An overlay.
  hook_cushion           the cushion on the floor, under the fourth hook.
  big_net_*              a net stretched out to be mended, four cells by two, a red thread half way along.
  fishing_rods_{l,r}     rods in a small box; one has a bell, muffled with a rag.
  boat_cradle            a cradle built like a boat: a keel, one very small oar, a baby asleep.
  princess_list          a small sheet of paper pinned to the wall. An overlay.
  reed_bench_*           a bench of cut reeds in bundles, two cells by two.
  reed_tools_{l,r}       a low block with a sickle and a knife, a basket of trimmed reeds.
  pipe_rack_{l,r}        eleven pipes in their rack. An overlay.
  fish_smoker_{l,r}      a box of planks over embers, fish hanging in the smoke.
  smoke_tools            kindling behind a basket of perch.
  entry_floor_0..6       the row inside a door paved from wall to wall, ash at its left end; walked on.
  chair_mid_l            a chair half way along a table two cells deep, on its right.
  chair_in_{l,r,down}    a chair pushed in under the desk on that side, a part of its seat out of sight.
  salve_shelf            jars of salve and jars of perch, all the same jar. An overlay.
  floor_hatch            a hatch in the floor with its ring.
  knotted_line           a line hung in loops on the wall, thirty knots. An overlay.
  eel_trap_cat           a wicker eel trap, a cat asleep in it.
  helmet_shelf           the guard's helmets, all alike. An overlay.
  forge_mouth_{l,r}      a wide forge up to the ceiling; forge_mouth_low_* its embers at night. Overlays.
  boat_models_{l,m,r}    a shelf of small boats. An overlay.
  hull_*                 a hull keel up on trestles, fresh tar, a sign and a handprint, three cells by three.
  keep_barge_*           the barge of the keep, clean, its heron on the side, three cells by three.
  lamb_box               a lamb asleep in the wood box.
  woodpile_low           the logs for the fire, no wider than their cell.
  nightstand_small       the smallest of bedside tables.
  rag_rug_*              a woven rug, three cells by two; walked on.
  muddy_boots            boots on a mat, toes to the door.

Standard library only."""
import math

from common import grid, sprite_text
from furnish import cells
from rooms import box, ink, put, rect, rows_at, speck

OUT = 'assets/sprites/tiles/lakethings.sprite'


def name_hooks():
    """48x32 on the wall's row: a board, four hooks, a name over each, and what each of them left there."""
    g = grid(48, 32)
    rect(g, 1, 8, 46, 11, 'n'); rect(g, 1, 8, 46, 8, 'S'); rect(g, 1, 11, 46, 11, 'U')
    for i, x in enumerate((6, 18, 30, 42)):
        rect(g, x - 2, 9, x + 2, 10, 'W')
        for dx in ((-1, 1), (-2, 0, 2), (-1, 0), (-2, -1, 1))[i]:
            put(g, x + dx, 9 + (dx + i) % 2, 'm')                      # a name, too small to read
        rect(g, x, 12, x, 13, '4')
    rows_at(g, 2, 13, ['..EeE..', '.E.E.e.', 'E..E..e', 'E..E..e', 'e..e..z', '.e.e.z.', '..eez..'])          # a coil of line
    rows_at(g, 13, 13, ['....YY....', '..YYyyYY..', '.LYYYYYYy.', 'LYYYmYYYyy', 'YY.YmYY.yy', 'YY.YmYY.yy', 'yy.YmYY.yy', '...YmYY...', '...YYYy...', '...yyyy...'])  # an oilskin
    rows_at(g, 27, 13, ['..444..', '..3.3..', '.33333.', '.YLLY2.', '.YWLY2.', '.YLLY2.', '.33332.'])          # a lantern
    rows_at(g, 38, 14, ['..oRR...', '.oRRRRr.', 'rrrrrrrr'])           # a flat cap
    return ink(g)


def big_net():
    """64x40 over four cells by two, stretched between pegs just off the floor: the boards show through."""
    g = grid(64, 40)

    def edge(x):                                                       # how much each long side sags
        return round(2 * (1 - ((x % 16) - 7.5) ** 2 / 64))
    for x in range(3, 61):
        t, b = 11 + edge(x), 35 - edge(x)
        for y in range(t, b + 1):
            if (x + y) % 6 == 0 or (x - y) % 6 == 0:
                put(g, x, y, '5' if y < 20 else '4')
        put(g, x, t, 'E'); put(g, x, t + 1, 'z'); put(g, x, b, 'E'); put(g, x, b + 1, 'z')
        if x % 8 in (3, 4):                                            # corks along the head rope
            put(g, x, t - 1, 'O'); put(g, x, t, 'N'); put(g, x, b, '3'); put(g, x, b + 1, '2')
    for y in range(12, 35):
        put(g, 3, y, 'E'); put(g, 4, y, 'z'); put(g, 60, y, 'E'); put(g, 59, y, 'z')
    for y in range(13, 34):                                            # the red thread, as far as somebody got
        x = 34 + (1, 2, 1, 0)[y // 2 % 4]
        put(g, x, y, 'o'); put(g, x + 1, y, 'R')
    rows_at(g, 37, 18, ['.mmmmmm..', '.mWWWWWmm', '.mWWWWWWm', '.mW333WWm', 'mWWWW33Wm', 'mW33WWWWm', 'mWWW33Wm.', 'mWWWWWWm.', 'mmmmWW5m.', '....mmmm.'])   # a scrap of paper, aslant
    rows_at(g, 41, 17, ['oR', 'Rr'])                                   # and its pin
    for x, y in ((1, 9), (60, 9), (1, 32), (60, 32)):                  # the pegs
        rect(g, x, y, x + 2, y + 5, 'n'); rect(g, x + 2, y + 1, x + 2, y + 5, 'U'); rect(g, x, y, x + 2, y, 'S')
        for yy in range(y, y + 6):
            put(g, x - 1, yy, 'm')
            if x + 3 < 64:
                g[yy][x + 3] = 'm'
        for xx in range(x, x + 3):
            put(g, xx, y - 1, 'm'); put(g, xx, y + 6, 'm')
    return g


def fishing_rods():
    """32x32 over two cells: a narrow box in the corner, five thin rods leaning out of it like a fan, their reels low
    down. No taller than a person. The middle one has a bell, in a red rag."""
    g = grid(32, 32)
    rods = ((3, 1, 7, 'n'), (6, 5, 5, 'E'), (9, 10, 5, 'N'), (12, 16, 5, 'E'), (14, 22, 7, 'n'))
    for x0, x1, top, c in rods:                                        # from the box up to the tip
        for y in range(top, 25):
            put(g, x0 + round((x1 - x0) * (24 - y) / (24 - top)), y, c)
    g = ink(g)
    for x0, x1, top, c in rods:                                        # the reel
        x = x0 + round((x1 - x0) * 5 / (24 - top))
        put(g, x, 19, '5'); put(g, x, 20, '3')
    for y in range(24, 31):                                            # hard against the wall on its left
        rect(g, 1, y, 16, y, 'n' if y < 26 else 'U')
    rect(g, 1, 24, 16, 24, 'S'); rect(g, 2, 25, 15, 25, 'K'); rect(g, 16, 26, 16, 30, 'u'); rect(g, 1, 28, 15, 28, 'u')
    for y in range(23, 31):
        put(g, 0, y, 'm'); put(g, 17, y, 'm')
    rect(g, 1, 31, 16, 31, 'm')
    rows_at(g, 7, 7, ['.mmmmm.', 'mooRRRm', 'moRWWRm', 'mRRRRrm', '.mLYym.', '.mYYym.', '..mmm..'])   # the bell in its rag
    return g


def boat_cradle():
    """16x24: a small clinker hull with a keel, on two chocks; the baby in it, and an oar."""
    g = grid(16, 24)
    rows_at(g, 0, 7, [
        '..n..........n..',
        '..nn........nn..',
        '.SnnWWWWWWWWnnS.',
        '.nnWWssssssWWUn.',
        '.nnWsssssssSWUn.',
        '.nUWskssksSSWUn.',
        '.nUWsskkssWWWUn.',
        '.nUcCCCCCCCCBUn.',
        '.nUccCcCcCcBBUn.',
        '..SSSSSSSSSSSS..',
        '..nnnnnnnnnnnU..',
        '..UUUUUUUUUUUU..',
        '...nnnnnnnnnU...',
        '....UUUUUUUU....',
        '..y....uu....y..',
        '..yyyyyyyyyyyy..'])
    g = ink(g)
    for i in range(9):                                                 # the oar, leaning on the side
        put(g, 14, 9 + i, 'S' if i < 6 else 'E')
    rows_at(g, 13, 15, ['EEm', 'EEm', 'EEm', 'mm.'])
    return g


def princess_list():
    """16x24: a sheet of paper no wider than a hand is long, pinned beside the window, line after line on it."""
    g = grid(16, 24)
    rect(g, 5, 7, 10, 16, 'W'); rect(g, 10, 8, 10, 16, '5')
    rect(g, 6, 8, 9, 8, 'm')                                           # the title
    for y, n in ((10, 3), (12, 4), (14, 2)):
        rect(g, 6, y, 5 + n, y, 'l' if y == 10 else '4')
    g = ink(g)
    put(g, 7, 6, 'R'); put(g, 8, 6, 'r')                               # the pin
    return g


def reed_bench():
    """32x40 over two cells by two: a trestle top, three bundles of reeds along it, tied twice, the brown
    plumes past the end of the wood."""
    g = grid(32, 40)
    box(g, 1, 26, 11, 21, 4)
    for x in (2, 23):
        rect(g, x, 34, x + 2, 38, 'U'); rect(g, x + 2, 34, x + 2, 38, 'u')
    for k, y0 in enumerate((8, 16, 24)):
        a = (3, 2, 4)[k]
        for r, c in enumerate('fEjEeX'):                               # the stalks, lit from above
            rect(g, a + (r in (0, 5)), y0 + r, 24, y0 + r, c)
        for x, r in ((6, 1), (13, 3), (20, 1), (10, 4), (17, 2)):      # a joint here and there
            put(g, x + k, y0 + r, 'X')
        rows_at(g, 24, y0 - 1, ['..MX...', 'EMXMXX.', 'EXMXMMX', 'EMXMXX.', 'EXMXMMX', 'EMXMXX.', '..MX...'])
        for x in (8, 18):
            rect(g, x, y0, x, y0 + 5, 'R'); rect(g, x + 1, y0, x + 1, y0 + 5, 'r')
        rect(g, a + 1, y0 + 6, 23, y0 + 6, 'U')                        # its shade on the wood
    return ink(g)


def reed_tools():
    """32x24: a basket of trimmed reeds, and a low block with a sickle and a whetstone on it."""
    g = grid(32, 24)
    for i, x in enumerate((3, 5, 7, 9, 11)):
        top = (10, 9, 11, 9, 10)[i]
        rect(g, x, top, x, 14, 'E' if i % 2 else 'j'); rect(g, x + 1, top + 1, x + 1, 14, 'I' if i % 2 else 'e')
        put(g, x, top, 'M'); put(g, x, top + 1, 'X')
    for y in range(13, 23):
        for x in range(2, 14):
            put(g, x, y, 'S' if y == 13 else 'Y' if (x // 2 + y // 2) % 2 else 'y')
    box(g, 16, 30, 9, 8, 6)
    g = ink(g)
    rows_at(g, 17, 10, ['..WWWW...', '.WW..5W..', 'WW....5..', 'W....55..', '.....RR..', '....RR...'])
    rect(g, 27, 12, 28, 14, '4'); rect(g, 27, 14, 28, 14, '3')
    return g


def pipe_rack():
    """32x24: three narrow shelves on the plaster, eleven pipes on them: four, four and three."""
    g = grid(32, 24)
    for k, (y, n) in enumerate(((7, 4), (13, 4), (19, 3))):
        for i in range(n):
            x = 4 + i * 6 + (k == 2) * 3
            c, d = ('NM', 'Uu', 'yu', 'RM')[(i + k) % 4]
            rows_at(g, x, y - 4, [t.replace('a', c).replace('b', d) for t in ('....m', 'a.bm.', 'aab..', 'aa...')])
    for y in (7, 13, 19):
        rect(g, 3, y, 28, y, 'S'); rect(g, 3, y + 1, 28, y + 1, 'U')
        put(g, 2, y, 'm'); put(g, 2, y + 1, 'm'); put(g, 29, y, 'm'); put(g, 29, y + 1, 'm')
        rect(g, 3, y + 2, 28, y + 2, 'm')
    return g


def fish_smoker(step=0):
    """32x32: a box of planks open in front, two rows of perch on their hooks, embers under them."""
    g = grid(32, 32)
    box(g, 1, 30, 5, 5, 21)
    for x in (7, 15, 23):
        rect(g, x, 5, x, 8, 'U')
    rect(g, 4, 12, 27, 28, 'K')
    rect(g, 4, 13, 27, 13, '3')                                        # the rod they hang from
    for i, x in enumerate((6, 11, 17, 22)):
        rows_at(g, x, 14, ['O.O', '.Y.', 'OYy', 'YyY', 'OYy', 'YyY', 'YmY', '.Y.'])
    for x in range(5, 27):
        if (x * 7) % 5 != 0:
            put(g, x, 27, 'o' if (x + step) % 3 else 'O')
        put(g, x, 28, 'R' if x % 3 else 'r')
    for i, x in enumerate((8, 14, 20, 25)):                            # smoke inside
        for y in range(21, 27):
            if (y + i + step * 2) % 4 < 2:
                put(g, x + (y + step) % 3 - 1, y, '3')
    g = ink(g)
    puffs = ((9, 3), (10, 1), (20, 2), (19, 0)) if step == 0 else ((8, 2), (10, 0), (21, 3), (20, 1))
    for x, y in puffs:
        put(g, x, y, '4'); put(g, x + 1, y, '5')
    return g


def salve_shelf():
    """16x32 on the wall's row: three shelves of one jar over and over, each with the smallest of labels."""
    g = grid(16, 32)
    rect(g, 1, 3, 14, 29, 'u'); rect(g, 1, 3, 14, 4, 'n'); rect(g, 1, 3, 14, 3, 'S')
    rect(g, 1, 5, 1, 29, 'n'); rect(g, 14, 5, 14, 29, 'U')
    for k, y in enumerate((6, 14, 22)):
        for i, x in enumerate((2, 6, 10)):
            c, d = (('d', 'A'), ('q', 'N'))[(i + k) % 2]               # salve, or perch
            rows_at(g, x, y, [t.replace('c', c).replace('d', d) for t in ('.nn.', 'cccd', 'cWWd', 'cccd', 'cddd')])
        rect(g, 2, y + 5, 13, y + 5, 'S'); rect(g, 2, y + 6, 13, y + 6, 'U')
    return ink(g)


def floor_hatch():
    """Cut from the floor itself: its own boards go on across it. A thin gap all round, two hinges let into the
    wood, a ring lying flat in its hollow."""
    g = grid(16, 16)
    for y in range(16):
        for x in range(16):
            put(g, x, y, 'X' if y % 4 == 3 else 'Z')
    for i in range(1, 15):                                             # the gap
        put(g, i, 1, 'U'); put(g, i, 14, 'U'); put(g, 1, i, 'U'); put(g, 14, i, 'U')
    for i in range(2, 14):                                             # the light on its near edges
        put(g, i, 2, 'E')
    for x in (4, 10):
        rect(g, x, 1, x + 1, 4, '3'); put(g, x, 2, '4')                # the hinges
    rows_at(g, 5, 8, ['.UUUU.', 'U4444U', 'U4zz3U', 'U4zz3U', '.U33U.'])
    return g


def knotted_line():
    """16x24: a rail with two pegs, the line looped over them, thirty knots in it."""
    g = grid(16, 24)
    rect(g, 1, 3, 14, 4, 'n'); rect(g, 1, 3, 14, 3, 'S')
    knots = 0
    for x, deep in ((2, 18), (5, 14), (8, 19), (11, 15), (13, 17)):    # five hanks, six knots each
        for y in range(5, deep + 1):
            put(g, x, y, 'E')
        for k in range(6):
            y = 6 + round(k * (deep - 6) / 5)
            put(g, x, y, 'y'); put(g, x + 1, y, 'X'); knots += 1
    assert knots == 30
    return ink(g)


def eel_trap_cat():
    """16x24: a wicker bottle lying on its side, open towards us, a ginger cat rolled up in its mouth."""
    g = grid(16, 24)
    for y in range(7, 23):
        for x in range(1, 15):
            r = ((x - 7.5) / 7) ** 2 + ((y - 14.8) / 8) ** 2
            if r <= 1:
                hoop = r > .72
                put(g, x, y, ('Y' if (x + y) % 3 else 'y') if hoop else 'u')
    rows_at(g, 3, 12, [
        'O...O....',
        'OO.OOOOq.',
        'OOOOOOqOO',
        'mmOmmOOqO',
        'OO6OOOqOO',
        'WWmWWOOOq',
        'NWWWOOOOO',
        'NNNNOOWWO',
        '.NNNNNNN.'])
    return ink(g)


def helmet_shelf():
    """16x32 on the wall's row: two shelves, two helmets on each, one with a paper in it."""
    g = grid(16, 32)
    rect(g, 1, 4, 14, 25, 'u'); rect(g, 1, 4, 14, 4, 'n')
    helmet = ['..44..', '.4543.', '454433', '444333', '3mmmm2', '3m.m2.']
    for y in (6, 17):
        for x in (1, 9):
            rows_at(g, x, y, helmet)
        rect(g, 1, y + 6, 14, y + 6, 'S'); rect(g, 1, y + 7, 14, y + 7, 'U')
    rows_at(g, 11, 20, ['WWW', 'W4W', 'WWW'])
    return ink(g)


def forge_mouth(step=0, low=False):
    """32x48 on the wall's row, up to the ceiling: sooty stone, a wide arch, coals heaped under the hood."""
    g = grid(32, 48)
    for y in range(0, 47):
        for x in range(3 if y < 18 else 0, 29 if y < 18 else 32):
            row = y // 5
            seam = y % 5 == 4 or (x + row * 5) % 10 == 0
            put(g, x, y, '1' if seam else '3' if (x * 3 + row * 7) % 5 == 0 else '2')
    rect(g, 0, 18, 31, 19, '4'); rect(g, 0, 20, 31, 20, '1')           # the hood's ledge
    for y in range(24, 44):
        for x in range(4, 28):
            if y > 29 or ((x - 15.5) / 12) ** 2 + ((y - 30) / 6.5) ** 2 <= 1:
                put(g, x, y, 'K')
    for x in range(5, 27):
        top = 38 - round(3 * (1 - ((x - 15.5) / 11) ** 2))
        for y in range(top, 44):
            hot = int(speck(x // 2 + step * 31, y // 2, 5) * 6)
            if low:
                put(g, x, y, 'R' if hot == 0 else 'r' if hot < 3 else '1')
            else:
                put(g, x, y, 'L' if hot == 0 else 'O' if hot < 3 else 'o' if y < 41 else 'R')
        if not low:
            for y in range(top - 1 - (x * 5 + step * 4) % 5, top):
                put(g, x, y, 'O' if y > top - 3 else 'o')
    rect(g, 2, 44, 29, 45, '4'); rect(g, 2, 46, 29, 46, '2')
    for y in range(48):                                                # its edges
        for x in ((2, 29) if y < 18 else ()):
            put(g, x, y, 'm')
    rect(g, 0, 47, 31, 47, 'm')
    for y in range(18, 47):
        g[y][0] = 'm'; g[y][31] = 'm'
    return g


def boat_models():
    """48x24: one long shelf, five small boats on it, the two oldest with their sails."""
    g = grid(48, 24)
    rect(g, 1, 17, 46, 17, 'S'); rect(g, 1, 18, 46, 19, 'U')
    for x in (6, 40):
        rect(g, x, 20, x + 1, 21, 'U')
    hull = ['abbbbbbba', '.bbbbbbb.', '..ccccc..']
    for x, a, b, c, sail in ((2, 'S', 'N', 'M', 'W'), (12, 'S', 'V', 'Q', 'L'), (21, 'S', 'n', 'U', None), (30, 'S', 'G', 'g', None), (38, 'S', 'R', 'r', None)):
        w = [t.replace('a', a).replace('b', b).replace('c', c) for t in hull]
        if sail is None:
            w = [t[1:] for t in w] if x == 38 else w
            rows_at(g, x + 4, 11, ['n', 'n', 'n'])
        else:
            for r in range(9):                                         # a tall sail, patched and yellowed
                rect(g, x + 4 - r // 2, 4 + r, x + 3, 4 + r, sail); put(g, x + 4, 4 + r, 'n')
                rect(g, x + 5, 4 + r, x + 5 + r // 3, 4 + r, 'w' if sail == 'W' else 'Y')
        rows_at(g, x, 14, w)
    return ink(g)


def shell(cx, top, bottom, half, x, y):
    """Whether (x, y) is inside a boat seen from above, its bow at the top; and how far across, -1 to 1."""
    t = (y - top) / (bottom - top)
    w = half * min(1, (max(t, 0) * 2.6) ** .6) * (1 if t < .8 else 1 - (t - .8) * 1.1)
    return 0 <= t <= 1 and abs(x - cx) <= w, (x - cx) / max(w, .1)


def hull():
    """48x56, three cells by three: the boat keel up on two trestles, planks black with tar and wet with light."""
    g = grid(48, 56)
    for y in (18, 42):                                                 # the trestles under it
        rect(g, 1, y, 46, y + 2, 'n'); rect(g, 1, y, 46, y, 'S'); rect(g, 1, y + 2, 46, y + 2, 'U')
        for x in (2, 43):
            rect(g, x, y + 3, x + 2, y + 9, 'U'); rect(g, x + 2, y + 3, x + 2, y + 9, 'u')
    for y in range(56):
        for x in range(48):
            on, u = shell(23.5, 2, 52, 17, x, y)
            if on:
                strake = int((u + 1) * 4.5)
                edge = (u + 1) * 4.5 % 1 < .16
                put(g, x, y, 'K' if edge else 'l' if strake == 2 and (y // 3) % 4 != 1 else '2' if strake in (1, 3) else '1')
            elif shell(23.5, 2, 55, 17, x, y - 2)[0] and y > 30:
                put(g, x, y, 'K')
    rect(g, 23, 3, 24, 51, 'n'); rect(g, 24, 3, 24, 51, 'U'); rect(g, 23, 3, 23, 51, 'S')      # the keel
    g = ink(g)
    rows_at(g, 27, 33, ['.4.4.4.', '.4.4.4.', '.44444.4', '..444444', '..44444.', '...444..'])  # the hand
    rows_at(g, 9, 22, ['mmmmmmmmmmmm', 'mWWWWWWWWWWm', 'mWRRWRWRRRWm', 'mWWWWWWWWWWm', 'mWRRRRWRRWWm', 'mWWWWWWWWW5m', 'mmmmmmmmmmmm'])
    return g


def keep_barge():
    """48x56, three cells by three: the barge the right way up, scrubbed boards, three thwarts, blue sides and a heron."""
    g = grid(48, 56)
    for y in range(56):
        for x in range(48):
            on, u = shell(23.5, 1, 47, 21, x, y)
            if on:
                a = abs(u)
                put(g, x, y, 'c' if a > .93 else 'S' if a > .84 else 'U' if a > .77 else 'Z' if (x // 4) % 2 else 'E')
                if a <= .77 and x % 4 == 0:
                    put(g, x, y, 'X')
            elif shell(23.5, 1, 47, 21, x, y - 6)[0]:
                put(g, x, y, 'B')
    for y in (14, 25, 36):                                             # the thwarts
        for x in range(48):
            if abs(shell(23.5, 1, 47, 21, x, y)[1]) <= .8:
                put(g, x, y, 'S'); put(g, x, y + 1, 'n'); put(g, x, y + 2, 'n'); put(g, x, y + 3, 'U')
    rows_at(g, 18, 46, ['....WW....', '...W.WY...', '...W......', '..WWWW....', '...WWWW...', '....n.....'][:6])
    for y in range(8, 44):                                             # a long oar laid along it
        put(g, 32, y, 'n'); put(g, 33, y, 'U')
    for y in range(6, 14):
        rect(g, 31, y, 34, y, 'W')
    return ink(g)


def lamb_box():
    """16x24: the wood box, two logs pushed aside, a lamb asleep on a blanket with a corner gone."""
    g = grid(16, 24)
    box(g, 1, 14, 9, 7, 6)
    rect(g, 2, 9, 13, 14, 'K')
    rows_at(g, 2, 7, [
        '.....WWWW5..',
        '....WWWWWWW5',
        'X.XXWWWW5WWW',
        'zSSSzWWWWW5W',
        '.SkkSW5WWWW5',
        '.SSSSWWWW5W5',
        '..MSW5555555',
        'RRRRoRRRRooR'])
    rect(g, 1, 15, 14, 15, 'S')
    rows_at(g, 2, 15, ['RoRR', 'RRR', 'rR', 'r'])                    # the blanket over the edge, bitten
    return ink(g)


def muddy_boots():
    """16x16: two boots on a rush mat, seen from behind, toes down to the door, mud round them."""
    g = grid(16, 16)
    rect(g, 1, 4, 14, 14, 'e')
    for y in range(4, 15, 2):
        rect(g, 1, y, 14, y, 'X')
    g = ink(g)
    for x in (2, 8):
        rows_at(g, x, 1, ['.mmmm.', 'mKKKKm', 'mnnnUm', 'mnUUUm', 'mnUUUm', 'mnUUUm', 'mnUUum', 'mXUUum', 'mXXuzm', 'mzXXzm', 'mzzzzm', '.mmmm.'])
    for x, y in ((3, 13), (7, 14), (12, 13), (14, 11)):
        put(g, x, y, 'z')
    return g


def hook_cushion():
    """16x16: a cushion thrown on the floor, the red of the rug by the door: aslant, a tassel at each corner."""
    g = grid(16, 16)
    a = math.radians(27)
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, (y - 7.5) / .85
            u, v = dx * math.cos(a) + dy * math.sin(a), dy * math.cos(a) - dx * math.sin(a)
            big, small = max(abs(u), abs(v)), min(abs(u), abs(v))
            if big <= 5.4 - .8 * (1 - (small / 5.4) ** 2):
                put(g, x, y, 'Y' if small > 4.3 else 'o' if v < -3.2 else 'r' if v > 3 or (abs(u - v) < .7 and u > -1.5) else 'R')
    return ink(g)


def woodpile_low():
    """16x19: two rows of logs between two stakes, no wider than its cell: beside a wall it stays off the wall."""
    g = grid(16, 19)
    rect(g, 2, 3, 13, 17, 'u')
    for x in (2, 8):                                                   # the logs' bark, seen from above
        rect(g, x, 3, x + 4, 4, 'U'); rect(g, x + 1, 3, x + 3, 3, 'n')
    for x, y in ((2, 6), (8, 6), (3, 12), (9, 12)):                    # their ends, round, ring in ring
        rows_at(g, x, y, ['.EEE.', 'EXXXE', 'EXEEZ', 'EXXXZ', '.ZZZ.'])
    rect(g, 1, 1, 1, 17, 'n'); rect(g, 14, 1, 14, 17, 'U'); put(g, 1, 1, 'S'); put(g, 14, 1, 'n')
    return ink(g)


def nightstand_small():
    """16x16: the smallest of bedside tables, one drawer, flat on the floor, a candle on it."""
    g = grid(16, 16)
    rect(g, 2, 5, 10, 8, 'n'); rect(g, 2, 9, 10, 9, 'S'); rect(g, 2, 10, 10, 14, 'U'); rect(g, 10, 10, 10, 14, 'u')
    rect(g, 3, 12, 9, 12, 'u'); put(g, 6, 11, 'Y')
    g = ink(g)
    rows_at(g, 5, 1, ['.O.', '.L.', '.W.', '.W.', '.W.', 'yYy'])
    return g


def rag_rug():
    """48x32, three cells by two: a woven rug, the red of the bed, two pale lines and a fringe at each end."""
    g = grid(48, 32)
    for x in range(4, 44):
        for y in range(4, 28):
            a = min(x - 4, 43 - x)                                     # from either end
            c = 'E' if a in (3, 7) else 'r' if a in (4, 5, 6) else 'R'
            if a > 9 and abs((x - 4) % 10 - 4.5) + abs((y - 4) % 12 - 5.5) < 3:
                c = 'r'
            put(g, x, y, c)
        put(g, x, 4, 'r'); put(g, x, 27, 'r')
    for y in range(4, 28):
        put(g, 4, y, 'r'); put(g, 43, y, 'r')
        if y % 2:
            put(g, 2, y, 'w'); put(g, 3, y, 'W'); put(g, 44, y, 'W'); put(g, 45, y, 'w')
    for y in range(16, 32):                                            # its last piece has a chair on it: the boards show round it
        for x in range(32, 48):
            if g[y][x] == '.':
                put(g, x, y, 'X' if y % 4 == 3 else 'Z')
    return g


def chairs_in(name):
    """The chairs of rooms.py pushed in: a part of the seat is under the desk, and is not drawn."""
    from rooms import chair_side
    side = chair_side(name[-1]) if name[-1] in 'lr' else None
    if side is None:                                                   # seen from the front, its desk below it
        g = grid(16, 16)
        rows_at(g, 0, 5, CHAIR[:11])
        return g
    g = grid(32, 16)                                                   # eight pixels nearer than its cell
    for y in range(16):
        for x in range(16):
            if side[y][x] != '.':
                put(g, x + (16 if name[-1] == 'r' else 0), y, side[y][x])
        for x in (range(27, 32) if name[-1] == 'r' else range(0, 5)):
            g[y][x] = '.'
    return g


def chair_mid():
    """16x24: the chair of rooms.py facing left, nine pixels up from its cell, so that its middle is the middle of a
    table two cells deep whose near half is on the same row."""
    from rooms import chair_side
    g, side = grid(16, 24), chair_side('l')
    for y in range(1, 16):
        for x in range(16):
            put(g, x, y - 1, side[y][x])
    return g


def ash(g, heaps):
    """Swept into low heaps, (cx, cy, rx, ry) each: pale on top, thinning out at the rim."""
    for cx, cy, rx, ry in heaps:
        for y in range(cy - ry - 1, cy + ry + 2):
            for x in range(cx - rx - 1, cx + rx + 2):
                r = ((x - cx) / (rx + .5)) ** 2 + ((y - cy) / (ry + .5)) ** 2
                if r <= 1:
                    put(g, x, y, '5' if r < .45 and y <= cy else '4')


def entry_floor():
    """112x16, seven cells: the row inside the door paved from wall to wall, a board along its edge."""
    g = grid(112, 16)
    rect(g, 0, 0, 111, 15, '1')
    rect(g, 0, 0, 111, 1, 'n'); rect(g, 0, 0, 111, 0, 'S'); rect(g, 0, 2, 111, 2, 'U')
    for x0, y, h, ws in ((0, 3, 6, (14, 12, 17, 13, 15, 12, 16, 13)), (0, 10, 5, (9, 15, 13, 16, 12, 15, 14, 18))):
        x = x0
        for w in ws:
            e = min(x + w - 2, 111)
            rect(g, x, y, e, y + h - 1, '3'); rect(g, x, y, e, y, '4'); rect(g, e, y + 1, e, y + h - 1, '2')
            x += w
    ash(g, ((9, 6, 6, 2), (23, 5, 5, 1)))
    for x, y in ((8, 6), (24, 5), (33, 7)):
        put(g, x, y, 'K'); put(g, x + 1, y, '1')
    return g


def smoke_tools():
    """16x24: beside the smoker, split kindling stood on end behind a basket of perch."""
    g = grid(16, 24)
    for i, x in enumerate((2, 4, 6, 8, 10, 12)):
        top = (5, 3, 6, 4, 6, 4)[i]
        rect(g, x, top, x + 1, 13, 'nSnSnn'[i]); rect(g, x + 1, top + 1, x + 1, 13, 'U'); put(g, x, top, 'E'); put(g, x + 1, top, 'E')
    for y in range(13, 23):
        for x in range(2, 14):
            put(g, x, y, 'E' if y == 13 else 'Y' if (x // 2 + y // 2) % 2 else 'y')
    g = ink(g)
    rows_at(g, 2, 10, ['............', '.mmmmm..mm..', 'm55555mm44m.', 'mm5544444m..', 'm44444mm44m.', '.mmmmm..mm..'])
    return g


CHAIR = [
    '....mmmmmmmm....', '...mSSSSSSSUm...', '...mnUUUUUUUm...', '...mn..nU..Um...', '...mn..nU..Um...', '...mn..nU..Um...',
    '...mnnnnnnnUm...', '..mUnnnnnnnnUm..', '..mnSSSSSSSSUm..', '..mnSSSSSSSnUm..', '..mUUUUUUUUUUm..']


def sprites():
    out = []

    def one(name, w, h, frames, note):
        out.append((OUT, sprite_text(name, w, h, frames, note)))
    one('princess_list', 16, 24, [('base', princess_list())], 'Things to tell the princess.')
    one('boat_cradle', 16, 24, [('base', boat_cradle())], 'A cradle built like a boat.')
    one('hook_cushion', 16, 16, [('base', hook_cushion())], 'The cushion under the hooks.')
    one('woodpile_low', 16, 19, [('base', woodpile_low())], 'Logs between two stakes, no wider than a cell.')
    one('chair_in_r', 32, 16, [('base', chairs_in('r'))], 'A chair pushed in under a desk on its right.')
    one('chair_in_l', 32, 16, [('base', chairs_in('l'))], 'The same, the desk on its left.')
    one('chair_in_down', 16, 16, [('base', chairs_in('down'))], 'The same, the desk in front of it.')
    one('chair_mid_l', 16, 24, [('base', chair_mid())], 'A chair half way along a table two cells deep, on its right.')
    one('smoke_tools', 16, 24, [('base', smoke_tools())], 'Kindling, and a basket of perch.')
    one('nightstand_small', 16, 16, [('base', nightstand_small())], 'The smallest of bedside tables.')

    def cut(names, frames, note):
        parts = [cells(g, names) for _, g in frames]
        for i, (name, g) in enumerate(parts[0]):
            one(name, 16, len(g), [(f, p[i][1]) for (f, _), p in zip(frames, parts)], note)
    cut([('name_hooks_l', 'name_hooks_m', 'name_hooks_r')], [('base', name_hooks())], 'Four hooks, four names.')
    cut([tuple(f'big_net_n{i}' for i in range(4)), tuple(f'big_net_s{i}' for i in range(4))], [('base', big_net())],
        'A net stretched out to be mended.')
    cut([('fishing_rods_l', 'fishing_rods_r')], [('base', fishing_rods())], 'Fishing rods in their box.')
    cut([('reed_bench_nw', 'reed_bench_ne'), ('reed_bench_sw', 'reed_bench_se')], [('base', reed_bench())], 'Reeds in bundles.')
    cut([('pipe_rack_l', 'pipe_rack_r')], [('base', pipe_rack())], 'Eleven pipes.')
    cut([('reed_tools_l', 'reed_tools_r')], [('base', reed_tools())], 'What cuts the reeds.')
    cut([('fish_smoker_l', 'fish_smoker_r')], [('f0', fish_smoker(0)), ('f1', fish_smoker(1))], 'Fish hanging in the smoke.')
    for name, h, draw, note in (('salve_shelf', 32, salve_shelf, 'Salve and perch, the same jar.'), ('floor_hatch', 16, floor_hatch, 'A hatch in the floor.'),
                                ('knotted_line', 24, knotted_line, 'Thirty knots.'), ('eel_trap_cat', 24, eel_trap_cat, 'An eel trap. It has caught a cat.'),
                                ('helmet_shelf', 32, helmet_shelf, "The guard's helmets."), ('lamb_box', 24, lamb_box, 'A lamb in the wood box.'),
                                ('muddy_boots', 16, muddy_boots, 'Boots, toes to the door.')):
        one(name, 16, h, [('base', draw())], note)
    cut([tuple(f'rag_rug_{r}{c}' for c in 'wce') for r in 'ns'], [('base', rag_rug())], 'A rag rug.')
    cut([tuple(f'entry_floor_{i}' for i in range(7))], [('base', entry_floor())], 'The paved row inside the door.')
    cut([('forge_mouth_l', 'forge_mouth_r')], [('f0', forge_mouth(0)), ('f1', forge_mouth(1))], 'A wide forge.')
    cut([('forge_mouth_low_l', 'forge_mouth_low_r')], [('base', forge_mouth(0, True))], 'The same at night, its embers.')
    cut([('boat_models_l', 'boat_models_m', 'boat_models_r')], [('base', boat_models())], 'A small boat for every big one.')
    for name, draw, note in (('hull', hull, 'A hull on trestles, the tar fresh.'), ('keep_barge', keep_barge, 'The barge of the keep.')):
        cut([tuple(f'{name}_{r}{c}' for c in 'wce') for r in 'nms'], [('base', draw())], note)
    return out
