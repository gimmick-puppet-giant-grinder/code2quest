"""People at the world's scale: every person (hero, classes, companions, villagers) is a chibi
16 pixels wide and 18 tall with the outline, a little more than a tile, with the head half the
figure and the feet on the tile.

Sprites are 20x22: the body sits in the middle 16 columns and the lower 19 rows; the spare
columns and the rows above the head hold weapons and hats.

A figure is a head template, a body template and a pair of legs, with placeholder letters
(hair, skin, cloth, trousers, boots, belt, hood), then each person maps the placeholders to
palette keys and adds overlays (a hat, a weapon, a pack). The outer outline is drawn last in
`m`, the indigo of the island's outlines, so no person carries a pure black line. Hair (u U n),
skin (k s S) and the player's colour (b B c) keep the hero's recolour keys."""
from common import sprite_text
from heads import STYLES, tidy

W, H = 20, 22
X0, HEAD_Y, BODY_Y = 2, 3, 13
LINE = 'm'

# h H I hair dark/mid/light; k s S skin; r blush; e eye; c C D cloth dark/mid/light;
# p P trousers; f F boots; g G belt; o O x hood or hat dark/mid/light; # inner line.
HEADS = {
    'short': {
        'down': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHSHHSSHHSHHh.',
            '.hHsSeSSSSeSsHh.',
            '.hhsSeSSSSeSshh.',
            '..hsrSSSSSSrsh..',
            '....kssssssk....',
        ],
        'up': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hhHHHHHHHHHHhh.',
            '..hhhHHHHHHhhh..',
            '....hhhhhhhh....',
        ],
        'left': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHIIIHHHHHh..',
            '.hHIIHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hSSHSHHHHHHHHh.',
            '.SSeSSSkHHHHHHh.',
            'SSSeSSskHHHHHHh.',
            '.rSSSskHHHHHHhh.',
            '..kssskhhhhhh...',
        ],
    },
    'long': {
        'down': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHSHHSSHHSHHh.',
            '.hHsSeSSSSeSsHh.',
            '.hHsSeSSSSeSsHh.',
            '.hHhrSSSSSSrhHh.',
            '.hHHhkssssshHHh.',
            '.hHh........hHh.',
            '..hh........hh..',
        ],
        'up': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '..hHHHHHHHHHHh..',
            '...hhhhhhhhhh...',
        ],
        'left': [
            '.....hhhhhh.....',
            '...hhHHHHHHhh...',
            '..hHHIIIHHHHHh..',
            '.hHIIHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hSSHSHHHHHHHHh.',
            '.SSeSSSkHHHHHHh.',
            'SSSeSSskHHHHHHh.',
            '.rSSSskHHHHHHHh.',
            '..kssskhHHHHHh..',
            '.......hHHHHh...',
            '........hhhh....',
        ],
    },
    'bun': {
        'down': [
            '......hHHh......',
            '...hhHHHHHHhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHSSSSSSSSHHh.',
            '.hHsSeSSSSeSsHh.',
            '.hhsSeSSSSeSshh.',
            '..hsrSSSSSSrsh..',
            '....kssssssk....',
        ],
        'up': [
            '.....hHIIh......',
            '...hhhHHHHhhh...',
            '..hHHHIIIIHHHh..',
            '.hHHIIHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hhHHHHHHHHHHhh.',
            '..hhhHHHHHHhhh..',
            '....hhhhhhhh....',
        ],
        'left': [
            '.....hhhhhhhHh..',
            '...hhHHHHHHhIHh.',
            '..hHHIIIHHHHhHh.',
            '.hHIIHHHHHHHHHh.',
            '.hHHHHHHHHHHHHh.',
            '.hSSSSHHHHHHHHh.',
            '.SSeSSSkHHHHHHh.',
            'SSSeSSskHHHHHHh.',
            '.rSSSskHHHHHHhh.',
            '..kssskhhhhhh...',
        ],
    },
    'hood': {
        'down': [
            '......oooo......',
            '....ooOOxxoo....',
            '...oOOxxOOOOo...',
            '..oOxxOOOOOOOo..',
            '.oOxOOOOOOOOOOo.',
            '.oOOohHHHHhoOOo.',
            '.oOosSeSSeSsoOo.',
            '.oOosSeSSeSsoOo.',
            '.oOOorSSSSroOOo.',
            '..oOOoksskoOOo..',
        ],
        'up': [
            '......oooo......',
            '....ooOOxxoo....',
            '...oOOxxOOOOo...',
            '..oOxxOOOOOOOo..',
            '.oOxOOOOOOOOOOo.',
            '.oOOOOOOOOOOOOo.',
            '.oOOOOOOOOOOOOo.',
            '.oOOOOOOOOOOOOo.',
            '.ooOOOOOOOOOOoo.',
            '..ooOOOOOOOOoo..',
        ],
        'left': [
            '......oooo......',
            '....ooOOxxoo....',
            '...oOOxxOOOOo...',
            '..oOxxOOOOOOOo..',
            '.oOxOOOOOOOOOOo.',
            '.ohHHoOOOOOOOOo.',
            '.SeSSoOOOOOOOOo.',
            'SSeSsoOOOOOOOOo.',
            '.rSskoOOOOOOOoo.',
            '..kssoOOOOOOoo..',
        ],
    },
}

HEADS.update(STYLES)
HEADS = {k: {v: tidy(rows, v) for v, rows in views.items()} for k, views in HEADS.items()}

BODIES = {
    'tunic': {
        'down': [
            '...cDDCCCCCCc...',
            '..cD#DCCCCC#Cc..',
            '..cC#CCCCCC#Cc..',
            '..ss#gGgggg#ss..',
            '....cCCCCCCc....',
        ],
        'up': [
            '...cDDCCCCCCc...',
            '..cD#DCCCCC#Cc..',
            '..cC#CCCCCC#Cc..',
            '..ss#gggggg#ss..',
            '....cCCCCCCc....',
        ],
        'left': [
            '.....cDDCCc.....',
            '.....cD#CCc.....',
            '.....cD#CCc.....',
            '.....gs#Ggg.....',
            '.....cCCCCc.....',
        ],
    },
    'robe': {
        'down': [
            '...cDDCCCCCCc...',
            '..cD#DCCCCC#Cc..',
            '..cC#CCCCCC#Cc..',
            '..ss#gGgggg#ss..',
            '...cDCCCCCCCc...',
        ],
        'up': [
            '...cDDCCCCCCc...',
            '..cD#DCCCCC#Cc..',
            '..cC#CCCCCC#Cc..',
            '..ss#gggggg#ss..',
            '...cDCCCCCCCc...',
        ],
        'left': [
            '.....cDDCCc.....',
            '.....cD#CCc.....',
            '.....cD#CCc.....',
            '.....gs#Ggg.....',
            '....cDCCCCc.....',
        ],
    },
}
BODIES['bare'] = {v: [r.replace('D#D', 's#S').replace('cD#', 'sS#').replace('#Cc', '#Ss').replace('C#C', 'C#S')
                      for r in rows] for v, rows in BODIES['tunic'].items()}
BODIES['bare']['left'] = ['.....cDDCCc.....', '.....cS#CCc.....', '.....cS#CCc.....', '.....gs#Ggg.....',
                          '.....cCCCCc.....']

# Legs: three rows under the body, per walk step (0 standing, 1 and 3 the two feet). From the side both
# strides are as wide: in 3 the far leg is in front, in the dark key, and the near one behind, lit.
LEGS = {
    'tunic': {
        ('down', 0): ['.....pP..Pp.....', '.....pP..Pp.....', '....fFF..FFf....'],
        ('down', 1): ['.....pP..Pp.....', '....fFF..Pp.....', '.........FFf....'],
        ('up', 0): ['.....pP..Pp.....', '.....pP..Pp.....', '....fFF..FFf....'],
        ('up', 1): ['.....pP..Pp.....', '.....pP..FFf....', '....fFF.........'],
        ('left', 0): ['......pPp.......', '......pPp.......', '.....fFFf.......'],
        ('left', 1): ['.....pP.pP......', '....pP...pP.....', '...fFF....fF....'],
        ('left', 3): ['.....pp.PPp.....', '....pp...PPp....', '...fff...fFF....'],
    },
    'robe': {
        ('down', 0): ['...cCCCCCCCCc...', '..cDCCCCCCCCCc..', '....fFF..FFf....'],
        ('down', 1): ['...cCCCCCCCCc...', '..cDCCCCCCCCCc..', '.........FFf....'],
        ('up', 0): ['...cCCCCCCCCc...', '..cDCCCCCCCCCc..', '....fFF..FFf....'],
        ('up', 1): ['...cCCCCCCCCc...', '..cDCCCCCCCCCc..', '....fFF.........'],
        ('left', 0): ['....cDCCCCc.....', '...cDCCCCCCc....', '.....fFFf.......'],
        ('left', 1): ['....cDCCCCCc....', '...cDCCCCCCCc...', '...fFF....fF....'],
        ('left', 3): ['....cCCDCCCc....', '...cCCCDCCCCc...', '...fff...fFF....'],
    },
}
LEGS['bare'] = LEGS['tunic']


def mirror(rows):
    return [r[::-1] for r in rows]


def leg_rows(kind, view, step):
    table = LEGS[kind]
    if (view, step) in table:
        return table[(view, step)]
    if step == 3:
        return mirror(table[(view, 1)])
    return table[(view, 0)]


BASE = {'h': 'u', 'H': 'U', 'I': 'n', 'k': 'k', 's': 's', 'S': 'S', 'r': '6', 'e': LINE, '!': 'F', '#': LINE,
        'c': 'b', 'C': 'B', 'D': 'c', 'p': '2', 'P': '3', 'f': 'u', 'F': 'U', 'g': 'y', 'G': 'Y',
        'o': 'b', 'O': 'B', 'x': 'c'}
VIEWS = ('down', 'up', 'left')


