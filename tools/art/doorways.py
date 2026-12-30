"""The doors of the buildings drawn whole, standing open: assets/sprites/tiles/doorways.sprite.

  doorway_<building>    as large as the opening and empty outside it: the dark inside, a line of
                        floor, and the leaf swung in along the hinges, in its own colour

The game lays one over its building while somebody goes in or comes out (`doorway` on the tile), and
shows them only through its filled pixels, so the frame and the lintel stay in front of them. Each is
cut from the building itself: what changes between its door shut and its door open is the opening.
The keep's gate is drawn open: its doorway is its own passage. The forge's bay and the boat shed's are
wide open, and have none.

    python3 tools/art/doorways.py       prints the corner of each, for `at` in data/tiles.toml

Standard library only."""
import functools

import buildings
import reedholm
import saltmere
from common import grid, sprite_text

OUT = 'assets/sprites/tiles/doorways.sprite'

# The building, who draws it, and its leaf: lit edge and shade.
DOORS = [('tavern', buildings.tavern, 'nu'), ('warmwell', buildings.warmwell, 'nu'), ('shop', buildings.shop, 'nu'),
         ('elder_house', buildings.elder, 'nu'), ('farmhouse', buildings.farm, 'nu'),
         ('cottage_thatch', buildings.cottage_thatch, 'Gg'), ('cottage_slate', buildings.cottage_slate, 'Bb'),
         ('cottage_slate_b', buildings.cottage_slate_b, 'Rr'), ('cottage_tile', buildings.cottage_tile, 'nu'),
         ('home_long', buildings.home_long, 'nu'), ('home_tall', buildings.home_tall, 'nu'),
         ('home_porch', buildings.home_porch, 'Gg'),
         ('stilt_house_tall', reedholm.stilt_house_tall, 'tQ'), ('stilt_house_long', reedholm.stilt_house_long, 'tQ'),
         ('stilt_house_low', reedholm.stilt_house_low, 'tQ')]


def opening(draw):
    """The cells of the opening, {y: (first x, last x)}."""
    shut = draw()
    was = buildings.door
    wide = functools.partial(was, open_=True)
    buildings.door = reedholm.door = wide
    try:
        open_ = draw()
    finally:
        buildings.door = reedholm.door = was
    rows = {}
    for y, (a, b) in enumerate(zip(shut, open_)):
        xs = [x for x in range(len(a)) if a[x] != b[x]]
        if xs:
            rows[y] = (xs[0], xs[-1])
    for y in rows:                                                    # an arch widens a little on every row
        a, b = rows[y]
        if rows.get(y - 1) == (a, b) and rows.get(y + 1, (a, b))[0] <= a - 2:
            rows[y] = (a - 1, b + 1)
    return rows


def lighthouse():
    """Its door has a drawing of its own: planks from one stone of the arch to the other."""
    g = saltmere.lighthouse()
    rows = {}
    for y in range(221, 245):
        xs = [x for x in range(56, 72) if g[y][x] in 'nUuqYy1']
        rows[y] = (xs[0], xs[-1])
    return rows


def gate():
    """The keep's gate stands open: its passage as it is drawn, between the two leaves."""
    g = reedholm.keep_gate()
    seen, todo = set(), [(24, 80)]
    while todo:
        x, y = todo.pop()
        if (x, y) not in seen and 17 <= x <= 30 and 67 <= y <= 92 and g[y][x] in 'K1':
            seen.add((x, y))
            todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    x0, y0 = min(x for x, _ in seen), min(y for _, y in seen)
    out = grid(max(x for x, _ in seen) - x0 + 1, max(y for _, y in seen) - y0 + 1)
    for x, y in seen:
        out[y - y0][x - x0] = g[y][x]
    return out, (x0, y0)


def leaf(rows, tones):
    """The door open: its drawing, and its top left on the building."""
    x0, y0 = min(a for a, _ in rows.values()), min(rows)
    w, h = max(b for _, b in rows.values()) - x0 + 1, max(rows) - y0 + 1
    lit, shade = tones
    edge = [lit, 'm', shade] if w > 10 else [lit, shade]
    g = grid(w, h)
    for y, (a, b) in rows.items():
        for x in range(a, b + 1):
            i, j = x - x0, y - y0
            c = edge[i] if i < len(edge) else '1' if j == h - 1 and i > len(edge) else 'K'
            if i == 0 and j == h - 5:
                c = 'm'                                               # an iron strap
            g[j][i] = c
    return g, (x0, y0)


def doors():
    out = [(name, *leaf(opening(draw), tones)) for name, draw, tones in DOORS]
    return out + [('lighthouse_door', *leaf(lighthouse(), 'nu')), ('keep_gate', *gate())]


def sprites():
    return [(OUT, sprite_text('doorway_' + name, len(g[0]), len(g), [('base', g)], f'The door of {name}, open.'))
            for name, g, _ in doors()]


if __name__ == '__main__':
    for name, g, at in doors():
        print(f'{name}: at = [{at[0]}, {at[1]}]  {len(g[0])}x{len(g)}')
