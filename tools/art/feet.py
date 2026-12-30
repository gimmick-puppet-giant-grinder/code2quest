"""Feet on whole cells: an object's base must not spill onto the cells beside it.

The engine stands every object on the bottom edge of its cell, centred on it (mapdraw::stand),
so a sprite W pixels wide starts at x = cell * 16 + 8 - W // 2. Its base is the opaque pixels of
its two lowest drawn rows, in every frame and every `alt` variant. Each cell the base reaches by
more than SLACK pixels, other than the object's own, must be part of its foot: a `block` cell
(the invisible rest of a building's or a wreck's foot), or the dark outside a round lighthouse
room, which its wall is drawn over. Anything else, a walkable cell, another object or a wall,
means the object is drawn half on a cell that is not its own.

Indoors the base must also reach the front of its cell. A piece of furniture blocks the whole cell,
so one drawn higher up stops whoever walks up to it before they touch it, as if there were a wall
in between. An object that blocks the way, met from an open cell in front of it, may leave GAP empty
rows under its drawing and no more; RAISED holds the few that are drawn higher on purpose.

Checked: every object a map places, in its grid and in each of its patches and patch sets on
their own (the cells beside are read with that patch laid on the map), and the objects the
engine places by itself (ENGINE), which have no foot but their one cell. Not checked: the Vale
(UNCHECKED_MAPS) until its scenery is drawn on whole cells. EXCUSED holds the pieces that still
spill on main, each with the branch that fixes it (take the entry out when that branch is in),
or with the reason it is kept as drawn.

The other way round, a floor that crosses water (WET under it) must be under the feet of whoever
stands on its cell: solid at FEET, with no gap and no shade of the water in it (`gaps`). BROKEN
holds the floors that are open there on purpose.

Standard library only."""
import glob
import os
import re
import tomllib

T = 16
SLACK = 2                     # pixels a base may reach onto a neighbour: jitter, a stray pixel of ink
FOOT = ('block',              # the tiles that stand for the rest of an object's foot
        'lh_void', 'lh_void_flag', 'lh_void_flag_e', 'lh_void_oak', 'lh_void_pale', 'lh_void_dust')
                              # outside the round lighthouse rooms, under the room's own wall
GAP = 2                       # rows a piece of furniture may leave empty in front of it: its ink, round feet
UNCHECKED_MAPS = ('vale',)
ENGINE = ('ow_nomad_tent',)   # src/content/nomads.rs TENT: stood on the Vale where a merchant camps

# tile id: the branch that brings its base inside its cells, or why it stays as it is
EXCUSED = {
    'lake_king_statue': 'kept: the wider statue was chosen (2026-12-23)',
    'bunting': 'kept: its two poles stand on `block` cells, and people walk between them',
}

# tile id: why it is drawn higher than the front of its cell
RAISED = {
    'chair_mid_l': 'half way along a table two cells deep, beside its middle',
    'big_net_s1': 'a net hung between posts, sagging in the middle',
    'big_net_s2': 'a net hung between posts, sagging in the middle',
    'boat_tarp_c': 'the round side of a boat, between its two ends',
    'royal_boots': 'boots on the riser of the dais, no piece of furniture',
}


WET = ('water', 'pond', 'river', 'canal_water')
FEET = (range(3, 13), range(13, 16))                                # columns and rows of the cell
SHADES = '.aAdD'                                                    # nothing, or the water's own colours
BROKEN = {
    'dock_old': 'kept: the disused jetty of Saltmere, some boards gone',
    'dock_old_end': 'kept: its broken end',
    'dock_old_moss_end': 'kept: the last boards of the old quay under the lake',
    'ford': 'kept: stones to step across, the water between them',
    'ford_stone': 'kept: a stone to step on',
    'ford_stone_b': 'kept: a stone to step on',
    'plank_float': 'kept: loose boards, afloat',
}