def compose(person, view, step):
    """One frame. Overlays are (z, view, {(x, y): key}, steps): z < 0 behind the body, z >= 0
    in front; keys are literal palette keys; steps limits an overlay to some walk steps. A `small`
    person is two pixels shorter, a `tiny` one a pixel less again: the row of the hands goes.
    'right' is drawn by mirroring 'left'."""
    keys = dict(BASE, **person.get('keys', {}))
    kind = person.get('body', 'tunic')
    head = HEADS[person.get('head', 'short')][view]
    body = BODIES[kind][view]
    legs = leg_rows(kind, view, step)
    dy = 2 if person.get('small') else 0
    if dy:
        body = body[:2] + body[3:]
        legs = legs[1:]
    grid = [['.'] * W for _ in range(H)]

    def stamp(rows, x0, y0):
        for y, r in enumerate(rows):
            for x, c in enumerate(r):
                if c != '.' and 0 <= x0 + x < W and 0 <= y0 + y < H:
                    grid[y0 + y][x0 + x] = keys.get(c, c)

    def put(px):
        for (x, y), c in px.items():
            if 0 <= x < W and 0 <= y + dy < H:
                grid[y + dy][x] = c

    over = [o for o in person.get('over', []) if o[1] == view and (len(o) < 4 or step in o[3])]
    for o in sorted((o for o in over if o[0] < 0), key=lambda o: o[0]):
        put(o[2])
    stamp(body, X0, BODY_Y + dy)
    stamp(legs, X0, BODY_Y + dy + len(body))
    stamp(head, X0, HEAD_Y + dy)
    for o in sorted((o for o in over if o[0] >= 0), key=lambda o: o[0]):
        put(o[2])
    out = [r[:] for r in grid]
    for y in range(H):
        for x in range(W):
            if grid[y][x] == '.' and any(0 <= x + ex < W and 0 <= y + ey < H and grid[y + ey][x + ex] != '.'
                                         for ex, ey in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out[y][x] = LINE
    if person.get('tiny'):
        out = [['.'] * W] + out[:BODY_Y + 4] + out[BODY_Y + 5:]
    return [''.join(r) for r in out]


def breathe(rows):
    """The idle frame: the head and shoulders drop a pixel onto the belt."""
    cut = BODY_Y + 3
    return [rows[0]] + rows[:cut - 1] + rows[cut:]


def frames(person):
    out = {}
    for view in VIEWS:
        for step in (0, 1, 3):
            out[f'{view}_{step}'] = compose(person, view, step)
    for view in VIEWS:
        out[f'{view}_idle_0'] = out[f'{view}_0']
        out[f'{view}_idle_1'] = breathe(out[f'{view}_0'])
    return out


SKIN = set('Sskn')
ZZ = ['WWWW.', '.mWmm', '.W.m.', 'WWWW.', '.mmmm']  # a z with its shadow


def sleep(down, z=True, chin=None):
    """Asleep in bed, for someone standing on a bed_head cell (the north half of the 1x2 bed in
    tools/art/topdown.py): the head from the front view on the pillow with its eyes shut, the
    sheet turned down over the chin as the bed's own, and a z rising above the headboard
    (unless `z` is False). The chin is the first row with skin shadow from row 8 down; a head
    with that shadow at its temples names its own row in `chin`.

    The frame stands on the cell like any person: its columns 2..17 and rows 6..21 are the
    cell. The head keeps to the bed's inside (cell columns 1..14) so its frame shows on both
    sides, and the chin row goes to cell row 13, where the sheet starts. The sheet is the
    bed's rows 13..15 in W and 5 only, keys no one's recolor touches."""
    g = [list(r) for r in down]
    for y in range(H - 1):
        for x in range(1, W - 1):
            if g[y][x] in (LINE, 'F') and g[y + 1][x] == LINE and g[y][x - 1] in SKIN and g[y][x + 1] in SKIN:
                g[y][x] = g[y][x - 1]
    if chin is None:
        chin = next(y for y in range(8, H) if 'k' in ''.join(g[y]))
    top = next(y for y, r in enumerate(g) if ''.join(r).strip('.'))
    for y in range(chin - 3, chin):                         # a shut eye is a short line, not a dot
        eyes = [x for x in range(1, W - 1)
                if g[y][x] == LINE and g[y][x - 1] in SKIN and g[y][x + 1] in SKIN]
        for x in eyes:
            g[y][x + (-1 if x < W // 2 else 1)] = LINE
    rows = [['.'] * W for _ in range(H)]
    shift = 6 + 13 - chin                                   # down's chin row onto cell row 13
    for y in range(top, chin + 1):
        if 0 <= y + shift < H:
            for x in range(3, 17):
                if g[y][x] != '.':
                    rows[y + shift][x] = g[y][x]
    sheet = ["WWWWWWWWWWWW", "WWWWWWWWWWW5", "555555555555"]
    for dy, r in enumerate(sheet):
        for dx, c in enumerate(r):
            rows[19 + dy][4 + dx] = c
    if not z:
        return [''.join(r) for r in rows]
    y0 = max(0, top + shift - 6)
    for dy, r in enumerate(ZZ):
        for dx, c in enumerate(r):
            if c != '.' and y0 + dy < H and rows[y0 + dy][13 + dx] == '.':
                rows[y0 + dy][13 + dx] = c
    return [''.join(r) for r in rows]


def fallen(up):
    """Lying face down on the floor, still: the back view laid flat with the head to the left,
    for the morning after on Saltmere. No face shows."""
    lying = [''.join(r) for r in zip(*up)][::-1]
    top = next(y for y, r in enumerate(lying) if r.strip('.'))
    bottom = max(y for y, r in enumerate(lying) if r.strip('.'))
    left = min(len(r) - len(r.lstrip('.')) for r in lying[top:bottom + 1])
    body = [r[left:left + W].ljust(W, '.') for r in lying[top:bottom + 1]]
    return ['.' * W] * (H - 1 - len(body)) + body + ['.' * W]


# ---- overlay helpers: pixel dicts in sprite coordinates -------------------------------------

# From behind the thief's hood is darker than the cloak, with a light hem where it meets the
# shoulders, so the two greys don't run together.
THIEF_HOOD_UP = [
    '........1111........',
    '......1122ll11......',
    '.....122ll22221.....',
    '....12ll22222221....',
    '...12l22222222221...',
    '...12222222222221...',
    '...12222222222221...',
    '...12222222222221...',
    '...11222222222211...',
    '....134333333331....',
]

# Oswin from behind: his beard shows past his jaw on both sides, and the crown is shaded.
OSWIN_BEARD_UP = {
    (2, 11): 'u', (2, 12): 'u', (3, 12): 'U', (3, 13): 'u',
    (17, 11): 'u', (17, 12): 'u', (16, 12): 'U', (16, 13): 'u',
    (14, 6): 's', (15, 6): 's', (15, 7): 'k', (15, 8): 'k', (14, 7): 's',
}


def rows_at(x0, y0, rows):
    return {(x0 + x, y0 + y): c for y, r in enumerate(rows) for x, c in enumerate(r) if c != '.'}


def line(x0, y0, x1, y1):
    n = max(abs(x1 - x0), abs(y1 - y0)) or 1
    return [(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)) for i in range(n + 1)]


def pole(x, y0, y1, ramp='uU', top=None):
    """A vertical shaft from y0 to y1, two tones down its length, with a head drawn above."""
    px = {(x, y): ramp[0] if (y - y0) % 4 == 3 else ramp[-1] for y in range(y0, y1 + 1)}
    if top:
        px.update(rows_at(x - len(top[0]) // 2, y0 - len(top), top))
    return px


def flip(px):
    return {(W - 1 - x, y): c for (x, y), c in px.items()}


def held(x, y0, y1, ramp='uU', top=None, hand='s'):
    """A staff or spear in the right hand (viewer's left) from the front, the other hand from
    the back, and carried behind the far shoulder from the side."""
    front = pole(x, y0, y1, ramp, top)
    front[(x + 1, 16)] = hand
    return [(1, 'down', front), (1, 'up', flip(front)), (-1, 'left', pole(13, y0, y1, ramp, top))]


def blade(points, keys):
    """Keys along a line of points: the first ones for the hilt, the last one repeated."""
    return {p: keys[min(i, len(keys) - 1)] for i, p in enumerate(points)}


def band(y, x0, x1, key):
    return {(x, y): key for x in range(x0, x1 + 1)}


def merge(*dicts):
    out = {}
    for d in dicts:
        out.update(d)
    return out


# ---- the cast -------------------------------------------------------------------------------

SWORD_BACK = blade(line(18, 4, 2, 20), 'Yrr' + 'Y' + '4545454545454543')


def pack(wood='nU', blanket='bBc', clasp='Y'):
    """A tall pack with a rolled blanket on top: seen past the head from the front, whole from
    the back, behind the shoulders from the side."""
    w, d = wood
    b0, b1, b2 = blanket
    front = merge(rows_at(4, 1, [b0 + b1 * 10 + b2, b0 * 12]), rows_at(3, 3, [d + w * 12 + d] * 12))
    back = merge(rows_at(4, 3, [b0 + b1 * 10 + b2, b0 * 12]),
                 rows_at(4, 5, [d + w * 10 + d] * 2 + [d * 12] + [d + w * 3 + clasp * 2 + w * 5 + d] +
                         [d + w * 10 + d] * 4 + [d * 12]))
    side = merge(rows_at(11, 3, [b1 * 6 + b2, b0 * 7]), rows_at(12, 5, [w * 5 + d] * 11))
    return front, back, side


STEEL = {'c': '2', 'C': '3', 'D': '4'}
# The hero's sprites keep u U n for hair and b B c for the player's colour only: wood and boots
# are wine and bronze, so a hair or tunic choice never recolours them.
HERO = {'f': 'r', 'F': 'y'}
HERO_PACK = pack('Yy', 'bBc', 'L')
NPC_PACK = pack('nU', 'MNq')

CAST = {
    'hero': {
        'head': 'spiky', 'keys': HERO,
        'over': [(1, v, {(9, 2): 'U', (10, 2): 'u'}) for v in VIEWS],
    },
    'hero_warrior': {
        'head': 'buzz', 'keys': dict(HERO, **STEEL),
        'over': [(-1, 'down', SWORD_BACK), (1, 'up', flip(SWORD_BACK)),
                 (-1, 'left', blade(line(16, 3, 12, 20), 'Yrr' + 'Y' + '45454545454543'))]
        + [(1, v, merge(rows_at(9, 13, ['Bc', 'bB', 'bB']), band(17, 6, 13, 'B'))) for v in ('down', 'up')]
        + [(1, 'left', merge(band(17, 7, 12, 'B'), {(8, 13): 'B', (8, 14): 'b'}))],
    },
    'hero_mage': {
        'head': 'hood_long', 'body': 'robe', 'keys': HERO,
        'over': held(2, 5, 20, 'ry', top=['.T.', 'TCT', '.T.']),
    },
    'hero_priest': {
        'head': 'bob', 'body': 'robe', 'keys': dict(HERO, c='4', C='5', D='W', g='Y', G='L'),
        'over': [(1, 'down', merge(band(7, 4, 15, 'Y'), {(9, 7): 'c', (10, 7): 'c'},
                                   rows_at(9, 13, ['Bc', 'Bc', 'BB', '..', 'Bc', 'bB', 'bB']))),
                 (1, 'up', band(7, 4, 15, 'Y')), (1, 'left', band(7, 3, 9, 'Y'))]
        + [(1, 'down', merge(pole(16, 13, 18, 'ry', top=['.3.', '354', '.3.']), {(15, 16): 's'})),
           (1, 'up', merge(pole(3, 13, 18, 'ry', top=['.3.', '354', '.3.']), {(4, 16): 's'})),
           (-1, 'left', pole(13, 12, 18, 'ry', top=['.3.', '354', '.3.']))],
    },
    'hero_thief': {
        'head': 'hood_fringe', 'keys': dict(HERO, o='2', O='l', x='3', c='2', C='l', D='3', g='b', G='B', p='1', P='2'),
        'over': [(1, 'down', merge(rows_at(6, 11, ['BBBBBBBB', '.bBBBBc.']), {(4, 17): '4', (4, 18): '5',
                                                                              (15, 17): '4', (15, 18): '5'})),
                 (1, 'left', merge(rows_at(2, 11, ['BBBBBb', '.bBBb.']), {(8, 17): '4', (8, 18): '5'})),
                 (1, 'up', merge(rows_at(0, 3, THIEF_HOOD_UP), {(4, 17): '4', (15, 17): '4'}))],
    },
    'hero_merchant': {
        'head': 'bandana', 'keys': dict(HERO, o='t', O='T', x='D'),
        'over': [(-1, 'down', HERO_PACK[0]), (1, 'up', HERO_PACK[1]), (-1, 'left', HERO_PACK[2]),
                 (1, 'down', {(13, 17): 'Y', (12, 17): 'y'})],
    },
    'hero_martial_artist': {
        'head': 'topknot', 'body': 'bare', 'keys': dict(HERO, p='x', P='w'),
        'over': [(1, 'down', merge(band(7, 3, 16, 'B'), {(17, 7): 'b', (17, 8): 'B', (18, 9): 'b',
                                                         (4, 16): 'W', (5, 16): 'W', (14, 16): 'W', (15, 16): 'W'})),
                 (1, 'up', merge(band(7, 3, 16, 'B'), {(9, 8): 'b', (10, 8): 'B', (9, 9): 'B', (10, 10): 'b',
                                                       (4, 16): 'W', (5, 16): 'W', (14, 16): 'W', (15, 16): 'W'})),
                 (1, 'left', merge(band(7, 2, 16, 'B'), {(17, 7): 'b', (17, 8): 'B', (18, 9): 'b', (8, 16): 'W'}))],
    },
    'hero_ranger': {
        'head': 'hood_braid', 'keys': dict(HERO, o='i', O='I', x='j'),
        'over': [(-1, 'down', merge(blade([(4, 4), (3, 5), (2, 6)] + [(2, y) for y in range(7, 17)] +
                                          [(3, 17), (4, 18)], 'y'),
                                    {(15, 2): 'q', (16, 2): 'w', (15, 3): 'y', (16, 3): 'r', (16, 4): 'y'})),
                 (1, 'up', merge(rows_at(11, 3, ['qw', 'wq', 'yr', 'yr', 'yr', 'yr', 'yr', 'yr', 'rr']),
                                 blade([(15, 4), (16, 5), (17, 6)] + [(17, y) for y in range(7, 17)] +
                                       [(16, 17), (15, 18)], 'y'))),
                 (-1, 'left', merge(rows_at(13, 1, ['qw', 'wq', 'yr', 'yr', 'yr', 'yr', 'yr', 'yr', 'yr', 'rr'])))],
    },
    'hero_paladin': {
        'head': 'combed', 'keys': dict(HERO, c='3', C='4', D='5'),
        'over': [(2, 'down', rows_at(1, 12, ['bBBBBc', 'BBBYBc', 'BBYLYc', 'BBBYBc', 'bBBBBc', '.bBBc.', '..bc..'])),
                 (1, 'down', merge({(16, 14): 'r', (15, 15): 'Y', (16, 15): 'Y', (17, 15): 'Y'},
                                   {(16, y): '4' for y in range(16, 20)}, rows_at(9, 13, ['Yy', 'bB']),
                                   band(17, 6, 13, 'B'))),
                 (1, 'up', merge(rows_at(13, 12, ['cBBBBb', 'cBBBBB', 'cBBBBB', 'cBBBBB', 'cBBBBb', '.cBBb.', '..cb..']),
                                 band(17, 6, 13, 'B'))),
                 (2, 'left', rows_at(5, 12, ['bBBc', 'BYBc', 'YLYc', 'BYBc', 'bBBc', '.bc.'])),
                 (-1, 'left', merge({(13, 14): 'r', (12, 15): 'Y', (13, 15): 'Y', (14, 15): 'Y'},
                                    {(13, y): '4' for y in range(16, 20)}))],
    },
    # companions
    'oswin': {
        'head': 'bald', 'keys': dict(STEEL, h='u', H='U', I='n', g='R', G='o'),
        'over': [(1, 'down', merge(rows_at(6, 11, ['u....u', 'uUUUUu', '.uUUu.', '..uu..']),
                                   blade(line(5, 13, 14, 17), 'R'))),
                 (1, 'up', merge(blade(line(14, 13, 5, 17), 'R'), OSWIN_BEARD_UP)),
                 (1, 'left', rows_at(2, 11, ['uUUu', '.uUU', '..u.']))],
    },
    'ilka': {
        'head': 'hood_braids', 'small': True,
        'keys': {'o': 'i', 'O': 'I', 'x': 'j', 'h': 'y', 'H': 'Y', 'I': 'L', 'c': 'u', 'C': 'U', 'D': 'n', 'g': 'y', 'G': 'Y'},
        'over': [(1, 'down', {(6, 16): 'Y', (9, 16): 'Y', (12, 16): 'Y', (15, 17): '4'}),
                 (1, 'left', {(9, 16): 'Y', (11, 16): 'Y'})],
    },
    'maelis': {
        'head': 'braid', 'body': 'robe',
        'keys': {'h': 'r', 'H': 'R', 'I': 'o', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'Y', 'G': 'L'},
        'over': [(1, 'down', rows_at(15, 15, ['.u.', 'yOy', 'yLy', '.y.'])),
                 (1, 'up', rows_at(2, 15, ['.u.', 'yOy', 'yLy', '.y.'])),
                 (1, 'left', rows_at(6, 15, ['.u.', 'yOy', 'yLy', '.y.']))],
    },
    'corvin': {
        'head': 'tail', 'body': 'robe',
        'keys': {'h': '1', 'H': '2', 'I': '4', 'c': 'p', 'C': 'P', 'D': 'v'},
        'over': [(1, 'down', {(6, 9): 'm', (7, 9): 'C', (8, 9): 'm', (9, 9): 'm', (10, 9): 'm', (11, 9): 'm',
                              (12, 9): 'C', (13, 9): 'm'}),
                 (1, 'left', {(4, 9): 'm', (5, 9): 'C', (6, 9): 'm', (7, 9): 'm'})],
    },
    # Mira, Nilo's sister: black hair in a high tail, a sleeveless oak-leather jerkin over bare
    # arms, an ember scarf at the neck, and her knife sheathed at the hip with a brass guard.
    'mira': {
        'head': 'tail', 'body': 'bare',
        'keys': {'h': 'K', 'H': '1', 'I': '2', 'c': 'u', 'C': 'U', 'D': 'n', 'g': 'y', 'G': 'Y',
                 'p': '1', 'P': '2', 'f': 'u', 'F': 'U'},
        'over': [(2, 'down', merge(rows_at(7, 13, ['oOOOOo']), {(9, 14): 'o', (10, 14): 'o'},
                                   rows_at(12, 16, ['Y', 'u', 'U', 'u']))),
                 (2, 'up', merge(rows_at(6, 13, ['oOOOOOOo']), rows_at(7, 16, ['Y', 'u', 'U', 'u']))),
                 (2, 'left', merge(rows_at(7, 13, ['oOOo']), rows_at(9, 16, ['Y', 'u', 'U'])))],
    },
    # villagers
    'elder': {
        'body': 'robe', 'keys': {'h': '4', 'H': 's', 'I': 'S', 'c': 'u', 'C': 'U', 'D': 'n'},
        'over': [(1, 'down', rows_at(6, 11, ['4....4', '445544', '455554', '.4554.', '..44..'])),
                 (1, 'left', rows_at(2, 11, ['4554', '.455', '..45', '...4']))]
        + held(16, 12, 20, 'uU', top=['UU'], hand='s')[:1] + [(1, 'up', pole(3, 12, 20, 'uU', top=['UU']))],
    },
    'villager_m': {
        'keys': {'c': 'M', 'C': 'N', 'D': 'q', 'p': 'z', 'P': 'X'},
        'over': [(1, 'down', rows_at(8, 13, ['4WW4', '4WW4', '4WW4'])), (1, 'left', {(8, 13): 'W', (8, 14): 'W'})],
    },
    'villager_f': {
        'head': 'bun', 'body': 'robe',
        'keys': {'c': 'p', 'C': 'P', 'D': 'v', 'g': 'w', 'G': 'W'},
        'over': [(1, 'down', rows_at(8, 17, ['wWWw', 'wWWw', 'wwww']))],
    },
    'child': {
        'small': True,
        'keys': {'c': 'y', 'C': 'Y', 'D': 'L', 'p': 'z', 'P': 'X', 'g': 'z', 'G': 'X'},
    },
    'guard': {
        'keys': {'c': 'g', 'C': 'G', 'D': 'h'},
        'over': [(1, v, rows_at(3, 2, ['.....yyyy.....', '...yYYLLYYy...', '..yYLLYYYYYy..', '.yYLYYYYYYYYy.',
                                       '.yYYYYYYYYYYy.', 'yyyyyyyyyyyyyy'])) for v in ('down', 'up')]
        + [(1, 'left', rows_at(3, 2, ['....yyyy......', '..yYYLLYYy....', '.yYLLYYYYYy...', 'yYLYYYYYYYYy..',
                                      'yYYYYYYYYYYYy.', '.yyyyyyyyyyyyy']))]
        + held(2, 4, 20, 'uU', top=['4', '5', '4']),
    },
    'merchant': {
        'keys': {'c': 'B', 'C': 'c', 'D': 'C'},
        'over': [(-1, 'down', NPC_PACK[0]), (1, 'up', NPC_PACK[1]), (-1, 'left', NPC_PACK[2])]
        + [(1, v, rows_at(3, 2, ['....MNNNNM....', '..MNNqqNNNNM..', '.MNqqNNNNNNNM.', '.MMMMMMMMMMMM.']))
           for v in ('down', 'up')]
        + [(1, 'left', rows_at(2, 2, ['....MNNNNM....', '..MNNqqNNNNM..', '.MNqqNNNNNNNM.', 'MMMMMMMMMMMMM.'])),
           (1, 'down', rows_at(7, 11, ['uUUUUu'])), (1, 'left', rows_at(2, 11, ['uUU']))],
    },
    'innkeeper': {
        'head': 'kerchief', 'body': 'robe',
        'keys': {'c': 'r', 'C': 'M', 'D': 'N', 'g': 'w', 'G': 'W', 'o': 'g', 'O': 'G', 'x': 'h'},
        'over': [(1, 'down', rows_at(7, 14, ['wWWWWw', 'wWWWWw', '......', 'wWWWWw', 'wWWWWw', 'wwwwww']))],
    },
    'farmer': {
        'keys': {'c': 'M', 'C': 'N', 'D': 'q', 'p': 'u', 'P': 'U'},
        'over': [(1, v, rows_at(1, 3, ['.....eEEEEEEe.....', '....eEEffEEEEe....', '....eEEEEEEEEe....',
                                       'eeEEEEEEEEEEEEEEee', '.eeeeeeeeeeeeeeee.'])) for v in VIEWS]
        + [(1, 'down', merge(rows_at(8, 14, ['UUUU', 'UUUU']), {(7, 13): 'U', (12, 13): 'U'})),
           (1, 'up', {(7, 13): 'U', (12, 13): 'U', (7, 14): 'U', (12, 14): 'U'})],
    },
    'bard': {
        'keys': {'c': 'N', 'C': 'q', 'D': 'O'},
        'over': [(1, v, merge(rows_at(3, 3, ['....iIIIIi....', '..iIIjjIIIIi..', '.iIjIIIIIIIIi.', 'iiiiiiiiiiiiii']),
                              {(14, 1): 'w', (15, 2): 'q', (14, 2): 'w', (15, 3): 'q'})) for v in VIEWS]
        + [(1, 'down', merge(blade(line(12, 12, 8, 16), 'u'), rows_at(4, 15, ['.nn.', 'nUUn', 'nUun', '.nn.'])))],
    },
    'nell': {
        'head': 'bun', 'body': 'robe',
        'keys': {'h': '3', 'H': '4', 'I': '5', 'c': 'a', 'C': 'A', 'D': 'd'},
        'over': held(2, 2, 20, 'uU'),
    },
    'tallyman': {
        'keys': {'c': 'i', 'C': 'I', 'D': 'j', 'g': 'n', 'G': 'W'},
        'over': [(1, v, rows_at(3, 4, ['...UnnnnU.....', '..UnnnnnnnnU..', '.UnnnnnnnnnnU.', 'uuuuuuuuuuuuuu']))
                 for v in VIEWS]
        + [(1, 'down', {(7, 17): 'n', (9, 17): 'W', (11, 17): 'n', (7, 18): 'n', (11, 18): 'n'}),
           (1, 'down', merge(rows_at(6, 9, ['mWm..mWm']), {(9, 9): 'm', (10, 9): 'm'})),   # spectacles
           (1, 'left', merge(rows_at(3, 9, ['mWm']), {(6, 9): 'm', (7, 9): 'm'}))],
    },
}

# The villagers anyone can be: the same body under other heads. Hair is u U n and skin k s S, as
# on the hero, so a recolour from data/appearance.toml gives them any colour; the name picks
# the head (villager_m_b, villager_f_c, child_b, ...).
BEARD = [(1, 'down', merge(rows_at(6, 12, ['uUUUUu', '.uUUu.', '..uu..']), rows_at(6, 8, ['uu....uu']))),
         (1, 'left', merge(rows_at(2, 12, ['uUUu', '.uUU', '..u.']), rows_at(4, 8, ['uu'])))]   # and brows
VARIANTS = {
    'villager_m': [('b', 'curly', []), ('c', 'bald', BEARD), ('d', 'spiky', [])],
    'villager_f': [('b', 'long', []), ('c', 'braid', []), ('d', 'bob', [])],
    'child': [('b', 'pigtails', []), ('c', 'curly', [])],
}
for _base, _heads in VARIANTS.items():
    for _suffix, _head, _extra in _heads:
        CAST[f'{_base}_{_suffix}'] = dict(CAST[_base], head=_head, over=CAST[_base].get('over', []) + _extra)


# The boy's family on Saltmere, the same people as in the story frames: Gran with long grey hair
# loose on her shoulders, a purple shawl over a dark dress; his mother with an auburn bun and a
# sea-green dress; his father with dark curly hair, a beard and a dark brown jacket.
SHAWL = {'down': rows_at(4, 13, ['pPPv....vPPp', 'pPPP....PPPp', '.pPP....PPp.', '..pP....Pp..', '...p....p...']),
         'up': rows_at(4, 13, ['pPPPPPPPPPPp', 'pPPPPPPPPPPp', '.pPPPvvPPPp.', '..pPPPPPPp..', '...pPPPPp...',
                               '.....pp.....']),
         'left': rows_at(7, 13, ['pPPPPp', 'pPvPPp', '.pPPp.', '..pp..'])}
CAST['gran'] = {'head': 'long', 'body': 'robe',
                'keys': {'h': '3', 'H': '4', 'I': '5', 'c': '1', 'C': '2', 'D': 'l', 'g': '1', 'G': '2'},
                'over': [(1, v, px) for v, px in SHAWL.items()]}
KNOT = {'down': rows_at(8, 0, ['.NNN', 'NqNN', 'MNNM', '.MM.']),            # the bun, a knot on top
        'up': rows_at(8, 1, ['.NN.', 'NqNN', 'NNNM', 'MNMM', '.MM.']),
        'left': rows_at(11, 0, ['.NN.', 'NqNN', 'NNNM', '.MM.'])}
CAST['mother'] = {'head': 'bun', 'body': 'robe',
                  'keys': {'h': 'M', 'H': 'N', 'I': 'q', 'c': 't', 'C': 'V', 'D': 'A', 'g': 'w', 'G': 'W'},
                  'over': [(1, v, px) for v, px in KNOT.items()]}
CAST['father'] = {'head': 'curly', 'keys': {'h': 'K', 'H': 'u', 'I': 'U', 'c': 'u', 'C': 'U', 'D': 'k',
                                            'p': '1', 'P': '2', 'g': 'K', 'G': 'u'},
                  'over': BEARD}
FAMILY = ['gran', 'mother', 'father']

# Thornwick people with a face of their own. Wynne keeps the night watch at the gate: a dark blue
# hood and cloak, and a lantern on a pole instead of Rook's spear. Brannock the smith: black hair
# and beard, bare arms, a leather apron over his shirt, a hammer in his fist.
CAST['wynne'] = {'head': 'hood_deep',
                 'keys': {'o': 'Q', 'O': 'V', 'x': 'A', 'c': 'Q', 'C': 'V', 'D': 'A', 'g': 'u', 'G': 'U',
                          'p': '1', 'P': '2'},
                 'over': held(2, 7, 20, 'uU', top=['.22.', '2LY2', '2YY2', '2yy2', '.22.'])}
BEARD_BLACK = [(1, 'down', merge(rows_at(6, 12, ['K1111K', '.K11K.', '..KK..']), rows_at(6, 8, ['KK....KK']))),
               (1, 'left', merge(rows_at(2, 12, ['K11K', '.K11', '..K.']), rows_at(4, 8, ['KK'])))]
CAST['brannock'] = {'head': 'crop', 'body': 'bare',
                    'keys': {'h': 'K', 'H': '1', 'I': '2', 'c': 'u', 'C': 'U', 'D': 'n', 'g': '2', 'G': '3',
                             'p': '2', 'P': '3', 'f': '1', 'F': '2'},
                    'over': BEARD_BLACK + held(2, 11, 19, 'uU', top=['434', '323'])}
THORNWICK = ['wynne', 'brannock']

# More of Thornwick: the armour seller, the gate guard, the archivist, the woodcutter,
# the farmer, and the carter who waits by the Drownway. Colours of their own, no recolor;
# `skin` darkens the skin of the ones who have it, once every frame is drawn.
OLIVE = {'k': 'U', 's': 'n', 'S': 's'}
CAST['bucklara'] = {   # the armour seller, blunt: black hair cut at the jaw, a steel collar and shoulder
    # plates over a quilted wine coat, a tape measure hanging from her neck
    'head': 'bob', 'skin': OLIVE,
    'keys': {'h': 'K', 'H': '1', 'I': '2', 'c': 'r', 'C': 'R', 'D': 'R', 'g': 'u', 'G': 'U', 'p': '1', 'P': '2',
             'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(4, 13, ['.45544445543', '4543....3543', '33........32']),
                               {(8, 14): 'L', (8, 15): 'L', (8, 16): 'm', (8, 17): 'L', (8, 18): 'L',
                                (11, 14): 'L', (11, 15): 'L', (11, 16): 'L', (11, 17): 'm'})),
             (1, 'up', rows_at(4, 13, ['.45544445543', '4543....3543', '33........32'])),
             (1, 'left', merge(rows_at(7, 13, ['45543', '.4543', '..33.']), {(7, 14): 'L', (7, 15): 'L', (7, 16): 'm', (7, 17): 'L'}))],
}
CAST['dozzo'] = {   # the guard at the gate, cheerful and bored: a round steel cap pushed back on sandy
    # curls, a moustache, a tabard halved green and cream, a spear with a pennant
    'head': 'curly',
    'keys': {'h': 'z', 'H': 'X', 'I': 'Z', 'c': 'g', 'C': 'G', 'D': 'h', 'g': 'u', 'G': 'Y', 'p': 'u', 'P': 'U'},
    'bed': {'over': []},
    'over': [(1, 'down', merge(rows_at(3, 1, ['.....2222.....', '...23455432...', '..2345544332..', '.234544433332.',
                                              '.222222222222.']),
                               rows_at(10, 13, ['wwwW', 'www', 'www']), rows_at(10, 17, ['wwx']),
                               rows_at(7, 11, ['zXSSXz']), {(9, 11): 'X', (10, 11): 'X'})),
             (1, 'up', merge(rows_at(3, 1, ['.....2222.....', '...23455432...', '..2345544332..', '.234544433332.',
                                            '.234444433332.', '.222222222222.']),
                             rows_at(6, 13, ['wwww', '.www', '.www']), rows_at(7, 17, ['www']))),
             (1, 'left', merge(rows_at(4, 1, ['.....2222.....', '...23455432...', '..2345544332..', '..23454433332.',
                                              '...2222222222.']), rows_at(3, 11, ['zXX'])))]
    + held(2, 4, 20, 'uU', top=['.4.', '.5.', '.4.'])
    + [(2, 'down', rows_at(3, 3, ['ooR', 'oR', 'R'])), (2, 'up', rows_at(14, 3, ['Roo', '.Ro', '..R'])),
       (-1, 'left', rows_at(14, 3, ['ooR', 'oR', 'R']))],
}
CAST['scribbolo'] = {   # the archivist, fussy: bald with white tufts, gold spectacles, a quill behind his
    # ear, an ink-blue gown with a white collar, a red book held to his chest
    'head': 'bald', 'body': 'robe',
    'keys': {'h': '4', 'H': '5', 'I': 'W', 'c': 'b', 'C': 'B', 'D': 'B', 'g': 'b', 'G': 'b', 'f': '1', 'F': '2'},
    'bed': {'over': []},
    'over': [(1, 'down', merge(rows_at(6, 8, ['YYY..YYY', 'YmYYYYmY', 'YmY..YmY']),
                               rows_at(7, 13, ['WWWWWW', '.5..5.']),
                               rows_at(11, 14, ['rRRR', 'rRYR', 'rRRR', 'xWWW']), {(15, 16): 's'})),
             (1, 'left', merge(rows_at(4, 8, ['YYY', 'YmYYY', 'YmY']), rows_at(7, 13, ['WWWW']),
                               rows_at(5, 14, ['rRR', 'rRY', 'rRR', 'xWW']))),
             (1, 'up', rows_at(6, 13, ['WWWWWWWW'])),
             (2, 'down', blade([(16, 8), (17, 7), (17, 6), (18, 5), (18, 4), (18, 3)], '5WWWW5')),
             (2, 'up', blade([(3, 8), (2, 7), (2, 6), (1, 5), (1, 4), (1, 3)], '5WWWW5')),
             (2, 'left', blade([(14, 6), (15, 5), (16, 4), (17, 3), (17, 2)], '5WWW5'))],
}
CAST['choppina'] = {   # the woodcutter, brisk and solitary: a dark braid under a moss wool cap, a
    # checked red shirt with braces, canvas trousers, a felling axe
    'head': 'braid', 'skin': OLIVE,
    'keys': {'h': 'K', 'H': 'u', 'I': 'U', 'c': 'r', 'C': 'R', 'D': 'o', 'g': 'u', 'G': 'Y', 'p': 'z', 'P': 'X',
             'f': 'u', 'F': 'U'},
    'bed': {'over': [], 'head': 'bun'},
    'over': [(1, v, rows_at(3, 2, ['.....iiii.....', '...iiIjjIii...', '..iIIjjIIIIi..', '.iIIIIIIIIIIi.', '.iijiijiijiii.']))
             for v in ('down', 'up')]
    + [(1, 'left', rows_at(3, 2, ['.....iiii.....', '...iiIjjIii...', '..iIjjIIIIIi..', '.iIIIIIIIIIIi.', '.iijiijiijiii.'])),
       (1, 'down', merge({(x, y): 'r' for x, y in ((9, 13), (11, 14), (9, 15), (10, 17), (8, 17))},
                         {(x, y): 'u' for x in (7, 12) for y in (13, 14, 15)})),
       (1, 'up', {(x, y): 'u' for x in (7, 12) for y in (13, 14, 15)})]
    + held(3, 2, 20, 'Un')
    + [(2, 'down', rows_at(1, 2, ['5...', '54.3', '54.3', '5...'])), (2, 'up', rows_at(15, 2, ['...5', '3.45', '3.45', '...5'])),
       (-1, 'left', rows_at(14, 2, ['..5', '.45', '.45', '..5'])), (-1, 'left', {(12, 3): '3', (12, 4): '3', (14, 3): '3', (14, 4): '3'})],
}
CAST['haybetta'] = {   # the farmer, sturdy, does the work of ten: a linen headcloth over chestnut hair,
    # sleeves rolled up, a sea-green dress and a sacking apron, a scythe
    'head': 'kerchief', 'body': 'robe_bare',
    'keys': {'o': 'x', 'O': 'w', 'x': 'W', 'h': 'u', 'H': 'U', 'I': 'n', 'c': 'Q', 'C': 'V', 'D': 'A',
             'g': 'z', 'G': 'X', 'f': 'u', 'F': 'U'},
    'bed': {'over': []},
    'over': [(1, 'down', rows_at(7, 16, ['XZZZZX', 'XZZZZX', 'XZZZZX', 'zXXXXz'])),
             (1, 'left', rows_at(5, 16, ['.XZ', '.XZ', 'XZZ', 'zXX']))]
    + [(1, v, {(x, y): 's' for x in (3, 16) for y in (14, 15, 16)}) for v in ('down', 'up')]   # strong arms
    + held(2, 3, 20, 'Un')
    + [(2, 'down', rows_at(2, 0, ['.4554..', '3455554', '33..355', '......3'])),
       (2, 'up', rows_at(11, 0, ['..4554.', '4555543', '553..33', '3......'])),
       (-1, 'left', rows_at(7, 0, ['..4554.', '4555543', '553..33', '3......']))],
}
FELT = ['.....UUUUUU.....', '....UnnnnnUU....', '....UnnUUUUU....', '....RRRRRRRR....', 'uUUUUUUUUUUUUUUu', '.uuuuuuuuuuuuuu.']
CAST['waddlo'] = {   # the carter, hopeful for no reason: a battered felt hat with a daisy in the band, a
    # white moustache, a plum coat, a striped scarf
    'keys': {'h': '3', 'H': '4', 'I': '5', 'c': 'p', 'C': 'P', 'D': 'v', 'g': 'y', 'G': 'Y', 'p': 'z', 'P': 'X',
             'f': 'u', 'F': 'U'},
    'bed': {'over': []},
    'over': [(1, v, rows_at(2, 1, FELT)) for v in VIEWS]
    + [(2, 'down', merge({(13, 3): 'W', (12, 4): 'W', (14, 4): 'W', (13, 5): 'W', (13, 4): 'Y'},
                         rows_at(6, 11, ['445..544']), {(9, 11): '5', (10, 11): '5'})),
       (2, 'left', merge({(8, 3): 'W', (7, 4): 'W', (9, 4): 'W', (8, 5): 'W', (8, 4): 'Y'}, rows_at(2, 11, ['4554']))),
       (1, 'down', merge(rows_at(6, 13, ['RWRRWRRW']), rows_at(6, 14, ['RR', 'WW', 'RR']))),
       (1, 'up', rows_at(6, 13, ['RWRRWRRW'])), (1, 'left', rows_at(7, 13, ['RWRRW']))],
}
THORNWICK += ['bucklara', 'dozzo', 'scribbolo', 'choppina', 'haybetta', 'waddlo']


# Reedholm, the town on the lake. The lakefolk share a look: a teal kerchief knotted at the
# neck, reed-coloured belts, and dark blue-green waders or canvas trousers rolled for the water.
# Hair u U n and skin k s S stay free, as on the villagers, so data/appearance.toml can recolour
# the townsfolk; the named people have colours of their own.
NECK = [(2, 'down', merge(rows_at(7, 13, ['tTTTTt']), {(9, 14): 'T', (10, 14): 't'})),
        (2, 'up', rows_at(6, 13, ['tTTTTTTt'])),
        (2, 'left', rows_at(7, 13, ['tTTt']))]
LAKE = {'g': 'e', 'G': 'E', 'p': 'Q', 'P': 'V', 'f': '1', 'F': '2'}
BEARD_GREY = [(1, 'down', merge(rows_at(6, 12, ['3444443', '.3443.', '..33..']), rows_at(6, 8, ['33....33']))),
              (1, 'left', merge(rows_at(2, 12, ['3443', '.344', '..3.']), rows_at(4, 8, ['33'])))]


def cloak(dark, mid, light, clasp):
    """A cloak from the shoulders: its edges past the arms from the front, the whole back from
    behind, trailing behind from the side."""
    down = merge({(3, y): dark for y in range(14, 20)}, {(16, y): dark for y in range(14, 20)},
                 {(4, y): mid for y in range(14, 20)}, {(15, y): mid for y in range(14, 20)})
    up = rows_at(3, 13, [dark + mid * 12 + dark] * 2 + [dark + mid * 3 + light + mid * 8 + dark] * 4 +
                 [dark * 14])
    side = rows_at(10, 13, [mid * 3 + dark, mid * 4 + dark, mid * 4 + dark, mid * 5 + dark, mid * 5 + dark,
                            dark * 6])
    return [(-1, 'down', down), (2, 'down', {(5, 13): clasp, (14, 13): clasp}), (2, 'up', up),
            (-1, 'left', side)]


STEEL_CAP = ['.....2222.....', '...23345532...', '..2345554332..', '.234444433332.', '.233333333332.',
             '22222222222222']
# The king's cloak on his daughter: midnight blue, a collar of grey fur, a thin border of dull gold. It
# is cut for a bigger man, so it hides her arms and lies on the ground all round her.
KINGS_CLOAK = {
    'down': rows_at(2, 13, ['..233444443322..', '.bBb23333332bbK.', '.bBbb2332bbbbbK.', '.bBbbKSSSKbbbbK.',
                            '.bBbbKssSKbbbbK.', 'bbBbbK1221KbbbbK', 'bBbbbK1221KbbbbK', 'yyYyyK1221KyyYyy']),
    'up': rows_at(2, 13, ['..233444443322..', '.bBb23333322bbK.', '.bBbbbbbbbbKbbK.', '.bBbbKbbbbbKbbK.',
                          '.bBbbKbbbbbKbbK.', 'bbBbbKbbbbbKbbbK', 'bBbbbKbbbbbbKbbK', 'yyYyyyyYyyyyYyyy']),
    'left': rows_at(5, 13, ['..34443322..', '.233bBbbbbK..', '.SsbbBbbbbK..', '.sbbbBbbbbbK.', '.21bBbbbKbbK.',
                            '.21bBbbbKbbbK', '.21bBbbbbKbbK', '.21yYyyyYyyyy']),
}
CAST['ysmay'] = {   # the princess, in mourning: a black dress and a black band in her fair hair, and over
    # them her father's cloak, held shut with one hand
    'head': 'bun', 'body': 'robe',
    'keys': {'h': 'e', 'H': 'E', 'I': 'f', 'c': 'K', 'C': '1', 'D': '2', 'g': 'K', 'G': '1', 'f': 'K', 'F': '1'},
    'over': [(1, v, band(6, 4, 15, 'K')) for v in ('down', 'up')] + [(1, 'left', band(6, 3, 15, 'K'))]
    + [(2, v, px) for v, px in KINGS_CLOAK.items()]
    + [(3, 'down', {(6, 20): '1', (7, 20): '1'}, (1,)), (3, 'down', {(12, 20): '1', (13, 20): '1'}, (3,)),
       (3, 'up', {(6, 20): 'b', (7, 20): 'b'}, (1,)), (3, 'up', {(12, 20): 'b', (13, 20): 'b'}, (3,)),
       (3, 'left', {(5, 20): '1', (17, 19): 'b'}, (1,)), (3, 'left', {(5, 20): '1', (6, 19): 'K'}, (3,))],
}
# The captain's cap: the guards' own, with a gold band and a red crest.
CAPTAIN_CAP = ['.....2222.....', '...23345532...', '..2345554332..', '.234444433332.', '.233333333332.',
               'yYYLLLYYYYYYYy']
CREST = {'down': rows_at(8, 1, ['RRRr', 'RRRr', '.Rr.']), 'up': rows_at(8, 1, ['RRRr', 'RRRr', 'RRRr', '.Rr.', '.Rr.']),
         'left': rows_at(6, 0, ['..RRRRR..', 'RRRRRRRRr', '..rr.rRRr', '.......rr'])}
CAST['rennick'] = {  # the captain of the keep's guard: the guards' coat with gold on the shoulders and at the
    # neck, a sword; a broad jaw, and the heavy eyes of a man who sleeps little
    'head': 'crop',
    'keys': {'h': '1', 'H': '2', 'I': '3', 'c': 'Q', 'C': 'V', 'D': 'A', 'g': 'u', 'G': 'U', 'p': '1', 'P': '2',
             'f': 'K', 'F': '1'},
    'bed': {'over': []},
    'over': [(1, v, rows_at(3, 2, CAPTAIN_CAP)) for v in ('down', 'up')]
    + [(1, 'left', rows_at(3, 2, [r[1:] + '.' for r in CAPTAIN_CAP]))]
    + [(2, v, px) for v, px in CREST.items()]
    + [(2, 'down', merge(rows_at(6, 9, ['kk....kk']), rows_at(6, 11, ['ss....ss']), rows_at(4, 11, ['ksS']),
                         rows_at(13, 11, ['Ssk']), rows_at(5, 12, ['kssssssssk']),
                         rows_at(5, 13, ['LY.YLLY.YL', 'Yy......yY']), rows_at(14, 16, ['Y', '4', '4', '4']))),
       (2, 'up', rows_at(5, 13, ['LY......YL', 'Yy......yY'])),
       (2, 'left', merge(rows_at(4, 9, ['kk']), rows_at(3, 11, ['Sss']), rows_at(3, 12, ['ksssssk']),
                         rows_at(8, 13, ['YLY']), rows_at(11, 16, ['Y', '.4', '.4', '..4'])))],
}
CAST['reedholm_guard'] = {   # the keep's guard: a steel cap, a lake-blue coat, a spear
    'keys': {'c': 'Q', 'C': 'V', 'D': 'A', 'g': 'u', 'G': 'U', 'p': '1', 'P': '2'},
    'over': [(1, v, rows_at(3, 2, STEEL_CAP)) for v in ('down', 'up')]
    + [(1, 'left', rows_at(3, 2, [r[1:] + '.' for r in STEEL_CAP]))]
    + held(2, 4, 20, 'uU', top=['4', '5', '4']),
}
STUBBLE = {'down': merge(rows_at(4, 10, ['zz........zz']), rows_at(5, 11, ['zzzzsszzzz']), rows_at(6, 12, ['zzzzzzzz'])),
           'left': merge(rows_at(3, 11, ['zszzz']), rows_at(4, 12, ['zzzzz']), rows_at(6, 10, ['zz']))}
CAST['tobb'] = {    # the keeper of the sluices: bald, grey at the temples and unshaven, a waxed apron over
    # a brown shirt, a bunch of great keys at his belt, water boots to the knee
    'head': 'bald', 'keys': dict(LAKE, h='2', H='3', I='4', c='M', C='z', D='X', p='g', P='i', f='g', F='i'),
    'bed': {'over': [(1, v, px) for v, px in STUBBLE.items()]},
    'over': [(1, v, px) for v, px in STUBBLE.items()]
    + [(1, 'down', merge(rows_at(7, 13, ['e....e']), rows_at(6, 14, ['eEfEEEEe', 'eEfEEEEe', 'uUUUUUUu', 'eEfEEEEe']), rows_at(7, 18, ['Ii..iI']))),
       (1, 'up', merge({(7, 13): 'e', (12, 13): 'e', (8, 14): 'e', (11, 14): 'e', (9, 15): 'e', (10, 15): 'e'},
                       band(16, 6, 13, 'u'))),
       (1, 'left', rows_at(7, 14, ['eEE', 'eEf', 'eEf', 'eEf'])),
       (3, 'down', rows_at(11, 16, ['.mYYm.', 'mYmmYm', 'm5YY4m', 'm5mm4m', '.55m44'])),
       (3, 'left', rows_at(8, 16, ['.YYm', 'YmmY', '5YY4', '5mm4', '55m4'])),
       (3, 'up', rows_at(4, 16, ['YY', '5m', '5m', '55']))],
}
CAST['corla'] = {   # the boatwoman: auburn hair tied back, sleeves rolled, an oar on her shoulder
    'head': 'tied', 'keys': dict(LAKE, h='M', H='N', I='q', c='t', C='T', D='d', p='z', P='X'),
    'over': [(2, 'down', merge(rows_at(7, 13, ['wWWWWw']), {(9, 14): 'W', (10, 14): 'w'})),
             (2, 'left', rows_at(7, 13, ['wWWw'])), (2, 'up', rows_at(6, 13, ['wWWWWWWw']))]
    + held(2, 7, 20, 'nU', top=['.n.', 'nNn', 'nNn', 'nNn', 'nNn', 'nNn', '.n.']),
}
CAST['hollis'] = {   # the innkeeper: curly hair and a moustache, a white apron, a mug in his hand
    'head': 'curly', 'keys': dict(LAKE, c='r', C='R', D='o', p='1', P='2'),
    'over': NECK
    + [(1, 'down', merge(rows_at(7, 15, ['wWWWWw', 'wWWWWw', 'wWWWWw', 'wwwwww']), rows_at(7, 11, ['uUUUUu']),
                         rows_at(15, 15, ['WW', 'YL', 'Yy']))),
       (1, 'left', merge(rows_at(3, 11, ['UUu']), rows_at(8, 15, ['wW', 'wW', 'ww'])))],
}
CAST['lakefolk_fisher'] = {   # a fisherwoman in green waders, a reed kerchief, a fish on a string
    'head': 'kerchief', 'keys': dict(LAKE, o='y', O='e', x='E', c='g', C='G', D='I'),
    'over': NECK + [(3, 'down', rows_at(15, 16, ['n', 'c', 'C', 'C', 'c'])),
                    (3, 'left', rows_at(10, 16, ['n', 'c', 'C', 'c']))],
}
CAST['lakefolk_vendor'] = {   # a stallholder: a terracotta dress, a reed apron, a basket on her arm
    'head': 'bun', 'body': 'robe', 'keys': dict(LAKE, c='k', C='N', D='q'),
    'over': NECK + [(1, 'down', merge(rows_at(7, 15, ['eEEEEe', 'eEEEEe', 'eeeeee']),
                                      rows_at(13, 15, ['y..y', 'yYCY', 'YyyY', '.yy.']))),
                    (1, 'left', rows_at(9, 15, ['y..y', 'yYCY', 'YyyY', '.yy.']))],
}
CAST['lakefolk_smith'] = {    # the armourer: a leather apron over a grey shirt, tongs in his fist
    'head': 'crop', 'keys': dict(LAKE, c='2', C='3', D='4'),
    'over': NECK + [(1, 'down', rows_at(6, 14, ['UnnnnnnU', 'UnnnnnnU', 'UnnnnnnU', 'UnnnnnnU', '.UnnnnU.'])),
                    (1, 'left', rows_at(7, 14, ['Unn', 'Unn', 'Unn', 'Unn']))]
    + held(16, 12, 19, '23', top=['2.2', '2.2'], hand='s')[:1],
}
CAST['lakefolk_boatman'] = {  # a boatman: a teal bandana, a striped shirt, a coil of rope
    'head': 'bandana', 'keys': dict(LAKE, o='t', O='T', x='d', c='w', C='W', D='W', p='z', P='X'),
    'over': [(1, 'down', merge(band(14, 5, 14, 'a'), band(16, 6, 13, 'a'), rows_at(12, 13, ['nee', 'n.e', 'nee']))),
             (1, 'up', merge(band(14, 5, 14, 'a'), band(16, 6, 13, 'a'))),
             (1, 'left', merge(band(14, 7, 12, 'a'), band(16, 7, 12, 'a')))],
}
SHAWL_LAKE = {v: {k: {'p': 't', 'P': 'T', 'v': 'd'}[c] for k, c in px.items()} for v, px in SHAWL.items()}
CAST['lakefolk_elder'] = {    # an old one of the lake: grey hair, a teal shawl, a stick
    'head': 'bob', 'body': 'robe', 'keys': dict(LAKE, h='3', H='4', I='5', c='1', C='2', D='l'),
    'over': [(1, v, px) for v, px in SHAWL_LAKE.items()] + held(16, 12, 20, 'uU', top=['UU'], hand='s')[:1]
    + [(1, 'up', pole(3, 12, 20, 'uU', top=['UU']))],
}
CAST['lakefolk_child'] = {    # a child of the lake: a teal kerchief, a little fishing rod
    'head': 'curly', 'small': True, 'keys': dict(LAKE, c='B', C='c', D='C', p='z', P='X'),
    'over': NECK + held(2, 6, 20, 'nU'),
}
CAST['lakefolk_child_b'] = {  # another child: pigtails, a reed-yellow smock, a paper boat
    'head': 'pigtails', 'small': True, 'keys': dict(LAKE, c='y', C='e', D='E', p='z', P='X'),
    'over': NECK + [(3, 'down', rows_at(14, 16, ['.W.', 'WWW', '444']))],
}
# The eel seller who comes over from Reedholm once the road is open: the lake's teal kerchief, copper hair
# combed flat, a thin moustache, his sleeves rolled up, a long dark oilskin apron with a shine down it
# and a satchel across him. No hat.
CAST['eelwin'] = {
    'head': 'combed', 'body': 'bare',
    'keys': dict(LAKE, h='M', H='N', I='q', c='x', C='w', D='W', p='Q', P='V'),
    'over': [(1, 'down', merge(rows_at(6, 14, ['2....1', '222221', '.....']), rows_at(6, 15, ['2l222211', '2l222211', '2l222211', '2l222211', '2l222211']),
                               rows_at(5, 14, ['.........U', '........U.', '.......U..', '.....UU...', '...UU.....']),
                               rows_at(3, 17, ['nnU', 'YnU', 'UUu']))),
             (1, 'up', merge({(6, 14): 'U', (7, 15): 'U', (8, 15): 'U', (9, 16): 'U', (10, 16): 'U', (11, 17): 'U', (12, 17): 'U'},
                             rows_at(8, 17, ['2..2', '.22.', '2..2']), rows_at(14, 17, ['nnU', 'nnU', 'UUu']))),
             (1, 'left', merge(rows_at(7, 14, ['2', 'l2', 'l2', 'l2', 'l2', 'l22']), rows_at(9, 14, ['U..', '.U.', '..U']), rows_at(10, 16, ['nnU', 'nYU', 'UUu'])))]
    + NECK + [(3, 'down', rows_at(7, 11, ['MMsSMM'])), (3, 'left', rows_at(3, 11, ['MMM']))],
}
REEDHOLM = ['eelwin', 'ysmay', 'rennick', 'reedholm_guard', 'tobb', 'corla', 'hollis', 'lakefolk_fisher', 'lakefolk_vendor',
            'lakefolk_smith', 'lakefolk_boatman', 'lakefolk_elder', 'lakefolk_child', 'lakefolk_child_b']


# The household inside Reedholm's keep: the kitchen, the maids, the steward and the ladies of the
# house. They work indoors, so no teal neck kerchiefs or waders; each has colours of their own.
# A gown with the sleeves rolled to the elbow, for the cook.
BODIES['robe_bare'] = {v: [r.replace('D#D', 's#S').replace('cD#', 'sS#').replace('#Cc', '#Ss').replace('C#C', 'C#S')
                           for r in rows] for v, rows in BODIES['robe'].items()}
BODIES['robe_bare']['left'] = BODIES['bare']['left'][:4] + BODIES['robe']['left'][4:]
LEGS['robe_bare'] = LEGS['robe']
# Two heads of their own. The cook's headscarf hides all her hair: flat on top, down to the jaw,
# knotted at the nape with two short tails. The maids' coif is a close linen cap on the crown
# with a narrow brim at the brow; the hair shows at the sides and the braid hangs below it.
BRAID = HEADS['braid']
HEADS['scarf'] = {v: tidy(rows, v) for v, rows in {
    'down': ['................', '...oooooooooo...', '..oOOxxxOOOOOo..', '.oOxxOOOOOOOOOo.', '.oOOOOOOOOOOOOo.',
             '.ooSSSSSSSSSSoo.', '.oOsSeSSSSeSsOo.', '.oosSeSSSSeSsoo.', '..osrSSSSSSrso..', '....kssssssk....'],
    'up': ['................', '...oooooooooo...', '..oOOxxxOOOOOo..', '.oOxxOOOOOOOOOo.', '.oOOOOOOOOOOOOo.',
           '.oOOOOOOOOOOOOo.', '.oOOOOOOOOOOOOo.', '.ooOOOOOOOOOOoo.', '..oooOOOOOOooo..', '......oxOo......',
           '.....oO..Oo.....', '.....o....o.....'],
    'left': ['................', '....ooooooooo...', '..oOxxxOOOOOOo..', '.oOxOOOOOOOOOOo.', '.oOOOOOOOOOOOOo.',
             '.SSSSSoOOOOOOOo.', '.SSeSSSoOOOOOOo.', '.SSeSSskoOOOOOo.', '.rSSSsskoOOOOo..', '..kssssskooOxo..',
             '............o.O.', '...........o...o'],
}.items()}
HEADS['coif'] = {v: tidy(rows, v) for v, rows in {
    'down': ['................', '....oOxxOOOo....', '...hOxxOOOOOh...', '..hOxOOOOOOOOh..', '.hxxxxxxxxxxxxh.']
    + BRAID['down'][5:],
    'up': ['................', '....oOxxOOOo....', '...oOxOOOOOOo...', '..oOxOOOOOOOOo..', '.hoOOOOOOOOOOoh.',
           '.hHooOOOOOOooHh.', '.hHHHooooooHHHh.'] + BRAID['up'][7:],
    'left': ['................', '....oOxxOOOo....', '..oxxOOOOOOOh...', '.oxOOOOOOOOOoHh.', '.xxxxOOOOOOOoHh.',
             '.SSSSSoOOOOoHHh.', '.SS!SSSkooooHHh.'] + BRAID['left'][7:],
}.items()}
MAID = [
    (1, 'down', merge(band(16, 6, 13, 'x'), rows_at(6, 17, ['Wwwwwwwx', 'Wwwwwwwx', 'xxxxxxxx']))),
    (1, 'up', merge(band(16, 6, 13, 'x'), rows_at(9, 16, ['WW', 'wx']))),
    (1, 'left', rows_at(5, 16, ['..xx', '.Ww.', 'Ww..']))]


def sleeves(dark, mid):
    """The ladies' hanging sleeves, wide at the wrist and falling past the hands."""
    down = merge(rows_at(3, 15, [mid, mid, dark + mid, dark + dark]),
                 rows_at(15, 15, ['.' + dark] * 2 + [mid + dark, dark + dark]))
    return [(-1, 'down', down), (-1, 'up', flip(down)), (1, 'left', rows_at(8, 17, [mid + dark, dark + dark]))]


CAST['keep_cook'] = {   # Sigrun the cook: a red headscarf, sleeves rolled up, a long linen apron, a wooden spoon
    'head': 'scarf', 'body': 'robe_bare',
    'keys': {'o': 'r', 'O': 'R', 'x': 'o', 'c': 'y', 'C': 'Y', 'D': 'L',
             'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(8, 14, ['Wwwx', 'Wwwx']), band(16, 6, 13, 'x'),
                               rows_at(6, 17, ['Wwwwwwwx', 'Wwwwwwwx', 'xwwwwwwx']))),
             (1, 'up', rows_at(9, 16, ['wW', 'x.', 'w.'])),
             (1, 'left', rows_at(5, 16, ['..x', '..w', '.Ww', 'Ww.']))]
    + held(2, 10, 17, 'nU', top=['.n.', 'nXn', 'nXn', '.n.']),
}
CAST['keep_scullion'] = {   # Pell the kitchen boy: ginger and small, a short sacking apron, a bucket in his hand
    'head': 'spiky', 'small': True,
    'keys': {'h': 'M', 'H': 'N', 'I': 'q', 'c': '2', 'C': '3', 'D': '4', 'g': 'U', 'G': 'n', 'p': 'u', 'P': 'U',
             'f': '1', 'F': '2'},
    'over': [(1, 'down', merge(rows_at(7, 16, ['ZXXXXz', 'zXXXXz']), rows_at(1, 15, ['.22.', 'nnnU', 'U22u', 'UUuu']))),
             (1, 'up', rows_at(15, 15, ['.22.', 'nnnU', 'U22u', 'UUuu'])),
             (-1, 'left', rows_at(10, 15, ['.22.', 'nnnU', 'U22u', 'UUuu']))],
}
CAST['keep_maid'] = {   # Inga the maid: a linen coif over a fair braid, a slate-blue dress, a white apron
    'head': 'coif', 'body': 'robe',
    'keys': {'o': 'x', 'O': 'w', 'x': 'W', 'h': 'y', 'H': 'Y', 'I': 'L', 'c': 'Q', 'C': 'V', 'D': 'A',
             'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': MAID,
}
CAST['keep_maid_b'] = {   # Tova, the other maid: the same coif and apron, a dark braid and a rose-clay dress
    'head': 'coif', 'body': 'robe',
    'keys': {'o': 'x', 'O': 'w', 'x': 'W', 'h': 'K', 'H': 'u', 'I': 'U', 'c': 'M', 'C': 'N', 'D': 'q',
             'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': MAID,
}
CAST['keep_steward'] = {    # Arvo the steward: iron-grey hair and beard, a long dark robe, a ring of keys at his belt
    'head': 'combed', 'body': 'robe',
    'keys': {'h': '2', 'H': '3', 'I': '4', 'c': 'K', 'C': 'u', 'D': 'U', 'g': 'r', 'G': 'R', 'f': 'K', 'F': '1'},
    'over': [(1, 'down', merge(rows_at(7, 12, ['344443', '.3443.']), rows_at(9, 14, ['rR', 'rR']),
                               rows_at(11, 16, ['.YY', 'Y.y', '.yL', '.L.L']))),
             (1, 'left', merge(rows_at(3, 12, ['34']), rows_at(9, 16, ['YY', 'yL', 'L.'])))],
}
CAST['keep_lady'] = {   # Maren, a lady of the house: long auburn hair, a plain moss gown with hanging sleeves
    'head': 'long', 'body': 'robe',
    'keys': {'h': 'M', 'H': 'N', 'I': 'q', 'c': 'g', 'C': 'G', 'D': 'I', 'g': 'y', 'G': 'Y', 'f': 'u', 'F': 'U'},
    'over': sleeves('g', 'G'),
}
CAST['keep_lady_old'] = {   # Helka, the old lady of the house: grey hair drawn back, a wine gown with hanging sleeves
    'head': 'tied', 'body': 'robe',
    'keys': {'h': '3', 'H': '4', 'I': '5', 'c': 'r', 'C': 'R', 'D': 'N', 'g': 'U', 'G': 'n', 'f': 'u', 'F': 'U'},
    'over': sleeves('r', 'R'),
}
KEEP = ['keep_cook', 'keep_scullion', 'keep_maid', 'keep_maid_b', 'keep_steward', 'keep_lady', 'keep_lady_old']

# The townsfolk of the second Thornwick. The family: Mira's black hair and
# her ember scarf, in the same two colours, knotted in front and showing from every side
SCARF = {'down': merge(rows_at(7, 13, ['oOOOOo']), {(9, 14): 'o', (10, 14): 'o'}),
         'up': merge(rows_at(6, 13, ['oOOOOOOo']), {(9, 14): 'o', (10, 14): 'o'}),
         'left': merge(rows_at(7, 13, ['oOOo']), {(7, 14): 'o'})}
SHELL = ['.W..', 'W6Wx', 'WW6x', '.xx.']
CAST['nilo'] = {    # Mira's little brother: her black hair all on end, her scarf, a shell in his hand
    'head': 'spiky', 'small': True,
    'keys': {'h': 'K', 'H': '1', 'I': '2', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'u', 'G': 'U', 'p': 'u', 'P': 'U', 'f': 's', 'F': 'S'},
    'over': [(2, 'down', merge(SCARF['down'], rows_at(6, 8, ['SSSSSSSS']), rows_at(1, 14, SHELL))),
             (2, 'up', merge(SCARF['up'], rows_at(15, 14, SHELL))),
             (2, 'left', merge(SCARF['left'], {(5, 8): 'S'}, rows_at(3, 14, SHELL)))]}
BOWL = ['UOOU', 'nUUu', '.uu.']
CAST['ommelda'] = {  # their mother: the same black hair going grey, in a bun; sleeves up, a bowl always in hand
    'head': 'bun', 'body': 'robe_bare',
    'keys': {'h': 'K', 'H': '1', 'I': '3', 'c': 'b', 'C': 'B', 'D': 'c', 'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge({(4, 8): '4', (4, 9): '3', (5, 7): '4', (15, 8): '4', (15, 9): '3'},
                               rows_at(7, 14, ['wWWWWx', 'wWWWWx']), band(16, 6, 13, 'x'), rows_at(6, 17, ['wWWWWWWx', 'wWWWWWWx', 'xxxxxxxx']),
                               SCARF['down'], rows_at(15, 14, BOWL))),
             (1, 'up', merge({(4, 9): '4', (15, 9): '4'}, SCARF['up'], band(16, 6, 13, 'x'), rows_at(9, 17, ['wx', 'wx']))),
             (1, 'left', merge({(8, 8): '4', (8, 9): '4', (9, 7): '4'}, SCARF['left'], rows_at(7, 16, ['xx', 'Ww', 'Ww', 'Wx']), rows_at(3, 14, BOWL)))]}
