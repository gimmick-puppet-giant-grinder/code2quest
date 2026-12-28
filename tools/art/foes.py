"""Common foes drawn from code at 32x32 like the other monsters: nessalt and shellvoid of the shell
grotto, crabboot of the shore, snorehay and toadbrella of Thornwick's fields. Each has idle_0, idle_1
(a one-pixel breath) and act, snorehay also sleep; they keep their top two rows empty, and are written
whole into assets/sprites/monsters/foes.sprite."""
from common import sprite_text
from monsters import fit_top, three
from rare import put, stamp, taper
from shapes import layered

WHOLE_FILES = True
FOES = 'assets/sprites/monsters/foes.sprite'
W = H = 32


def dab(g, x, y, k, ok='.K'):
    """Colour a pixel of the figure, never the empty ground nor the ink."""
    x, y = int(round(x)), int(round(y))
    if 0 <= y < H and 0 <= x < W and g[y][x] not in ok:
        g[y][x] = k


# ---------- Nessalt: a little heap of salt in the shape of a person, with no face ----------
SALT = ['3', '4', '5', 'W']


CUBE = ['.KKK.', 'KWWWK', 'K554K', 'K554K', '.KKK.']     # salt grows in cubes


def nessalt(dy, act):
    """One mass, with no ink between the limbs: the shape of a person poured out of salt."""
    def figure(c):
        c.poly([(2.5, 30), (6, 27.5), (9.5, 25), (12, 20), (20, 20), (22.5, 25), (26.5, 28), (29.5, 30)], SALT, bias=.1)
        c.poly([(9, 17 + dy), (12, 14 + dy), (20, 14 + dy), (23, 17 + dy), (22, 24), (10, 24)], SALT, bias=.1)
        if act:                                    # both arms thrown up, crumbling at the ends
            taper(c, [(11, 17), (6.5, 15), (4, 9.5)], 4.4, SALT, 3)
            taper(c, [(21, 17), (25.5, 15), (28, 9.5)], 4.4, SALT, 3)
        else:                                      # hanging, already running into the heap
            taper(c, [(10.5, 17 + dy), (7.5, 21 + dy), (6, 27)], 4, SALT, 4)
            taper(c, [(21.5, 17 + dy), (24.5, 21 + dy), (26, 27)], 4, SALT, 4)
        c.ellipse(16, 9.5 + dy, 4.6, 5.2, SALT, bias=.1)
        c.poly([(13.5, 13 + dy), (18.5, 13 + dy), (19, 16 + dy), (13, 16 + dy)], SALT, bias=-.1)

    c = layered(W, H, [figure])
    g = c.g
    for x in range(13, 20):                        # the shadow of the chin, and of the arms on the sides
        dab(g, x, 14 + dy, '3')
    darker = {'W': '5', '5': '4', '4': '3'}
    for y in range(3, 30):                         # the grain of the salt, still while it breathes
        for x in range(W):
            yy = y + (dy if y < 24 else 0)
            if (x * 7 + y * 13 + x * y * 3) % 11 < 2 and g[yy][x] in darker:
                g[yy][x] = darker[g[yy][x]]
    if not act:
        for k in range(6):
            dab(g, 10.5 - k * .15, 18 + k + dy, '3')
            dab(g, 21.5 + k * .15, 18 + k + dy, '2')
    for n, (x, y) in enumerate(((13, 18), (18, 20), (15, 22), (12, 26), (19, 26), (16, 28), (9, 28), (23, 28), (17, 17))):           # the grain
        yy = y + (dy if y < 24 else 0)
        dab(g, x, yy, 'W' if n % 3 == 0 else '4')
        dab(g, x + 1, yy + 1, '3' if n % 2 else '4')
    for x, y in ((20, 13), (8, 25), (18, 26)):
        stamp(g, x, y + (dy if y < 24 else 0), CUBE)
    for x, y in ((1, 30), (30, 30), (4, 28 + dy), (28, 27 + dy)):
        if g[y][x] == '.':
            g[y][x] = '5'
    if act:
        for x, y, k in ((2, 5, 'W'), (5, 5, '5'), (1, 8, '5'), (30, 5, 'W'), (27, 5, '5'), (31, 8, '5'), (4, 3, '4'),
                        (28, 3, '4'), (1, 13, '4'), (31, 13, '4'), (6, 20, '5'), (25, 20, '5'), (3, 24, 'W'),
                        (28, 23, 'W')):
            if g[y][x] == '.':
                put(g, x, y, k)
    return c


# ---------- Shellvoid: a shell that walks on its own; there is nobody inside ----------
SHELL = ['y', 'n', 'S', 'W']