def read_sprites(root):
    """{name: (width, [frame rows, ...])} for every .sprite under assets/sprites."""
    out = {}
    for path in sorted(glob.glob(os.path.join(root, 'assets', 'sprites', '**', '*.sprite'), recursive=True)):
        name = frame = None
        frames = {}
        w = 0
        for line in open(path).read().split('\n'):
            if not line.strip() or line.startswith('#'):
                continue
            m = re.match(r'sprite (\S+)$', line)
            if m:
                name, frames, frame = m.group(1), {}, None
                out[name] = (0, frames)
                continue
            m = re.match(r'size (\d+) (\d+)$', line)
            if m and name:
                w = int(m.group(1))
                out[name] = (w, frames)
                continue
            m = re.match(r'frame (\S+)( = (\w+) (\S+))?$', line)
            if m and name:
                frame = m.group(1)
                if m.group(2):                                          # a mirror or copy of a frame read before
                    src = frames.get(m.group(4), [])
                    frames[frame] = [r[::-1] for r in src] if m.group(3) == 'mirror' else list(src)
                    frame = None
                else:
                    frames[frame] = []
                continue
            if name and frame is not None:
                frames[frame].append(line)
    return out


def base(width, frames):
    """(left, right) of the base in sprite pixels, over every frame; None if it draws nothing."""
    lo = hi = None
    for rows in frames.values():
        drawn = [y for y, r in enumerate(rows) if r.strip('.')]
        if not drawn:
            continue
        for y in (drawn[-1] - 1, drawn[-1]):
            if y < 0:
                continue
            xs = [x for x, c in enumerate(rows[y]) if c != '.']
            if xs:
                lo = min(xs) if lo is None else min(lo, min(xs))
                hi = max(xs) + 1 if hi is None else max(hi, max(xs) + 1)
    return None if lo is None else (lo, hi)