EARS = {(3, 9): 's', (3, 10): 's', (16, 9): 's', (16, 10): 's', (4, 10): 's', (15, 10): 's'}   # not k: sleep() finds the chin by it
CAST['aldren'] = {  # the bailiff: white hair combed back, a trimmed beard, a long green coat, the chain of office
    'head': 'combed', 'body': 'robe',
    'keys': {'h': '3', 'H': '4', 'I': '5', 'c': 'g', 'C': 'G', 'D': 'h', 'g': 'y', 'G': 'Y', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(EARS, rows_at(7, 11, ['455554', '.4554.']), rows_at(6, 13, ['Y......Y', '.Y....Y.', '..YLLY..']),
                               rows_at(9, 16, ['LL', 'yY']), {(9, 17): 'g', (9, 18): 'g', (9, 19): 'g'})),
             (1, 'up', band(13, 6, 13, 'Y')),
             (1, 'left', merge(rows_at(3, 11, ['4554', '.455']), {(8, 13): 'Y', (7, 14): 'Y', (7, 15): 'L'}))]}
KNIT_CAP = ['.....bbbbbb.....', '...bbBBccBBbb...', '..bBBccBBBBBBb..', '..bBBBBBBBBBBb..', '.bcBcBcBcBcBcBb.', '.bBbBbBbBbBbBbb.']
CAST['grumbolt'] = {    # the old fisherman: a knitted cap, a great salt-white beard, a mustard oilskin
    'head': 'crop',
    'keys': {'h': '4', 'H': '5', 'I': 'W', 'c': 'y', 'C': 'Y', 'D': 'L', 'g': 'y', 'G': 'y', 'p': '1', 'P': '2', 'f': 'K', 'F': '1'},
    'over': [(1, 'down', merge(rows_at(2, 3, KNIT_CAP), EARS, rows_at(4, 10, ['45........54', '4554455445W4', '455W5555W554', '.4555W55554.', '..45555W54..', '...455554...', '....4554....']),
                               {(9, 11): 'k', (10, 11): 'k'})),
             (1, 'up', rows_at(2, 3, KNIT_CAP)),
             (1, 'left', merge(rows_at(2, 3, KNIT_CAP), rows_at(2, 10, ['...4554', '4455W54', '455555.', '45W554.', '.4554..', '..44...'])))]}
