"""The coffin of a fallen companion, carried behind the party: shut and lying down in the world, seen
from the four sides (20x22, like a person, so it follows in line), open and empty with the lid
leaning behind it, and the icon of the party panel (8x8).

The ribbon is the only part drawn in `R`: the engine turns that key into the companion's colour, so
nothing else here may use it.

Standard library only."""
from common import sprite_text

PROPS = 'assets/sprites/characters/props.sprite'
ICONS = 'assets/sprites/ui/icons.sprite'

DOWN = ['....................',
        '.......mmmmmm.......',
        '......mnnnnnnm......',
        '.....mnUuuuuUnm.....',
        '.....mnuUUUUuum.....',
        '....mnUuUUUUuUnm....',
        '....mnuUUUUUUuum....',
        '...mnURRUUUURRUnm...',
        '...mRRRuRRRRuRRRm...',
        '...mRRRuRRRRuRRRm...',
        '...mmnRRUUUURRumm...',
        '...munuUUUUUUuuum...',
        '...munuUUUUUUuuum...',
        '....mnUuUUUUuUum....',
        '....mmnuUUUUuumm....',
        '....munuUUUUuuum....',
        '....munuuuuuuuum....',
        '.....mnUUUUUUum.....',
        '.....mmmmmmmmmm.....',
        '.....muuuuuuuum.....',
        '.....muuuuuuuum.....',
        '......mmmmmmmm......']

UP = ['....................',
      '.......mmmmmm.......',
      '......mnnnnnnm......',
      '......mnuuuuum......',
      '.....mnUuUUuUnm.....',
      '.....mnuUUUUuum.....',
      '.....mnuUUUUuum.....',
      '.....mnuUUUUuum.....',
      '....mnUuUUUUuUnm....',
      '....mnuUUUUUUuum....',
      '....mnuUUUUUUuum....',
      '....mnRRUUUURRum....',
      '...mRRRuRRRRuRRRm...',
      '...mRRRuRRRRuRRRm...',
      '...mnURRUUUURRUum...',
      '...mmnuUUUUUUuumm...',
      '...munUuuuuuuUuum...',
      '...mumnUUUUUUumum...',
      '....mummmmmmmmum....',
      '....muuuuuuuuuum....',
      '.....muuuuuuuum.....',
      '......mmmmmmmm......']

LEFT = ['....................',
        '....................',
        '....................',
        '....................',
        '....................',
        '....................',
        '....................',
        '....................',
        '..........mmmm......',
        '......mmmmnRRnmmm...',
        '...mmmnnRRURRURRnm..',
        '..mnnnUuRuRRRRuRum..',
        '..mnuuuURuRRRRuRum..',
        '..mnuuuURRURRURRum..',
        '..mnUUUuuuuRRuuuum..',
        '..mmmmnUUUURRUUUum..',
        '..muuummmmnRRummmm..',
        '..muuuuuuumRRmuuum..',
        '...mmmuuuuuRRuuuum..',
        '......mmmmuRRummm...',
        '..........mmmm......',
        '....................']

OPEN = ['....................',
        '....................',
        '...........mmmmmm...',
        '.....mmmmmmnnnnnnm..',
        '....mnnnnnnmuuuuUnm.',
        '...mnuuuuuunmUUUuum.',
        '...mnuuuuuuumUUUuUnm',
        '..mnuuuuuuuunmUUUuum',
        '..mnuKKKKKKuumUUUuum',
        '.mnuuKKKKKKuunmRRRRm',
        '.mnuKKKKKKKKuumRRRRm',
        '.mnuKKKKKKKKuumUUuum',
        '.mmnKKKKKKKKummUUuum',
        '.munKKKKKKKKuumUUuum',
        '.munKKKKKKKKuumUuUum',
        '..mnKKKKKKKKumUUuumm',
        '..mmnKKKKKKummUUuum.',
        '..munUUUUUUuumuuuum.',
        '..mummmmmmmmumUUUum.',
        '...muuuuuuuummmmmmm.',
        '...muuuuuuuummmmmm..',
        '....mmmmmmmm........']

ICON = ['..mmmm..',
        '.mnUUum.',
        'mnUUUUum',
        'mRRRRRRm',
        '.mnUUum.',
        '.mnUUum.',
        '.muuuum.',
        '..mmmm..']


def sprites():
    grid = lambda rows: [list(r) for r in rows]
    frames = [('down_0', grid(DOWN)), ('up_0', grid(UP)), ('left_0', grid(LEFT)),
              ('right_0', [r[::-1] for r in grid(LEFT)]), ('open', grid(OPEN))]
    return [(PROPS, sprite_text('coffin', 20, 22, frames,
                                'What the party carries, at the size of a person. coffin: a fallen companion, its ribbon\n'
                                'in their colour (the only R). Drawn by tools/art/coffin.py.')),
            (ICONS, sprite_text('icon_coffin', 8, 8, [('base', grid(ICON))]))]
