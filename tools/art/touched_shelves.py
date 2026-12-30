"""Furniture that somebody has already looked through, plain to see from across the room. Nothing is
ever added: what opens is left wide open on the dark inside, and what does not open has lost about two
thirds of what it held, a few things left here and there on bare shelves. Each `<name>_touched` stands
on the feet of `<name>` and has its size; the wardrobe is wider by the thickness of its doors.

  dresser_low           two drawers pulled out, dark inside
  wardrobe_wall         both doors wide open, one thing left hanging
  bookshelf, bookshelf_full, bookshelf_wall   a few books left (none on the top of the full one: Gran's
                        books on the runes were there)
  shelf_pantry_full     a bottle, a crock and a small sack
  shelf_toys            the wooden heron and a block
  salve_shelf           three jars out of nine
  helmet_shelf          two helmets out of four, alike

Standard library only."""
from common import grid, sprite_text
from furnish import dresser_tall
from homes import wardrobe_wall
from lakethings import helmet_shelf, salve_shelf
from rare import read
from rooms import put, rect, shelf_goods

TOWN = 'assets/sprites/tiles/town.sprite'
ROOMS = 'assets/sprites/tiles/rooms.sprite'
LAKE = 'assets/sprites/tiles/lakethings.sprite'
HOMES = 'assets/sprites/tiles/homes.sprite'


def take(g, *places):
    """Where things stood, (x0, y0, x1, y1) each, the bare back of the shelf now."""
    for place in places:
        rect(g, *place, 'u')
    return g


def bookshelf(name, *places):
    """A bookshelf of town.sprite with the books in `places` gone."""
    return take([list(r) for r in dict(read(TOWN, name)[2])['base']], *places)


def dresser():
    g = [list(r) for r in dresser_tall(candle=False)]
    y = next(y for y in range(len(g)) if g[y][6] == 'Y') - 1          # the first drawer
    for top in (y - 1, y + 6):                                       # the dark, then the front pulled out to us
        rect(g, 1, top, 11, top + 2, 'K')
        rect(g, 0, top + 3, 12, top + 6, 'm'); rect(g, 1, top + 3, 11, top + 3, 'S'); rect(g, 1, top + 4, 11, top + 5, 'n')
        put(g, 6, top + 5, 'Y'); put(g, 7, top + 5, 'Y')
    return g


def wardrobe():
    """20x40: a door turned to us on each side, the dark and one shirt between them."""
    old = wardrobe_wall()
    g = [['.', '.'] + r + ['.', '.'] for r in old]
    foot = max(y for y in range(len(old)) if old[y][9] not in 'm.') - 1
    top = foot - 24
    rect(g, 4, top, 15, foot, 'K'); rect(g, 4, top + 2, 15, top + 2, 'U')      # the inside and its rail
    rect(g, 11, top + 3, 13, top + 14, 'B'); rect(g, 11, top + 3, 11, top + 14, 'c'); rect(g, 13, top + 3, 13, top + 14, 'b')
    for x, edge in ((0, 0), (16, 19)):                               # the doors
        rect(g, x, top - 1, x + 3, foot + 1, 'n'); rect(g, x, top - 1, x + 3, top - 1, 'S')
        rect(g, edge, top - 1, edge, foot + 1, 'm'); rect(g, x, top - 2, x + 3, top - 2, 'm'); rect(g, x, foot + 2, x + 3, foot + 2, 'm')
        inner = 3 if x == 0 else 16
        rect(g, inner, top - 1, inner, foot + 1, 'U')
    return g


def sprites():
    out = []

    def one(path, name, g, what):
        out.append((path, sprite_text(f'{name}_touched', len(g[0]), len(g), [('base', g)], what)))
    plain = ((5, 4, 13, 7), (3, 10, 10, 13), (3, 16, 6, 19))
    one(TOWN, 'bookshelf', bookshelf('bookshelf', *plain), 'The same shelf, a few books left.')
    one(TOWN, 'bookshelf_full', bookshelf('bookshelf_full', (3, 4, 13, 7), (6, 10, 10, 13), (3, 16, 9, 19)), 'The same shelf, its top bare, a few books left lower down.')
    worn = bookshelf('bookshelf', (5, 4, 13, 7), (3, 10, 5, 13), (9, 10, 13, 13), (3, 16, 9, 19))      # one in the middle, read more than the others
    one(TOWN, 'bookshelf_wall', grid(16, 32 - len(worn)) + worn, 'The same against the back wall, a book left in the middle.')
    one(TOWN, 'dresser_low', dresser(), 'The same chest of drawers, two of them pulled out, dark inside.')
    one(HOMES, 'wardrobe_wall', wardrobe(), 'The same wardrobe, its doors wide open.')
    one(ROOMS, 'shelf_pantry_full', take(shelf_goods('pantry_full'), (3, 5, 9, 11), (6, 14, 13, 19), (2, 22, 6, 27), (11, 22, 13, 27)),
        'The same shelf, a bottle, a crock and a sack left.')
    one(ROOMS, 'shelf_toys', take(shelf_goods('toys'), (2, 5, 13, 11), (2, 14, 8, 19), (2, 22, 6, 27)), 'The same shelf, the heron and a block left.')
    one(LAKE, 'salve_shelf', take(salve_shelf(), (2, 5, 9, 10), (6, 13, 13, 18), (2, 21, 5, 26), (10, 21, 13, 26)), 'The same shelf, three jars left.')
    one(LAKE, 'helmet_shelf', take(helmet_shelf(), (1, 5, 7, 11), (8, 14, 14, 22)), 'The same shelf, two helmets left, alike.')
    return out