# The couple: one cloth between them, pale blue with little stars
STAR = 'L'
CAST['twinda'] = {  # fair hair loose on her shoulders, a starred pale blue dress
    'head': 'long', 'body': 'robe',
    'keys': {'h': 'y', 'H': 'Y', 'I': 'L', 'c': 'B', 'C': 'c', 'D': 'C', 'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(8, 13, ['wWWw', '.ww.']), {(7, 18): STAR, (11, 17): STAR, (13, 19): STAR, (9, 19): STAR},
                               rows_at(8, 16, ['sSSs']))),
             (1, 'up', {(7, 18): STAR, (11, 18): STAR, (13, 19): STAR, (9, 19): STAR}),
             (1, 'left', {(8, 18): STAR, (10, 19): STAR, (7, 13): 'W', (8, 13): 'w'})]}
CAST['twondo'] = {  # her young husband: sandy hair, a cream shirt and braces, a neckerchief of the same starred cloth
    'head': 'short',
    'keys': {'h': 'U', 'H': 'n', 'I': 'Z', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'u', 'G': 'Y', 'p': 'Q', 'P': 'V', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(6, 13, ['BcCCccBB']), {(9, 14): 'c', (10, 14): 'c', (9, 13): STAR, (12, 13): STAR, (10, 15): 'B'},
                               {(7, 14): 'V', (7, 15): 'V', (12, 14): 'V', (12, 15): 'V'})),
             (1, 'up', merge(rows_at(6, 13, ['BcccccccB'[:8]]), {(8, 13): STAR, (12, 13): STAR, (8, 14): 'V', (11, 14): 'V', (9, 15): 'V', (10, 15): 'V'})),
             (1, 'left', merge(rows_at(7, 13, ['cLcB']), {(8, 14): 'V', (8, 15): 'V'}))]}
