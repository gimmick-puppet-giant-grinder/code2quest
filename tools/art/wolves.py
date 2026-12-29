"""The wolves of the old mill as the map shows them: characters/wolves.sprite.

  howlgrima_map   32x24, the she-wolf of the battle (bosses.py) seen small: grey, thorns on the
                  crown and the shoulders, moss on the flanks, ember eyes and a tear; down, up,
                  left and right, two steps each, and `fallen`, lying on her side, eyes shut
  wolfetto_map    16x16, her pup, drawn once for both: buds where she has thorns, no moss, the
                  same eight frames

Inked in line ink (m) like the people of the map. The left views are the right ones turned."""
from common import sprite_text, stamp

OUT = 'assets/sprites/characters/wolves.sprite'
E32, E16 = '.' * 32, '.' * 16
SIDE = [                                        # facing east
    "",
    "",
    "......................5",
    "..................mm..m5..5",
    "............5.....m3m.m45.m5",
    "........5...m5....m33mm44mm4m",
    "....5...m5..m45...m2r344444m",
    "....m5..m45mm44mmmm2r34444433m",
    "....m45mm444444434mm233mm3444m",
    "...mm34434444hhG433323mOL3444mmm",
    "..m334434434hGGGg3332334C4444mmm",
    ".m3m3333333G3gg3334433334C44555m",
    "m3m.m3323333333343443333Cmmmmmm",
    "m3m.m3232333323334455433m",
    "m2m.m22332233332334454mm",
    "m2m.m222222323m3345m4m",
    ".mm.m2222212222m35mmm",
]
SIDE_LEGS = [[
    "....m233mmm2233mm",
    "...m233m..m22333m",
    "...m23m..m1mm233m",
    "..m23m...m1m.m23m",
    "..m23m..m1m...m23m",
    "..m333m.m11m..m333m",
    "..mmmmm.mmmm..mmmmm",
], [
    "....m233mm22233m",
    "....m233..m2233m",
    "....m1m2..m1m23m",
    "....m1m2..m1m23m",
    "....m1m2..m1m23m",
    "...m11m3mm11m333m",
    "...mmmmmmmmmmmmmm",
]]
FRONT = [                                       # the left half
    "...............5",
    "..........5...m4",
    ".....mm...m5..m4",
    ".....m3m..m45.m4",
    "......m33mm44mm4",
    "..5...m2r3344444",
    "..m5...m23344444",
    "..m45..mm34mmm44",
    "...m44mm33mOLm44",
    "...m344m3344C344",
    "..mhG44m3334C455",
    "..mGGg43m334C4mm",
    "..m3g433mm3345mm",
    "..m333343mm345m5",
    "..m2333343mm4mmm",
    "..m22333354m5455",
    "...m2223335m4545",
    "...m222333mm5m4m",
    "...m22233mm1m5m1",
    "...m22334m.mm1mm",
]
FRONT_LEG = ["...m22334m......", "...m23344m......", "...m34444m......", "...mmmmmmm......"]
BACK = [                                        # the left half
    "...............5",
    "..........5...m4",
    ".....mm...m5..m4",
    ".....m3m..m45.m4",
    "......m23mm44mm4",
    "..5...m223334444",
    "..m5...m22333444",
    "..m45..mm2233334",
    "...m44mmmm222333",
    "...m33444mmmm333",
    "..mhG34444344mmm",
    "..mGGg3444434443",
    "..m3g33443443444",
    "..m3323344334434",
    "..m2323333433344",
    "..m2223323334334",
    "...m222332333433",
    "...m222233233343",
    "...m222223m3m333",
    "...m222mmm.mmm33",
]
BACK_LEG = ["...m2233m.......", "...m2333m.......", "...m3333m.......", "...mmmmmm......."]
TAIL = [                                        # bushy, hanging to one side, then to the other
    "..mm44mm..",
    "..m3443m..",
    ".m234443m.",
    ".m234443m.",
    ".m223443m.",
    ".m223443m.",
    "..m2345m..",
    "..m2355m..",
    "...m55m...",
    "....mm....",
]
FALLEN = [""] * 10 + [                          # on her side, facing east, the legs toward us
    ".............5......5",
    "........5....m5.....m5..5",
    "........m5..mm45mm..m45.m5",
    "....5...m45mm4444mmmm44mm4m",
    "....m5mmm44444444344m3m4444m",
    "....mm3444hhG4443434m33m4444mm",
    "...m33344hGGGg3433343m3334444mm",
    "..m333334GG3g33333334mm444m4444",
    ".m3mm33333333333333443444mm455m",
    "m3mm232332323333334544434C455mm",
    "m3mm22m22333mm3333454m4444C5mm",
    "m33mm2233mm2233mmm3344mmmmmmmmm",
    ".mmmm33333mm33333mm33333m",
    ".....mmmmmmmmmmmmmmmmmmmm",
]


