"""Desks, and one low shelf, that somebody has already looked through: each is its drawing as it was, on the
same cells and with the same foot, with most of what was on it gone. Nothing is added: what opens
stands open on the dark inside, what does not is left nearly bare.

  desk_touched                      the diary alone: no candle, no map
  lh_desk_touched                   the candle alone, two rolls left in the pigeonholes
  lh_desk_dusty_touched             the same, and no dust
  desk_teacher_touched_{l,r}        the register alone, no inkwell and no chalk
  desk_study_touched_{l,r}          the drawers out, dark and empty; the lamp and the inkwell stay
  lost_shelf_touched_{l,r}          the blue glove, and the basket under it

Standard library only."""
import interior
import lakehomes
import saltmere
import school
import study
from common import sprite_text
from furnish import cells
from rooms import put, rect

OUT = 'assets/sprites/tiles/touched_desks.sprite'

def bare(g, y=0):
    """A desk whose top begins at row y, with only its candle on it."""
    g = [list(r) for r in g]
    rect(g, 1, y + 5, 13, y + 8, 'n')
    return g


def diary():
    """Dozzo's desk: the book open on it, and nothing else."""
    g = [list(r) for r in interior.DESK]
    g[1][11] = '.'; rect(g, 10, 2, 13, 2, 'm'); rect(g, 10, 3, 12, 3, 'S')
    rect(g, 9, 4, 13, 8, 'n')
    return g


def hutch(dusty):
    g = bare(saltmere.desk_hutch(dusty), 8)
    rect(g, 1, 1, 14, 1, 'n')
    for y in (3, 4, 5, 7, 8, 9):                                      # the pigeonholes, two of six with a roll left
        for x in range(2, 14):
            if g[y][x] in 'wx' and not (y < 6 and x < 5 or y > 6 and 11 <= x):
                g[y][x] = 'u'
    return g


def teacher():
    g = school.teacher()
    rect(g, 18, 6, 28, 10, 'n')
    return g


def drawers():
    g = study.desk_study()
    rect(g, 2, 7, 17, 11, 'U')                                        # the letters gone
    for x in (3, 20):                                                 # the top drawers right out: their dark, then the front, nearer
        rect(g, x, 14, x + 7, 17, 'K')
        rect(g, x - 1, 18, x + 8, 21, 'n'); rect(g, x - 1, 18, x + 8, 18, 'S')
        rect(g, x + 8, 19, x + 8, 21, 'U'); rect(g, x - 1, 22, x + 8, 22, 'K')
        put(g, x + 3, 20, 'Y'); put(g, x + 4, 20, 'L')
    return g


def lost():
    g = lakehomes.lost_shelf()
    for y in range(24):
        for x in range(20):
            if y < 8:
                g[y][x] = '.'
            elif y < 13:
                g[y][x] = 'm' if y == 8 and x else '.' if y == 8 else 'm' if x == 0 else 'n'
    for y in range(1, 9):                                             # the umbrella's east side, over the glove's cell
        for x in range(20, 23):
            if g[y][x] in 'Ggm' and not any(g[b][a] in 'cBbW5' for a in range(x - 1, x + 2) for b in range(y - 1, y + 2)):
                g[y][x] = 'm' if y == 8 else '.'
            elif g[y][x] in 'Gg':
                g[y][x] = 'm'
    rect(g, 18, 18, 26, 21, 'u')                                      # the smaller things of the east bay
    return g


def sprites():
    out = [('desk_touched', diary(), 'The writing desk with only the diary on it.'),
           ('lh_desk_touched', hutch(False), 'The desk with pigeonholes, nearly bare.'),
           ('lh_desk_dusty_touched', hutch(True), "The grandfather's desk, nearly bare and no longer dusty.")]
    for g, name, note in ((teacher(), 'desk_teacher', "The teacher's desk, only the register on it."),
                          (drawers(), 'desk_study', 'The study desk, its drawers out and empty.'),
                          (lost(), 'lost_shelf', 'What nobody took of the things left behind in a boat.')):
        out += [(n, c, note) for n, c in cells(g, [(name + '_touched_l', name + '_touched_r')])]
    return [(OUT, sprite_text(n, len(g[0]), len(g), [('base', g)], note)) for n, g, note in out]