MUG = ['WWW.', 'YLYy', 'YLYy', 'yyy.']
CAST['burpina'] = {  # the innkeeper: a heap of red curls, broad, sleeves up, a foaming mug
    'head': 'curly', 'body': 'robe_bare',
    'keys': {'h': 'r', 'H': 'R', 'I': 'o', 'r': 'o', 'c': 'i', 'C': 'I', 'D': 'j', 'g': 'x', 'G': 'w', 'f': 'u', 'F': 'U'},
    'over': [(-1, 'down', merge(rows_at(3, 15, ['s', 's']), rows_at(16, 15, ['s', 's']), rows_at(4, 17, ['iIIIIIIIIIIi'] * 2), rows_at(3, 19, ['iIIIIIIIIIIIIi']))),
             (-1, 'up', merge(rows_at(3, 15, ['s', 's']), rows_at(16, 15, ['s', 's']), rows_at(4, 17, ['iIIIIIIIIIIi'] * 2), rows_at(3, 19, ['iIIIIIIIIIIIIi']))),
             (-1, 'left', rows_at(5, 17, ['iIIIIIIi', 'iIIIIIIi'])),
             (1, 'down', merge(rows_at(3, 6, ['xwwWWwwwwwwwwx']), rows_at(12, 4, ['wWx', 'xwW']), rows_at(7, 13, ['sSSSSs', '.sSSs.']), band(16, 6, 13, 'x'), rows_at(6, 17, ['wWWWWWWx', 'wWWWWWWx', 'xxxxxxxx']),
                               rows_at(15, 13, MUG))),
             (1, 'up', merge(rows_at(3, 6, ['xwwWWwwwwwwwwx']), band(16, 6, 13, 'x'), rows_at(9, 17, ['wx', 'wx']))),
             (1, 'left', merge(rows_at(3, 6, ['xwwWWwwwwwwwwx']), rows_at(6, 16, ['xxx', 'WWw', 'WWw', 'Wwx']), rows_at(3, 14, MUG)))]}