def mirror(g):
    return [r[::-1] for r in g]


def wide(g, w=32):
    assert all(len(r) <= w for r in g), [r for r in g if len(r) > w]
    return [r.ljust(w, '.') for r in g]


def whole(half, leg, t):
    """Both halves, one leg a pixel up: the left one in step 0, the right one in step 1."""
    up = leg[1:] + [E16]
    left, right = half + (leg if t else up), half + (up if t else leg)
    return [a + b[::-1] for a, b in zip(left, right)]


def back(t):
    g = [list(r) for r in whole(BACK, BACK_LEG, t)]
    stamp(g, 12 if t else 10, 13, TAIL)
    return [''.join(r) for r in g]


PUP_SIDE = [                                    # facing east
    E16, E16, E16,
    ".........5......",
    ".......mm5.mm...",
    "......m3m44m3m..",
    "......m33444mm..",
    ".m...m3444Lm4mm.",
    "m3m..m34444455m.",
    "m33mm4m3444555m.",
    ".m3334433mmmmm..",
    ".m33444433m.....",
    "..m2334433m.....",
]
PUP_RIGHT = [PUP_SIDE + ["..m3mm2m3m......", ".m3m.m2mm3m.....", ".mm..mm..mm....."],
             [E16] + PUP_SIDE + ["...m32mm32m.....", "...mmm..mmm....."]]
PUP_FRONT = [
    E16, E16, E16,
    ".......55.......",
    "..mm..m44m..mm..",
    "..m3mm3443mm3m..",
    "..mr33444433rm..",
    "...m34444443m...",
    "...m4Lm44mL4m...",
    "...m44455444m...",
    "....m45mm54m....",
    "....m3m55m3m....",
    "....m344443m....",
]
PUP_DOWN = [PUP_FRONT + ["....m3m44m3m....", "....m3mmmm4m....", "....mm...mmm...."],
            PUP_FRONT + ["....m3m44m3m....", "....m4mmmm3m....", "....mmm...mm...."]]
PUP_BACK = [
    E16, E16, E16,
    ".......55.......",
    "..mm..m44m..mm..",
    "..m3mm3443mm3m..",
    "..m2334444332m..",
    "...m34444443m...",
    "...m33444433m...",
    "....m334433m....",
    "....m345543m....",
    "....m344443m....",
    "....m234432m....",
]
PUP_UP = [PUP_BACK + ["....m2m44m2m....", "....m3m45m2m....", "....mm.mm.mm...."],
          PUP_BACK + ["....m2m44m2m....", "....m2m54m3m....", "....mm.mm.mm...."]]


def eight(down, up, right):
    left = [mirror(g) for g in right]
    return [(f'{n}_{i}', g) for n, p in (('down', down), ('up', up), ('left', left), ('right', right))
            for i, g in enumerate(p)]


def frames():
    return {
        'howlgrima_map': (32, 24, eight([whole(FRONT, FRONT_LEG, t) for t in (0, 1)], [back(t) for t in (0, 1)],
                                        [wide(SIDE + legs) for legs in SIDE_LEGS])
                          + [('fallen', wide(FALLEN))]),
        'wolfetto_map': (16, 16, eight(PUP_DOWN, PUP_UP, PUP_RIGHT)),
    }


NOTES = {
    'howlgrima_map': 'Howlgrima on the map: the she-wolf of the battle seen small. `fallen` is on her side, eyes shut.',
    'wolfetto_map': 'Her pup, one drawing for both.',
}


def sprites():
    return [(OUT, sprite_text(n, w, h, fr, NOTES[n])) for n, (w, h, fr) in frames().items()]