def spill(width, extent):
    """{dx: pixels} the base reaches onto the cells dx = -1, 1, ... beside its own."""
    lo, hi = extent
    left, right = lo + T // 2 - width // 2, hi + T // 2 - width // 2      # from the cell's left edge
    out = {}
    for dx in range(left // T, (right - 1) // T + 1):
        if dx == 0:
            continue
        px = min(right, (dx + 1) * T) - max(left, dx * T)
        if px > SLACK:
            out[dx] = px
    return out


def gap(frames):
    """The empty rows under a drawing, in the frame that comes down least."""
    under = [next((i for i, r in enumerate(reversed(rows)) if r.strip('.')), 0) for rows in frames.values() if rows]
    return max(under, default=0)


def gaps(sprites, tiles):
    """The walkable floors over water that leave the feet of whoever stands there on the water."""
    for tid, t in sorted(tiles.items()):
        if not t.get('walk') or t.get('ground') not in WET or tid in BROKEN:
            continue
        for name in [t['sprite']] + t.get('alt', []):
            w, frames = sprites.get(name, (0, {}))
            for frame, rows in frames.items():
                if w != T or len(rows) != T:
                    continue
                n = sum(rows[y][x] in SHADES for y in FEET[1] for x in FEET[0])
                if n:
                    yield f'{tid} ({name} {frame}): {n} px of water under the feet of whoever stands on it'


def check(root):
    """(faults, notes): faults are the bases that spill, empty if every base stays on its
    cells; notes name the excused tiles that no longer spill, so their entry can go. A note
    does not fail the check, so main stays green between a fix and the commit that drops it."""
    sprites = read_sprites(root)
    tiles = {t['id']: t for t in tomllib.load(open(os.path.join(root, 'data', 'tiles.toml'), 'rb'))['tile']}
    reach = {}                                                          # tile id: {dx: pixels}
    short = {}                                                          # tile id: the rows it leaves in front of it
    for tid, t in tiles.items():
        if t.get('layer') != 'object':
            continue
        worst = {}
        for name in [t['sprite']] + t.get('alt', []):
            if name not in sprites:
                continue
            w, frames = sprites[name]
            if not t['walk'] and gap(frames) > GAP:
                short[tid] = max(short.get(tid, 0), gap(frames))
            ext = base(w, frames)
            if ext:
                for dx, px in spill(w, ext).items():
                    worst[dx] = max(worst.get(dx, 0), px)
        if worst:
            reach[tid] = worst

    found = {}                                                          # (where, tile id): message
    high = {}                                                           # the same, for what stops short of its front
    for path in sorted(glob.glob(os.path.join(root, 'data', 'maps', '*.toml'))):
        m = tomllib.load(open(path, 'rb'))
        mid = m.get('id', os.path.basename(path)[:-5])
        if mid in UNCHECKED_MAPS or 'grid' not in m:
            continue
        legend = m.get('legend', {})
        grid = [[legend.get(c) for c in r] for r in m['grid'].strip('\n').split('\n')]
        layers = [('grid', {})]
        for p in m.get('patches', []):
            layers.append((f"patch at {tuple(p['at'])}", {tuple(p['at']): p['tile']}))
        for s in m.get('patch_sets', []):
            cells = {}
            rows = [r.rstrip() for r in s['grid'].split('\n')]
            while rows and not rows[-1]:
                rows.pop()
            ax, ay = s['at']
            for y, r in enumerate(rows):
                for x, c in enumerate(r):
                    if c != ' ':
                        cells[(ax + x, ay + y)] = s['legend'][c]
            layers.append((f"patch set {s['id']}", cells))
        for label, over in layers:
            def at(x, y):
                if (x, y) in over:
                    return over[(x, y)]
                if 0 <= y < len(grid) and 0 <= x < len(grid[y]):
                    return grid[y][x]
                return None
            placed = over.items() if over else ((xy, grid[xy[1]][xy[0]]) for xy in
                                                ((x, y) for y in range(len(grid)) for x in range(len(grid[y]))))
            for (x, y), tid in placed:
                front = tiles.get(at(x, y + 1))
                if tid in short and m.get('kind') == 'interior' and front and front['walk']:
                    line = (f'{mid} ({x}, {y}) {tid}: its feet are {short[tid]} px above the front of its cell, '
                            f'so one stops before touching it')
                    if line not in high.setdefault((mid, tid), []):
                        high[mid, tid].append(line)
                if tid not in reach:
                    continue
                for dx, px in sorted(reach[tid].items()):
                    beside = at(x + dx, y)
                    if beside in FOOT:
                        continue
                    key = (mid, tid)
                    found.setdefault(key, []).append(
                        f'{mid} ({x}, {y}) {tid}{"" if label == "grid" else ", " + label}: its base spills '
                        f'{px} px onto ({x + dx}, {y}), which is {beside or "off the map"}, not its foot')
    for tid in ENGINE:
        for dx, px in sorted(reach.get(tid, {}).items()):
            found.setdefault(('engine', tid), []).append(
                f'{tid} (stood by the engine on one cell): its base spills {px} px onto the cell at {dx:+d}')

    faults = list(gaps(sprites, tiles))
    faults += [line for (where, tid), lines in sorted(found.items()) if tid not in EXCUSED for line in lines]
    faults += [line for (where, tid), lines in sorted(high.items()) if tid not in RAISED for line in lines]
    notes = [f'note: {tid} is excused ({why}), but its base no longer spills: take it out of EXCUSED'
             for tid, why in sorted(EXCUSED.items()) if not any(t == tid for (_, t) in found)]
    notes += [f'note: {tid} is in RAISED ({why}), but no room needs it there: take it out'
              for tid, why in sorted(RAISED.items()) if not any(t == tid for (_, t) in high)]
    return faults, notes


def report(root):
    """Every spill found, excused or not, for a person to read."""
    saved, raised = dict(EXCUSED), dict(RAISED)
    EXCUSED.clear()
    RAISED.clear()
    try:
        return check(root)[0]
    finally:
        EXCUSED.update(saved)
        RAISED.update(raised)


if __name__ == '__main__':
    import common
    for line in report(common.ROOT):
        print(line)