LEDGER = ['QVVW', 'QVAw', 'QVVW', 'QQQw']
KNOT_ROUND = ['.KuuK.', 'KuUnuK', 'KuUUuK', 'KKuuKK']


def pencil_knot(x):
    """Hair up in a round knot on the crown, a pencil stuck through it. It starts on row 2, so that its
    outline is whole and the idle frame, which repeats row 0, has an empty row to repeat."""
    return merge(rows_at(x, 2, KNOT_ROUND), {(x+6, 2): 'q', (x+5, 3): 'Y', (x+4, 3): 'Y', (x, 5): 'Y', (x-1, 5): 'Y', (x-2, 6): '1'})


CAST['skrimpa'] = { # the shopkeeper: a pencil through her knot, a shop apron with pockets, the ledger, the store's keys
    'head': 'bun', 'body': 'robe',
    'keys': {'h': 'K', 'H': 'u', 'I': 'U', 'c': 'p', 'C': 'P', 'D': 'v', 'g': 'z', 'G': 'X', 'f': 'K', 'F': '1'},
    'over': [(1, 'down', merge(pencil_knot(7), rows_at(9, 13, ['WW']), rows_at(7, 14, ['fEEEEe', 'fEEEEe']), band(16, 6, 13, 'X'),
                               rows_at(6, 17, ['fEEEEEEe', 'fzzEEzze', 'eEEEEEEe']), rows_at(13, 16, ['Y.', '4Y', '4.']), rows_at(2, 14, LEDGER))),
             (1, 'up', merge(pencil_knot(7), band(16, 6, 13, 'X'), rows_at(9, 16, ['Ef', 'e.', 'E.']), rows_at(14, 14, [r[::-1] for r in LEDGER]))),
             (1, 'left', merge(pencil_knot(11), {(7, 13): 'W'}, rows_at(6, 14, ['.E', '.E', 'XX', 'EE', 'zE', 'EE']), rows_at(3, 14, LEDGER), {(9, 17): 'Y', (9, 18): '4'}))]}