def shellvoid(dy, act):
    up = -1 if act else dy + 1

    def points(c):                                 # it walks on the points of its own lip
        for x, x1, y1 in ((8, 5, 30), (13.5, 12.5, 30.5), (19.5, 20.5, 30.5), (24, 27, 30)):
            taper(c, [(x, 21 + up), (x1, y1)], 5, ['u', 'y', 'n', 'S'], 1.2)

    def knobs(c):                                  # the horns of an old shell, blunt and heavy
        for x, y, x1, y1, ramp in ((26, 17, 30, 15.5, SHELL), (25.5, 21, 29.5, 22, SHELL),
                                   (10, 11, 6.5, 7, ['n', 'S', 'S', 'W']), (5, 15, 1.8, 11, ['n', 'S', 'S', 'W'])):
            taper(c, [(x, y + up), (x1, y1 + up)], 5, ramp, 1.4)

    def tip(c):
        c.poly([(21.5, 7 + up), (26, 3.5 + up), (27.5, 4.5 + up), (26, 10 + up)], SHELL, bias=.1)

    def turn(c):
        c.ellipse(22, 9 + up, 4.6, 3.8, SHELL, bias=.1)

    def crown(c):
        c.ellipse(19, 12.5 + up, 7.8, 5.4, SHELL, bias=.1)

    def whorl(c):
        c.ellipse(15.5, 17.5 + up, 11.7, 8, SHELL, bias=.05)

    def lip(c):
        c.ellipse(12.5, 17.5 + up, 8.2, 6 + (1 if act else 0), ['k', 's', 'S', 'W'], bias=.15)

    c = layered(W, H, [points, knobs, tip, turn, crown, whorl, lip])
    g = c.g
    for y0, x0, x1 in ((8, 19, 26), (11, 16, 27)):       # a dark band along each turn
        for x in range(x0, x1):
            if x % 5 in (0, 1):
                dab(g, x, y0 + up + (1 if x > (x0 + x1) / 2 else 0), 'U' if x > 20 else 'k')
    for k in range(6):                             # growth lines on the last turn
        dab(g, 22.5 + k * .1, 14 + k + up, 'U')
        dab(g, 25 - k * .1, 15 + k + up, 'U')
    ry = 5.2 if act else 4.2
    for y in range(H):                             # the opening: nothing at all
        for x in range(W):
            d = ((x + .5 - 12.5) / 6.2) ** 2 + ((y + .5 - 17.5 - up) / ry) ** 2
            if d <= 1:
                g[y][x] = 'K' if d < .7 else ('p' if y < 17 + up else 'k')
    return c


# ---------- Crabboot ----------
LEATHER = ['u', 'U', 'k', 'n']
CRAB = ['r', 'R', 'o', 'O']


def crabboot(dy, act):
    """A crab that lives in an old boot: stalked eyes and claws out of the shaft, legs under the sole."""
    up = -1 if act else dy

    def legs(c):
        for x, x1 in ((8, 4.5), (12, 10.5), (20, 21), (24, 27.5)):
            taper(c, [(x, 25), (x1, 27.5), (x1 - (1 if x < 16 else -1), 30)], 2.2, CRAB, 1.2)

    def claw_far(c):
        y = 5 if act else 9 + dy
        taper(c, [(23, 12 + up), (27, 12.5 + up), (28, y + 4)], 2.6, CRAB, 2)
        c.ellipse(27.5, y + 1.5, 3.2, 3.6, CRAB, bias=.05)

    def body(c):
        c.ellipse(18.5, 10 + up, 5.6, 4.6, CRAB, bias=.1)

    def stalks(c):
        for x in (16, 21):
            taper(c, [(x, 8 + up), (x - .3, 4.5 + up)], 1.8, CRAB, 1.8)

    def shaft(c):
        c.poly([(12.5, 12 + dy), (25.5, 12 + dy), (24.8, 24), (12.8, 24)], LEATHER, bias=.1)

    def foot(c):
        c.poly([(12.8, 18.5 + dy), (8, 20), (4, 21.5), (2.5, 24.5), (3, 27), (25, 27), (25, 18.5 + dy)],
               LEATHER, bias=.1)

    def sole(c):
        c.poly([(2.5, 26), (25.5, 26), (25.5, 28.5), (2.5, 28.5)], ['K', 'u', 'u', 'U'], bias=0)

    def cuff(c):
        c.poly([(11.5, 11 + dy), (26.5, 11 + dy), (26, 14.5 + dy), (12, 14.5 + dy)], ['U', 'k', 'n', 'S'], bias=.1)

    def claw_near(c):
        x, y = (5.5, 7) if act else (6.5, 12 + dy)
        taper(c, [(13, 12 + up), (9.5, 13 + up), (x + 1, y + 3)], 2.8, CRAB, 2.2)
        c.ellipse(x, y, 4.6, 4.4, CRAB, bias=.1)
    c = layered(W, H, [legs, claw_far, body, stalks, shaft, foot, sole, cuff, claw_near])
    g = c.g
    x, y = (5, 7) if act else (6, 12 + dy)
    for k in range(5 if act else 4):                    # the claw, open upwards
        w = (2 if act else 1) if k < 2 else 0
        for a in range(-w, w + 1):
            put(g, x + 1 + a, y - 5 + k, '.' if k < 1 or abs(a) < w else 'K')
        if not w:
            put(g, x + 1, y - 5 + k, 'K')
    fy = 5 if act else 9 + dy
    for k in range(3):
        put(g, 27, fy - 2 + k, 'K')
    for x in (16, 21):                                   # eyes on their stalks
        stamp(g, x - 2, 3 + up, ['.KKK.', 'KWWWK', 'KWKWK', '.KKK.'])
    for k in range(4):                                 # laces
        yy = 16 + k * 2 + dy * (k < 1)
        for a in (15, 16, 17):
            dab(g, a, yy, 'S' if a != 16 else 'n')
    for a, b in ((21, 18), (22, 18), (23, 18), (21, 19), (23, 19), (21, 20), (22, 20), (23, 20)):
        dab(g, a, b, 'u')   # a patch
    dab(g, 22, 19, 'n')
    for a in range(5, 12):
        dab(g, a, 23 if a > 6 else 24, 'S' if a % 2 else 'k')
    if act:
        for x, y in ((0, 3), (1, 12), (12, 2)):
            put(g, x, y, 'W')
    return c