FOLK = ['nilo', 'ommelda', 'aldren', 'grumbolt', 'twinda', 'twondo', 'burpina', 'skrimpa']


# Those who come to Thornwick when the road east is dry again. Nobody in town looks like them: each has
# a hat or a head of their own and one thing in hand that says what they do.
def peaked(dark, mid, light, badge, peak):
    """A cap with a peak and a badge, from every side."""
    crown = [f'....{dark * 6}....', f'..{dark}{mid * 2}{light * 2}{mid * 4}{dark}..',
             f'.{dark}{mid * 2}{light}{mid * 7}{dark}.', f'.{dark}{mid * 10}{dark}.']
    front = {(x, y): badge for x in (9, 10) for y in (4, 5)}
    return [(1, 'down', merge(rows_at(3, 2, crown + [f'..{peak * 10}..']), front)),
            (1, 'up', rows_at(3, 2, crown + [f'.{dark * 12}.'])),
            (1, 'left', merge(rows_at(3, 2, crown + [f'{peak * 6}{dark * 7}.']), {(4, 5): badge}))]


def sun_hat(dark, mid, light, ribbon, y):
    """A straw hat with a wide brim, its crown's top row on row y."""
    rows = [f'.....{dark * 6}.....', f'....{dark}{mid}{light * 2}{mid * 3}{dark}....',
            f'....{dark}{mid}{light}{mid * 4}{dark}....', f'....{ribbon * 8}....',
            f'{dark}{mid * 3}{light * 2}{mid * 9}{dark}', f'.{dark * 14}.']
    return [(1, v, rows_at(2, y, rows)) for v in VIEWS]


CAST['postman'] = {  # a red cap with a brass badge, a moustache, a letter in one hand, the bag on its strap
    'head': 'crop', 'bed': {'over': [], 'chin': 12},
    'keys': {'h': 'u', 'H': 'U', 'I': 'n', 'c': 'b', 'C': 'B', 'D': 'c', 'g': 'r', 'G': 'Y', 'p': '1', 'P': '2', 'f': 'K', 'F': '1'},
    'over': peaked('r', 'R', 'o', 'L', '1')
    + [(1, 'down', merge(rows_at(6, 11, ['uUUUUUUu']),
                         {(6, 13): 'U', (7, 14): 'U', (8, 15): 'U', (9, 15): 'U', (10, 16): 'U', (11, 16): 'U'},
                         rows_at(12, 15, ['uuuuu', 'uUnUu', 'uUYUu', 'uUUUu', 'uuuuu']))),
       (2, 'down', rows_at(1, 14, ['5555', '5445', '5R45', '5555'])),
       (1, 'left', merge(rows_at(3, 11, ['uUU']), rows_at(9, 15, ['uuuuu', 'uUnUu', 'uUYUu', 'uuuuu']),
                         {(8, 13): 'U', (9, 14): 'U'})),
       (1, 'up', merge({(13, 13): 'U', (12, 14): 'U', (11, 15): 'U', (10, 15): 'U'},
                       rows_at(3, 15, ['uuuuu', 'uUUUu', 'uUUUu', 'uUUUu', 'uuuuu'])))]}
BAG = ['.uu.', 'rRRr', 'RYRR', 'RRYR', 'rrrr']
CAST['granny'] = {  # seventy-eight and on her first journey: a straw hat with a flower, a purple shawl, a carpet bag
    'head': 'bun', 'body': 'robe', 'bed': {'over': []},
    'keys': {'h': '4', 'H': '5', 'I': 'W', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'p', 'G': 'P', 'f': 'u', 'F': 'U'},
    'over': [(1, v, px) for v, px in SHAWL.items()] + sun_hat('e', 'E', 'f', 'P', 0)
    + [(2, 'down', merge(rows_at(13, 16, BAG), {(9, 13): 'L', (10, 13): 'L'}, rows_at(8, 1, ['.o', 'oL']))),
       (2, 'left', rows_at(8, 16, BAG)), (2, 'up', rows_at(3, 16, [r[::-1] for r in BAG]))]}
CAST['chalkina'] = {  # the schoolteacher: a clay-red bob, round teal spectacles, a slate under her arm, a chalk
    'head': 'bob', 'body': 'robe', 'bed': {'over': []},
    'keys': {'h': 'M', 'H': 'N', 'I': 'q', 'c': 't', 'C': 'V', 'D': 'T', 'g': 't', 'G': 't', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(6, 8, ['TTT..TTT', 'TmTttTmT', 'TmT..TmT']), rows_at(7, 13, ['WWWWWW', '.5WW5.']),
                               rows_at(12, 14, ['nnnnnn', 'n1WW1n', 'n1111n', 'n1W11n', 'nnnnnn']))),
             (2, 'down', {(3, 15): 'W', (3, 14): 'W'}),
             (1, 'left', merge(rows_at(4, 8, ['TTT', 'TmTtt', 'TmT']), rows_at(7, 13, ['WWW']),
                               rows_at(5, 14, ['nnnn', 'n1Wn', 'n11n', 'nnnn']))),
             (1, 'up', rows_at(6, 13, ['WWWWWWWW']))]}
CAST['grindo'] = {  # the miller, white with flour: a linen cap, black curls and moustache, a sack on his shoulder
    'head': 'curly', 'bed': {'over': []},
    'keys': {'h': 'K', 'H': 'u', 'I': 'U', 'c': 'e', 'C': 'E', 'D': 'f', 'g': 'w', 'G': 'W', 'p': 'z', 'P': 'X', 'f': 'u', 'F': 'U'},
    'over': [(1, v, rows_at(4, 1, ['..wwwwwwww..', '.wWWWWWWWWw.', 'wWWWWWWWWWWx', 'xxxxxxxxxxxx'])) for v in VIEWS]
    + [(1, 'down', merge(rows_at(6, 11, ['KuuuuuuK']), rows_at(7, 14, ['WWWWWW', 'WWWWWW', 'wwwwww', 'WWWWWW', 'wWWWWw']),
                         {(6, 9): 'W', (13, 8): 'W', (5, 8): '5'})),
       (1, 'left', merge(rows_at(3, 11, ['KuK']), rows_at(7, 14, ['WWW', 'WWW', 'www', 'WWW']))),
       (-1, 'down', rows_at(13, 6, ['..eXe', '.eEEe', 'eEffE', 'eEfEE', 'eEEEE', 'eEEEE', 'eeEEE', '.eeee'])),
       (2, 'up', rows_at(1, 8, ['.eXe...', 'eEEEe..', 'EffEEEe', 'EfEEEEe', 'EEEEEEe', 'eEEEEEe', '.eeeee.'])),
       (-1, 'left', rows_at(12, 7, ['..eXe.', '.eEEEe', 'eEffEE', 'eEfEEE', 'eEEEEE', 'eEEEEe', '.eeee.']))]}
CAST['washerwoman'] = {  # a blue headcloth with white dots, a red dress, a basket of washing on her hip
    'head': 'kerchief', 'body': 'robe_bare', 'bed': {'over': []},
    'keys': {'o': 'B', 'O': 'c', 'x': 'C', 'h': 'u', 'H': 'n', 'I': 'q', 'c': 'r', 'C': 'R', 'D': 'o', 'g': 'w', 'G': 'W', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', merge(rows_at(7, 17, ['wWWWWw', 'wwwwww']), {(7, 5): 'W', (11, 6): 'W', (13, 5): 'W', (9, 4): 'W'},
                               rows_at(11, 12, ['.WWCC..', 'WWWCcWW', 'WWxCcWw', 'YyYyYyY', 'yYyYyYy', '.yyyyy.']))),
             (1, 'left', rows_at(3, 12, ['.WCCW.', 'WWCcWW', 'YyYyYy', 'yYyYyY', '.yyyy.'])),
             (1, 'up', merge(rows_at(8, 16, ['wWWw', 'w..w', 'w..w']),
                             rows_at(2, 12, ['..WWCC', 'WWCCWW', 'YyYyYy', 'yYyYyY', '.yyyy.'])))]}
CAST['mason'] = {  # bald, a grey beard, a leather apron, a mallet and the stone he has not found a place for
    'head': 'bald', 'bed': {'over': BEARD_GREY},
    'keys': {'h': '3', 'H': '4', 'I': '5', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'u', 'G': 'Y', 'p': '1', 'P': '2', 'f': 'u', 'F': 'U'},
    'over': BEARD_GREY
    + [(1, 'down', merge(rows_at(7, 14, ['nUUUUu', 'nUUUUu', 'uuuuuu', 'nUUUUu', 'nUUUUu']), rows_at(6, 16, ['uuYuuuuu']))),
       (1, 'left', rows_at(7, 14, ['nUu', 'nUu', 'uuu', 'nUu', 'nUu'])),
       (1, 'up', merge({(7, 13): 'U', (12, 13): 'U', (8, 14): 'U', (11, 14): 'U'}, rows_at(6, 16, ['uuuuuuuu']))),
       (2, 'down', merge(pole(3, 10, 19, 'Un'), rows_at(1, 7, ['45555', '34443', '22222']), {(4, 16): 's'})),
       (2, 'up', merge(pole(16, 10, 19, 'Un'), rows_at(14, 7, ['55554', '34443', '22222']), {(15, 16): 's'})),
       (-1, 'left', merge(pole(13, 9, 19, 'Un'), rows_at(11, 6, ['45555', '34443', '22222']))),
       (2, 'down', rows_at(14, 16, ['.33.', '3544', '3443', '2332']))]}
ROD = ['u', 'U', 'U', 'n']
CAST['nibblo'] = {  # the angler of the pond: a teal hat with a fly in it, stubble, a rod, a basket with nothing in it
    'head': 'spiky', 'bed': {'over': []},
    'keys': {'h': 'u', 'H': 'U', 'I': 'n', 'c': 'z', 'C': 'X', 'D': 'Z', 'g': 'u', 'G': 'Y', 'p': 'i', 'P': 'I', 'f': 'i', 'F': 'I'},
    'over': [(1, v, rows_at(3, 1, ['....tttttt....', '...tVVTTVVt...', '...tVTVVVVt...', '..tiiiiiiiit..',
                                   '.tVVTTVVVVVVt.', 'tttttttttttttt'])) for v in VIEWS]
    + [(1, 'down', merge(STUBBLE['down'], {(12, 4): '4', (13, 3): 'R', (13, 4): 'o'},
                         rows_at(6, 13, ['XX....XX', 'XzWWWWzX', 'XzWWWWzX']), rows_at(7, 16, ['iIYIIi']))),
       (1, 'left', merge(rows_at(4, 11, ['zz']), {(6, 4): '4', (6, 3): 'R'}, rows_at(8, 14, ['Wz', 'Wz']))),
       (2, 'down', merge(blade(line(4, 18, 0, 1), ROD), {(4, 16): 's', (4, 15): 'Y', (5, 15): 'y'})),
       (2, 'up', merge(blade(line(15, 18, 19, 1), ROD), {(15, 16): 's'})),
       (-1, 'left', blade(line(9, 17, 18, 1), ROD)),
       (2, 'down', rows_at(14, 15, ['yYYy', 'YKKy', 'yYyY', 'YyYy', '.yy.'])),
       (1, 'left', rows_at(9, 15, ['yYYy', 'YKKy', 'yYyY', '.yy.']))]}
WICK = ['.O.', 'OLO', 'YLY', '.4.', '222']
CAST['wicko'] = {  # the lamplighter: a bowler with an ember band, a scarf to match, his pole with the flame on it
    'head': 'crop', 'bed': {'over': [], 'chin': 12},
    'keys': {'h': 'r', 'H': 'M', 'I': 'N', 'c': '1', 'C': '2', 'D': '3', 'g': 'y', 'G': 'Y', 'p': 'z', 'P': 'X', 'f': 'K', 'F': '1'},
    'over': [(1, v, rows_at(3, 2, ['....KKKKKK....', '...K112211K...', '...K122111K...', '...oooooooo...', '.KKKKKKKKKKKK.']))
             for v in VIEWS]
    + [(1, 'down', merge(rows_at(6, 13, ['oOOOOOOo']), rows_at(11, 14, ['Oo', 'Oo', 'oo']), {(9, 15): 'Y', (9, 17): 'Y'})),
       (1, 'up', rows_at(6, 13, ['oOOOOOOo'])),
       (1, 'left', merge(rows_at(7, 13, ['oOOo']), {(11, 14): 'O', (12, 15): 'o'})),
       (2, 'down', merge(pole(2, 5, 20, 'Un'), rows_at(1, 0, WICK), {(3, 16): 's'})),
       (2, 'up', merge(pole(17, 5, 20, 'Un'), rows_at(16, 0, WICK), {(16, 16): 's'})),
       (-1, 'left', merge(pole(14, 5, 20, 'Un'), rows_at(13, 0, WICK)))]}
CAN = ['..NN..', '.N..N.', 'M.NqNN', 'NMNqNM', '.MNNNM', '..MMM.']
CAST['gardener'] = {  # a straw hat with a violet flower, green dungarees, a clay watering can
    'head': 'short', 'bed': {'over': []},
    'keys': {'h': 'z', 'H': 'X', 'I': 'Z', 'c': 'x', 'C': 'w', 'D': 'W', 'g': 'g', 'G': 'G', 'p': 'g', 'P': 'G', 'f': 'z', 'F': 'X'},
    'over': sun_hat('y', 'Z', 'L', 'G', 1)
    + [(2, 'down', merge({(12, 3): 'v', (14, 3): 'v', (13, 2): 'v', (13, 4): 'v', (13, 3): 'L'}, {(7, 13): 'G', (12, 13): 'G'},
                         rows_at(7, 14, ['GhGGGg', 'GhYYGg', 'GGGGGg', 'GGGGGg']))),
       (1, 'up', merge({(7, 13): 'G', (12, 13): 'G', (8, 14): 'G', (11, 14): 'G', (9, 15): 'G', (10, 15): 'G'},
                       rows_at(6, 16, ['GGGGGGGG', 'GGGGGGGG']))),
       (1, 'left', merge({(8, 13): 'G'}, rows_at(7, 14, ['GGg', 'GGg', 'GGGg', 'GGGg']))),
       (2, 'left', {(8, 3): 'v', (10, 3): 'v', (9, 2): 'v', (9, 4): 'v', (9, 3): 'L'}),
       (3, 'down', rows_at(0, 14, CAN)),
       (3, 'left', rows_at(1, 15, ['...NN.', 'M.N..N', 'NMNqNN', '.MNNNM', '..MMM.'])),
       (3, 'up', rows_at(14, 14, ['..NN..', '.N..N.', 'NNqN.M', 'MNqNMN', 'MNNNM.', '.MMM..']))]}
BROOM = ['.yYy.', '.rRr.', 'yYLYy', 'YLYLY', 'YYLYY', 'y.Y.y']
CAST['sweeper'] = {  # a purple headscarf, a clay dress and a white apron, a birch broom
    'head': 'scarf', 'body': 'robe', 'bed': {'over': []},
    'keys': {'o': 'p', 'O': 'P', 'x': 'v', 'h': '3', 'H': '4', 'I': '5', 'c': 'M', 'C': 'N', 'D': 'q', 'g': 'w', 'G': 'W', 'f': 'u', 'F': 'U'},
    'over': [(1, 'down', rows_at(7, 16, ['WWWWWW', 'wWWWWw', 'wWWWWw', 'wwwwww'])),
             (1, 'left', rows_at(6, 16, ['WWw', 'WWw', 'WWw', 'www'])), (1, 'up', rows_at(9, 16, ['Ww', 'w.', 'W.'])),
             (2, 'down', merge(pole(2, 4, 15, 'Un'), rows_at(0, 15, BROOM), {(3, 14): 's'})),
             (2, 'up', merge(pole(17, 4, 15, 'Un'), rows_at(15, 15, BROOM), {(16, 14): 's'})),
             (-1, 'left', merge(pole(14, 4, 15, 'Un'), rows_at(12, 15, BROOM)))]}
# The granny's two: one sandy head of hair between them, and a bit of her purple on each.
SANDY = {'h': 'z', 'H': 'X', 'I': 'Z'}
PAPER_HAT = ['.......WW.......', '......WW54......', '5....WWW544....4', 'W5..WWWW5444..44', 'WW5WWWWWWWW44444',
             '.55555555554444.']


def wooden_sword(x, y):
    """Two planks, point up from (x, y), a brass guard and a grip."""
    return merge({(x, y): 'Z', (x - 1, y + 6): 'u', (x, y + 6): 'Y', (x + 1, y + 6): 'Y', (x + 2, y + 6): 'u', (x, y + 7): 'u'},
                 {(x, y + k): 'n' for k in range(1, 6)}, {(x + 1, y + k): 'U' for k in range(1, 6)})


CAST['granddaughter'] = {  # nine, and captain: a folded paper hat, a blue coat with brass buttons, a wooden sword
    'head': 'pigtails', 'small': True, 'bed': {'over': []},
    'keys': dict(SANDY, c='b', C='B', D='c', g='p', G='P', p='x', P='w', f='u', F='U'),
    'over': [(2, 'down', merge(rows_at(2, 1, PAPER_HAT), {(9, 14): 'Y', (9, 15): 'Y', (11, 14): 'Y', (11, 15): 'Y'},
                               rows_at(6, 16, ['pPvPPPPp', '......Pp']), {(3, 10): 'P', (16, 10): 'P'}, wooden_sword(2, 7))),
             (2, 'up', merge(rows_at(2, 1, PAPER_HAT), rows_at(6, 16, ['pPPPPPPp']), {(3, 10): 'P', (16, 10): 'P'},
                             flip(wooden_sword(2, 7)))),
             (2, 'left', merge(rows_at(2, 1, PAPER_HAT), rows_at(7, 16, ['pPPp']), {(14, 10): 'P'}, wooden_sword(4, 8)))]}
LENS = ['.44.', '4AD4', '4aA4', '.44.']
CAST['grandson'] = {  # six, the smallest of all: curls and one tuft that will not lie down, a purple jersey, a lens
    'head': 'curly', 'small': True, 'tiny': True, 'bed': {'over': []},
    'keys': dict(SANDY, c='p', C='P', D='v', g='p', G='P', p='u', P='U', f='z', F='X'),
    'over': [(2, 'down', merge({(10, 2): 'X', (11, 1): 'X', (12, 1): 'Z', (13, 2): 'X', (9, 2): 'X'}, band(14, 6, 13, 'x'),
                               rows_at(13, 11, LENS))),
             (2, 'up', merge({(9, 2): 'X', (8, 1): 'X', (7, 1): 'Z', (6, 2): 'X', (10, 2): 'X'}, band(14, 6, 13, 'x'))),
             (2, 'left', merge({(9, 2): 'X', (10, 1): 'X', (11, 1): 'Z', (12, 2): 'X', (8, 2): 'X'}, band(14, 8, 11, 'x'),
                               rows_at(2, 11, LENS + ['..U.'])))]}
NEWCOMERS = ['postman', 'granny', 'chalkina', 'grindo', 'washerwoman', 'mason', 'nibblo', 'wicko', 'gardener', 'sweeper',
             'granddaughter', 'grandson']
# The skin stays k s S on all of them (sleep() finds the chin by k): a darker tone goes in the person's recolor.

FILES = {
    'assets/sprites/characters/hero.sprite': ['hero'],
    'assets/sprites/characters/classes.sprite': [n for n in CAST if n.startswith('hero_')],
    'assets/sprites/characters/party.sprite': ['oswin', 'ilka', 'maelis', 'corvin', 'mira'],
    'assets/sprites/characters/npcs.sprite': ['elder', 'villager_m', 'villager_f', 'child', 'guard', 'merchant',
                                              'innkeeper', 'farmer', 'bard', 'nell', 'tallyman']
    + [f'{b}_{v[0]}' for b, vs in VARIANTS.items() for v in vs] + FAMILY + THORNWICK + REEDHOLM + KEEP,
}

FILES['assets/sprites/characters/npcs.sprite'] += FOLK + NEWCOMERS

# Shadow at the temples hides these sleepers' eyes under the sheet unless the chin is given.
for _name in ('villager_f_c', 'keep_maid', 'keep_maid_b', 'keep_steward', 'keep_lady_old', 'lakefolk_boatman'):
    CAST[_name] = dict(CAST[_name], bed={'chin': 12})

SLEEPERS = FILES['assets/sprites/characters/party.sprite'] + FILES['assets/sprites/characters/npcs.sprite']


def sprites():
    """Every person, 20x22, feet on the bottom row but one; right is the mirror of left."""
    out = []
    for path, names in FILES.items():
        for name in names:
            fr = frames(CAST[name])
            if name in SLEEPERS:
                # 'bed' is what changes in someone's look for the night: hats and tools put away;
                # its 'chin' is the row the sheet comes up to, for the heads sleep() cannot read
                bed = CAST[name].get('bed', {})
                fr['sleep'] = sleep(compose(dict(CAST[name], **bed), 'down', 0), chin=bed.get('chin'))
            if 'skin' in CAST[name]:
                fr = {f: [''.join(CAST[name]['skin'].get(c, c) for c in r) for r in rows] for f, rows in fr.items()}
            if name in FAMILY:
                fr['fallen'] = fallen(fr['up_0'])
            text = sprite_text(name, W, H, list(fr.items()),
                               f'{name}: walk in four steps (_2 is _0), idle breathing' +
                               (', asleep on its back (sleep).' if name in SLEEPERS else '.') +
                               (' Lying face down (fallen), for the morning after.' if name in FAMILY else '') +
                               ('\nHair u U n, skin k s S and cloth b B c take the player\'s colours.'
                                if name.startswith('hero') else ''))
            for f in fr:
                if f.startswith('left_'):
                    text += f'frame right_{f[5:]} = mirror {f}\n'
            out.append((path, text))
    return out