# ---------- Snorehay ----------
HAY = ['y', 'Y', 'Y', 'L']


def snorehay(dy, act, sleep=False):
    """A haystack tied with a rope, half asleep; asleep for good in `sleep`, a bubble at its nose."""
    def heap(c):
        t = 5 + dy * 1
        c.poly([(16, t), (20.5, t + 2), (24, t + 7), (27, t + 13), (29, 24), (29.5, 29.5),
                (2.5, 29.5), (3, 24), (5, t + 13), (8, t + 7), (11.5, t + 2)], HAY, bias=.15)

    def tufts(c):
        for x, y, a, b in ((16, 6, 13, 2.5), (17, 6, 19, 2.5), (5, 20, 1.5, 18), (27, 20, 30.5, 18),
                           (4, 26, 1, 26), (28, 26, 31, 26)):
            taper(c, [(x, y + dy), (a, b + dy)], 2.4, HAY, 1)

    def arms(c):
        if act:
            taper(c, [(6, 18), (2.5, 12), (4, 6)], 3, HAY, 2)
            taper(c, [(26, 18), (29.5, 12), (28, 6)], 3, HAY, 2)
    c = layered(W, H, [tufts, arms, heap])
    g = c.g
    for y in range(7, 29):                               # straws, in bundles falling down
        for x in range(2, 30):
            k = (x * 5 + (y // 3) * 7) % 11
            yy = y + (dy if y < 20 else 0)
            if k == 0:
                dab(g, x, yy, 'y')
            elif k == 4:
                dab(g, x, yy, 'L')
    for x in range(3, 30):                               # the rope that ties it
        yy = 22 + (1 if 8 < x < 24 else 0)
        dab(g, x, yy, 'n')
        dab(g, x, yy + 1, 'U')
    stamp(g, 20, 21, ['.KK.', 'KnnK', 'KUnK', '.KK.'])
    ey = 13 + dy
    if sleep:                                           # eyes shut, and a bubble at the nose
        for x in (9, 18):
            stamp(g, x, ey + 1, ['K...K', '.KKK.'])
        stamp(g, 14, ey + 4, ['.KK.', 'KrrK', '.KK.'])
        stamp(g, 20, ey + 3, ['.KKKK.', 'KCWCcK', 'KCCCcK', 'KCCccK', '.KKKK.'])
    else:
        for x in (8, 18):
            stamp(g, x, ey - 1, ['KKKKKK', 'KWWWWK', 'KWKKWK', 'KWKKWK', '.KKKK.'] if act else
                  ['KKKKKK', 'KYYYYK', 'KKKKKK', 'KWKKWK', '.KKKK.'])
        if act:
            stamp(g, 12, ey + 4, ['.KKKKKK.', 'KrrrrrrK', 'KrRRRRrK', '.KKKKKK.'])
        else:
            stamp(g, 14, ey + 5, ['K..K', '.KK.'])
    return c


# ---------- Toadbrella ----------
TOAD = ['g', 'G', 'h', 'H']
CAP = ['r', 'R', 'R', 'o']
STEM = ['4', '5', 'W']


def toadbrella(dy, act):
    """A worried toad under a toadstool held like an umbrella; it hits with it in `act`."""
    def back(c):
        c.poly([(4, 24), (9, 20 + dy), (23, 20 + dy), (28, 24), (27, 30), (5, 30)], TOAD, bias=0)

    def body(c): c.ellipse(16, 22.5 + dy, 9.5, 6.8, TOAD, bias=.1)
    def belly(c): c.ellipse(16, 25.5 + dy * .5, 6.2, 4.4, ['Y', 'L', 'L', 'W'], bias=.2)

    def feet(c):
        for s in (-1, 1):
            c.ellipse(16 + s * 8, 29, 4, 1.8, TOAD, bias=.1)

    def eyes(c):
        for s in (-1, 1):
            c.ellipse(16 + s * 5 - (0 if act else 1), 16.5 + dy, 3, 2.8, TOAD, bias=.15)

    def stem(c):
        if act:
            taper(c, [(23, 23), (16, 17), (10, 10)], 2.6, STEM, 2.6)
        else:
            taper(c, [(27, 26 + dy), (26.6, 18 + dy), (25.5, 9 + dy)], 2.6, STEM, 2.6)

    def cap(c):
        if act:
            c.poly([(1, 17), (1, 11), (4, 5.5), (9, 3), (15, 2.5), (18, 4.5)], CAP, bias=.1)
        else:
            c.poly([(3, 11 + dy), (5, 6.5 + dy), (10, 3.2 + dy), (16, 2.2 + dy), (22, 3.2 + dy), (27, 6.5 + dy),
                (29, 11 + dy), (16, 12.5 + dy)], CAP, bias=.15)

    def hand(c):
        if act:
            c.ellipse(22.5, 22.5, 2.4, 2.2, TOAD, bias=.2)
        else:
            c.ellipse(26.5, 23 + dy, 2.6, 2.4, TOAD, bias=.2)
    order = [back, body, belly, feet, eyes, stem, cap, hand]
    c = layered(W, H, order)
    g = c.g
    if act:
        for x, y in ((5, 10), (6, 10), (5, 11), (6, 11), (10, 5), (11, 5), (10, 6), (11, 6), (2, 14), (3, 14), (14, 4)):
            dab(g, x, y, 'W')
    else:
        for x, y, w in ((8, 6, 3), (15, 4, 4), (22, 7, 3), (11, 9, 2), (18, 9, 2), (5, 9, 1), (26, 9, 1)):
            for a in range(w):
                dab(g, x + a, y + dy, 'W')
                if w > 2:
                    dab(g, x + a, y + 1 + dy, 'W' if a < w - 1 else '5')
        for x in range(4, 29):                           # the gills under the brim
            if x % 3 == 0:
                dab(g, x, 11 + dy, '5')
    for s in (-1, 1):                                     # worried eyes, looking up
        x = 16 + s * 5 - (0 if act else 1)
        stamp(g, x - 2, 15 + dy, ['.WW.', 'WKKW', 'WKKW', '.WW.'] if act else ['WKKW', 'WKKW', 'WWWW'])
    if act:
        stamp(g, 12, 21, ['KKKKKKKK', 'KrrrrrrK', '.KKKKKK.'])
    else:
        stamp(g, 12, 22 + dy, ['..KKKK..', 'KK....KK'])     # a mouth turned down
    for x, y in ((9, 22), (8, 25), (22, 20), (11, 20)):
        dab(g, x, y + dy, 'g')
    if not act:
        for x, y in ((1, 16), (30, 18), (2, 24), (30, 27)):
            put(g, x, y, 'C')
            put(g, x, y + 1, 'C')
    return c


FORMS = [
    ('nessalt', nessalt, 'nessalt: a little heap of salt in the shape of a person, with no face.'),
    ('shellvoid', shellvoid, 'shellvoid: a shell that walks on the points of its own lip, empty inside.'),
    ('crabboot', crabboot, 'crabboot: a crab that lives in an old boot.'),
    ('snorehay', snorehay, 'snorehay: a haystack that falls asleep, also in the middle of a fight (sleep).'),
    ('toadbrella', toadbrella, 'toadbrella: a toad with a toadstool for an umbrella.'),
]


def frames(name, draw):
    """The three every foe has; snorehay's sleep is fitted like its idle_0."""
    out = three(draw)
    if name == 'snorehay':
        out.append(fit_top([('idle_0', draw(0, False).g), ('sleep', draw(0, False, sleep=True).g)])[1])
    return out


def sprites():
    text = '# Common foes, drawn by tools/art/foes.py. 32x32, idle_0 idle_1 act, and sleep for snorehay.\n\n'
    return [(FOES, text + '\n'.join(sprite_text(name, W, H, frames(name, draw), note) for name, draw, note in FORMS))]
