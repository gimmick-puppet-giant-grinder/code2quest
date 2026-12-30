//! Maps drawn in layers (the contract is "Maps in layers" in docs/ART_GUIDE.md):
//!
//! 1. Ground, pixel by pixel. Where two kinds of ground meet, the border lies on the edge of
//!    the cells and turns only at right angles: the higher ground spills a few pixels over the
//!    lower, raggedly, its outer corners rounded off and its inner corners filled in a little,
//!    with a broken rim or a bank of stones along it; water gets lapping foam. Variants and
//!    small decals break up large areas.
//! 2. Floors walked on (bridges, docks), flat on the ground and under everything else.
//! 3. Structures (walls, doors, fences), joined to their neighbours, and the shadows
//!    buildings cast.
//! 4. Objects, roofs and people together, sorted by where their feet are, each object with a
//!    soft shadow at its base. A roof stands at the foot of its walls, so whoever walks
//!    behind a house is hidden by it.

use crate::content::{
    Anim, Autotile, Bank, Content, Forest, Inset, Layer, MapKind, TileDef, Unshaded,
};
use crate::field::Field;
use crate::render::sprite::Frame;
use crate::render::{Art, Canvas, DrawOpts, Look, Palette, Rgb, Sprite};
use crate::ui::INK;
use std::cell::{Cell, OnceCell};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

pub const TILE: i32 = crate::field::TILE;
/// A quarter of a cell: the ground is painted in squares this wide.
const HALF: i32 = TILE / 2;

/// How far the shadow of a building with `wall_shadow` falls to the right of its sprite, in
/// pixels (the light comes from the top left). It starts on the line where the wall meets the
/// ground and never comes down past it, so nothing dark lies before the front.
pub const BUILDING_SHADOW: i32 = 8;

/// In a village, how many rows of ground before the front of a building stay lit whatever stands
/// beside it, and how wide a sprite is to count as one: nets, racks and oars are narrower.
const LIT_FRONT: i32 = 5;
const BUILDING_WIDTH: usize = 40;

/// The shadow of a building of a village is its outline laid on the ground, from the foot of its
/// wall up and to the right, half as long as the building is tall. A roof leans back, by this
/// share of the width, and counts for nothing: a cottage's is short, a tower's long. Half of
/// that is how far back the building's own depth shades.
const ROOF_DEPTH: (i32, i32) = (2, 5);
/// The shortest and the longest such a shadow is, in pixels. Only the lighthouse has the longest:
/// it narrows to the top, so some 64 of them show past its wall.
const LONG_SHADOW: (i32, i32) = (12, 88);
/// The most that the foot of a building's front rises from a column to the next, tufts and stones
/// about it included. Where it rises more the front ends, and eaves or a sign begin.
const FOOT_STEP: i32 = 10;
/// How many columns to either side tell where the front stands at one, past tufts and stones.
const FOOT_NEAR: i32 = 6;
/// As wide as an alley between two buildings side by side may be for the shadow of the first to
/// fill it, from its foot to its top.
const ALLEY: i32 = 20;
/// The narrowest strip of it worth drawing, where water or a scarp that rises cuts it at
/// the wall.
const SHADOW_STRIP: i32 = 4;
/// How wide its far edge fades, in dots, at the top of the building; at the foot it is sharp. A
/// third of a short shadow at most.
/// With 0 it is sharp all round, and one tone.
const SOFT_EDGE: i32 = 9;
/// How high grass climbs the foot of a building, in pixels, and how many of its last columns to
/// the right, beside its shadow, keep it low.
const CLIMB: i32 = 5;
const LOW_GRASS: i32 = 9;
/// How much darker the wall is on its last pixel over grass or earth.
const CONTACT: f32 = 0.25;

/// How dark shadows are: the shadow of anything, and that of a building close to its wall.
pub const SHADE: [f32; 2] = [0.35, 0.46];
/// In the mask of shadows, one that lies on the ground alone and never on water: as dark as the
/// first of `SHADE`.
const CAST: u8 = 3;

/// The light outdoors at a moment: it always comes from the left, as everything is drawn, and
/// by its height shadows are long or short.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// How far the shadow of a thing falls for each pixel of its height, up and to the right.
    pub reach: f32,
    /// How dark shadows are, of the darkest (1).
    pub dark: f32,
}

impl Sun {
    /// The light of a map with no hour of its own.
    pub const PLAIN: Sun = Sun {
        reach: 0.5,
        dark: 1.0,
    };
    const NOON: Sun = Sun {
        reach: 0.3,
        dark: 1.0,
    };
    /// As it rises and sets.
    const LOW: Sun = Sun {
        reach: 0.95,
        dark: 0.75,
    };
    /// The moon, all night long.
    const MOON: Sun = Sun {
        reach: 0.5,
        dark: 0.45,
    };
    /// Shadows move once in so many minutes of the game's clock: a pixel or two each time.
    pub const EVERY: u64 = 5;

    /// The light at `minute` of the day (0 is midnight): shadows shorten from sunrise to noon
    /// and lengthen to sunset, and in the hours about them pass into the faint ones of the moon.
    pub fn at(minute: u64) -> Sun {
        let minute = minute % (24 * 60) / Self::EVERY * Self::EVERY;
        let (from, to, start, end) = match minute {
            270..330 => (Self::MOON, Self::LOW, 270, 330),
            330..720 => (Self::LOW, Self::NOON, 330, 720),
            720..1140 => (Self::NOON, Self::LOW, 720, 1140),
            1140..1200 => (Self::LOW, Self::MOON, 1140, 1200),
            _ => return Self::MOON,
        };
        let t = super::ease((minute - start) as f32 / (end - start) as f32);
        Sun {
            reach: from.reach + (to.reach - from.reach) * t,
            dark: from.dark + (to.dark - from.dark) * t,
        }
    }

    /// A length that is right for the plain light, in this one.
    fn stretch(self, long: i32) -> i32 {
        (long as f32 * self.reach / Self::PLAIN.reach).round() as i32
    }
}

/// The furthest the shadow of a piece of furniture falls, right and down.
const FURNITURE_SHADOW: (i32, i32) = (8, 5);

/// How far the shadow of a sprite with `wall_shadow`, as tall as `height`, falls on a map of
/// `kind`, right and down. Outdoors always `BUILDING_SHADOW` to the right. Indoors the
/// furniture is small and close together: the full shift from four cells up, and less for
/// less, an eighth of the height to the right and a twelfth down. A chair or a keg one cell
/// tall casts its shadow two pixels right and one down, close under it, not a block beside it
/// half its width.
pub fn building_shadow(kind: MapKind, height: usize) -> (i32, i32) {
    if kind != MapKind::Interior {
        return (BUILDING_SHADOW, 0);
    }
    let (sx, sy) = FURNITURE_SHADOW;
    let h = height as i32;
    ((h / 8).min(sx), (h / 12).min(sy))
}

/// A stable pseudo-random number for a place (`a`, `b`) and a purpose (`seed`): the same
/// inputs always give the same number, so decorations stay put between frames.
pub fn mix(a: i64, b: i64, seed: u64) -> u64 {
    let mut z = (a as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(seed.wrapping_mul(0x1656_67B1_9E37_79F9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth value noise in -1..1 along a line of the grid, at `t` pixels along it, on a
/// lattice of `step` pixels: a different run of values for each `line` and `seed`.
fn noise(t: i32, step: i32, line: i32, seed: u64) -> f32 {
    let i = t.div_euclid(step);
    let f = (t.rem_euclid(step) as f32 + 0.5) / step as f32;
    let f = f * f * (3.0 - 2.0 * f);
    let n = |a: i32| unit(mix(a as i64, line as i64, seed));
    (n(i) * (1.0 - f) + n(i + 1) * f) * 2.0 - 1.0
}

// The sizes below, in pixels, follow what was measured on the reference picture of the
// terrain (one of its cells to one of ours, 2026-12-23).

/// How far higher ground spills over lower past the edge of its cells: from 0 to `SPILL_MAX`
/// pixels, in tufts 2 to 4 pixels wide. `SPILL` on average, give or take up to `SPILL_CELL`
/// from one cell to the next, so a long edge reads ragged from afar too, and `SPILL_FINE`
/// from one tuft to the next: wide enough that a straight edge goes 1, 2 and 3 pixels deep
/// in about equal stretches, now and then none.
const SPILL: f32 = 1.75;
const SPILL_CELL: f32 = 0.5;
const SPILL_FINE: f32 = 1.5;
const SPILL_MAX: f32 = 3.0;
/// Over water the shore waves instead: `SHORE.0` give or take `SHORE.1`, a crest every 8 to
/// 16 pixels, 3 to 6 pixels from crest to trough.
const SHORE: (f32, f32) = (2.25, 2.25);
/// The radius an outer corner of a ground is rounded off with, and an inner corner filled
/// in with, before the spill. The spill widens the one and narrows the other, so both come
/// out rounded about alike, 6 or 7 pixels: the corner of the lower ground loses 2 or 3
/// pixels across its slant, never a sharp right angle.
const OUTER: f32 = 4.5;
const INNER: f32 = 8.0;
/// The rim in a ground's `edge` colour along the outside of where it spills: in patches,
/// about half of the edge, up to twice this wide, never an unbroken line.
const RIM: f32 = 1.3;
/// Foam on the water along the shore: `FOAM.0` pixels of solid foam, give or take `FOAM.1`
/// as it comes and goes, then `FOAM.2` of foam broken up in a dither, 4 to 7 in all.
const FOAM: (f32, f32, f32) = (2.5, 0.5, 3.0);
/// Water a party walks through (a flooded square, `water` and `walk` both) has a lighter
/// foam: the solid foam alone, no dither past it, and none at all
/// where the noise along the shore, on a lattice of `WADE.0` pixels and in bands of
/// `WADE.1`, is below `WADE.2`: about half the shore, still from frame to frame, so
/// a small pool is not ringed by an unbroken line.
const WADE: (i32, i32, f32) = (6, 12, -0.1);
/// A ground with a bank (`TileDef::bank`) does not spill: it stops `BANK_IN` pixels inside
/// the edge of its cells, and the stones of the bank have their middles from `BANK.0` to
/// `BANK.1` pixels from that edge (negative inside): the row of blocks of `STONE` pixels
/// along the inside of the edge, so they sit in a line on it, the ground on either side
/// showing between them.
const BANK_IN: f32 = -2.0;
const BANK: (f32, f32) = (-4.0, 0.0);
/// Stones: one in each `STONE` by `STONE` block of pixels, somewhere in it, round, with a
/// radius from `STONE_R.0` to `STONE_R.1` pixels, side by side with a darker joint between.
const STONE: i32 = 4;
const STONE_R: (f32, f32) = (1.9, 2.7);
/// The side of a cell with an `inset` shows its neighbour's ground in a strip this many
/// pixels wide.
pub const INSET: i32 = 3;
/// The shade east of a scarp, from its wall on: how many in sixteen pixels of each column are
/// in it, the strip of the `inset` and one more whole, then thinning out.
pub const SCARP_SHADE: [i32; 7] = [16, 16, 16, 16, 12, 8, 4];
/// Beside the face at a scarp's south end the shade thins out down to nothing at this row of
/// the face's last cell.
const SCARP_SHADE_END: i32 = 13;
/// Under the scarp's north corner the shade opens aslant: its first column starts at this row
/// of the cell, each of the others one lower.
const SCARP_SHADE_START: i32 = 3;
/// The rows under a face that its own shade (`scarp_shade`) darkens.
const FACE_SHADE: i32 = 4;
/// The order in which four pixels one under the other fill, each column a row further on than
/// the one before, so every column has its own share.
const DITHER: [i32; 4] = [0, 8, 4, 12];

/// Signed distance in pixels from a point (`dx`, `dy`) away from a corner of the cells to the
/// ground covering `cells` of the four that meet there (bit 0 the top left, 1 the top right,
/// 2 the bottom left, 3 the bottom right), negative inside. Two cells side by side give a
/// straight edge on the cells' edge; one cell alone a corner rounded off with `OUTER`; three
/// a corner filled in with `INNER`; two across the corner, the two corners apart.
fn cover(cells: u8, dx: f32, dy: f32) -> f32 {
    match cells {
        0 => f32::MAX,
        0b1111 => f32::MIN,
        0b0011 => dy,
        0b1100 => -dy,
        0b0101 => dx,
        0b1010 => -dx,
        0b1001 => quadrant(0, dx, dy, OUTER).min(quadrant(3, dx, dy, OUTER)),
        0b0110 => quadrant(1, dx, dy, OUTER).min(quadrant(2, dx, dy, OUTER)),
        c if c.count_ones() == 1 => quadrant(c.trailing_zeros(), dx, dy, OUTER),
        c => -quadrant((!c & 0b1111).trailing_zeros(), dx, dy, INNER),
    }
}

/// Signed distance from (`dx`, `dy`) to one of the four cells round a corner (0 the top left,
/// 1 the top right, 2 the bottom left, 3 the bottom right), its corner at the meeting point
/// rounded with radius `r`.
fn quadrant(q: u32, dx: f32, dy: f32, r: f32) -> f32 {
    let u = if q & 1 == 1 { dx } else { -dx };
    let v = if q & 2 == 2 { dy } else { -dy };
    let (a, b) = (r - u, r - v);
    a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r
}

/// The grounds round one corner of the cells, from the four cells that meet there, one for
/// each terrain, highest priority first (ties in the order met: top left, top right, bottom
/// left, bottom right): a tile of that terrain and which of the four cells it covers (the bits
/// of `cover`). `x`, `y`: the corner's world pixel.
struct Corner {
    x: i32,
    y: i32,
    grounds: [(usize, u8); 4],
    n: usize,
    /// The colours of a bank of stones, dark to light, and of foam (cream, ice), looked up
    /// the first time a pixel shows them.
    stones: OnceCell<[Rgb; 4]>,
    foam: OnceCell<[Rgb; 2]>,
    /// The stones of a bank round it, worked out the first time a pixel is near one.
    lattice: OnceCell<Box<Lattice>>,
}

/// The stone in the block of `STONE` pixels (`gx`, `gy`): its middle, somewhere in the block,
/// its radius and a number for it.
fn stone_at(gx: i32, gy: i32) -> (f32, f32, f32, u64) {
    let h = mix(gx as i64, gy as i64, 23);
    let span = (STONE - 1) as f32;
    let mx = (gx * STONE) as f32 + 0.5 + unit(h) * span;
    let my = (gy * STONE) as f32 + 0.5 + unit(h << 24) * span;
    let r = STONE_R.0 + (STONE_R.1 - STONE_R.0) * unit(h << 12);
    (mx, my, r, h)
}

/// Blocks of stones along a side of the lattice round a corner: those over its 16 by 16
/// pixels and one more all round, so each pixel there finds the nine nearest its own.
const LATTICE: i32 = TILE / STONE + 2;

/// The stones round a corner, worked out once for all its pixels near a bank: from block
/// (`ox`, `oy`), row by row; and for each, once asked, whether it is one of the bank of a
/// terrain.
struct Lattice {
    ox: i32,
    oy: i32,
    stones: [(f32, f32, f32, u64); (LATTICE * LATTICE) as usize],
    banked: [Cell<Option<(usize, bool)>>; (LATTICE * LATTICE) as usize],
}

impl Lattice {
    fn new(x: i32, y: i32) -> Self {
        let (ox, oy) = (
            (x - TILE / 2).div_euclid(STONE) - 1,
            (y - TILE / 2).div_euclid(STONE) - 1,
        );
        Self {
            ox,
            oy,
            stones: std::array::from_fn(|i| {
                let i = i as i32;
                stone_at(ox + i % LATTICE, oy + i / LATTICE)
            }),
            banked: std::array::from_fn(|_| Cell::new(None)),
        }
    }

    /// The stone nearest the world pixel (`wx`, `wy`): which, its middle, radius and number,
    /// the same for every pixel of it, and whether the pixel is on the joint with the next
    /// nearest stone.
    fn nearest(&self, wx: i32, wy: i32) -> (usize, (f32, f32, f32, u64), bool) {
        let (px, py) = (wx as f32 + 0.5, wy as f32 + 0.5);
        let (ix, iy) = (wx.div_euclid(STONE), wy.div_euclid(STONE));
        let mut best = (f32::MAX, 0);
        let mut next = f32::MAX;
        for gy in iy - 1..=iy + 1 {
            for gx in ix - 1..=ix + 1 {
                let (x, y) = (gx - self.ox, gy - self.oy);
                debug_assert!((0..LATTICE).contains(&x) && (0..LATTICE).contains(&y));
                let i = (y * LATTICE + x) as usize;
                let (mx, my, _, _) = self.stones[i];
                let d = (px - mx).hypot(py - my);
                if d < best.0 {
                    next = best.0;
                    best = (d, i);
                } else if d < next {
                    next = d;
                }
            }
        }
        (best.1, self.stones[best.1], next - best.0 < 0.7)
    }
}

/// What a pixel near a corner of the cells shows, by the index of a ground in its `Corner`.
enum Show {
    Ground(usize),
    /// The rim in that ground's `edge` colour.
    Rim(usize),
    /// A stone of that ground's bank, where in the stone the pixel is (from its middle, as a
    /// share of its radius) and a number for the stone; none on the joint with the next.
    Bank(Bank, f32, f32, Option<u64>),
    /// The lowest ground, this many pixels from where the others end (for the foam).
    Shore(f32),
}

/// What a pixel near a corner of the cells shows, as far as it holds whatever the time: the
/// same at every frame, by day and by night. The colours, the frames of the textures and
/// the foam coming and going are the moment's (see `Painter::tint`).
#[derive(Clone, Copy)]
enum Seen {
    /// That ground's texture.
    Ground(u8),
    /// That ground's rim.
    Rim(u8),
    /// A stone of a bank, in one of its four tones, dark to light (0 the joint).
    Stone(u8),
    /// The lowest ground, this many pixels from where the others end.
    Shore(f32),
}

impl Seen {
    /// The look as one byte, and the distance of a shore (else 0).
    fn pack(self) -> (u8, f32) {
        match self {
            Seen::Ground(k) => (k, 0.0),
            Seen::Rim(k) => (4 + k, 0.0),
            Seen::Stone(t) => (8 + t, 0.0),
            Seen::Shore(gap) => (12, gap),
        }
    }

    fn unpack(code: u8, gap: f32) -> Seen {
        match code {
            0..4 => Seen::Ground(code),
            4..8 => Seen::Rim(code - 4),
            8..12 => Seen::Stone(code - 8),
            _ => Seen::Shore(gap),
        }
    }
}

/// The ground of one map worked out once, a quarter of a cell at a time as it comes into
/// view, for `Painter::paint_ground_with`: which quarters are one texture, and what each
/// pixel of the others shows (`Seen`). The colours are not kept: they follow the time of day,
/// the frames of the textures and the foam the clock. It holds while the field's tiles stay
/// the same (`Field::generation`): a new map, or a patch laid or lifted, starts it afresh.
#[derive(Default)]
pub struct GroundCache {
    generation: u64,
    /// Quarters across the map, and down.
    size: (i32, i32),
    quarters: Vec<Quarter>,
    /// The quarters at a border, by `Quarter::Mixed`.
    mixed: Vec<Mixed>,
    /// The long shadows of the buildings that came into view, by their cell.
    shadows: BTreeMap<(i32, i32), LongShadow>,
    /// What grows or is heaped at the foot of the same buildings.
    footings: BTreeMap<(i32, i32), Vec<FootPixel>>,
    /// The shadows of all that is no building, by sprite and frame, in the light of `reach`.
    shapes: BTreeMap<String, BTreeMap<String, Shape>>,
    reach: f32,
}

/// What a sprite's frame lays on the ground: rows up from its foot, each with the columns
/// from and to which it is in shadow, counted from the sprite's left.
type Shape = Vec<(i32, i32, i32)>;

/// A world pixel at the foot of a building, over its sprite, and what it shows.
type FootPixel = (i32, i32, Foot);

#[derive(Clone, Copy)]
enum Foot {
    /// That ground's texture.
    Ground(usize),
    /// A colour of the palette.
    Ink(u8),
    /// The wall itself, a little darker: where it meets the ground.
    Contact,
}

/// The grass and the earth at the foot of one building, in the colours of the moment, drawn
/// over it and under whoever stands before it. None for a colour: what is there, a little
/// darker.
pub struct Footing {
    /// World y of the bottom of the building, for sorting among the items.
    feet: i32,
    pixels: Vec<(i32, i32, Option<Rgb>)>,
}

/// The hero at the door of the building on `cell`, `depth` of the way in (1: out of sight).
/// In front of the opening they only come nearer to it, and `who` is moved there; from the
/// threshold on they are inside, cut off by the sides and the top of the opening, darker the
/// farther in, and `who` is gone. The door stands open all the while.
pub fn in_doorway(
    art: &Art,
    pals: Palettes,
    (building, door): (&TileDef, &crate::content::Doorway),
    cell: (i32, i32),
    depth: f32,
    who: &mut Option<Item>,
) -> Option<Footing> {
    let (house, open) = (art.sprite(&building.sprite)?, art.sprite(&door.sprite)?);
    let feet = (cell.1 + 1) * TILE;
    let left = cell.0 * TILE + TILE / 2 - house.width as i32 / 2 + door.at.0;
    let top = feet - house.height as i32 + door.at.1;
    let sill = top + open.height as i32;
    let mut pixels: Vec<(i32, i32, Option<Rgb>)> = Vec::new();
    let opening = open.frame_or_first("base");
    for (i, px) in opening.pixels.iter().enumerate() {
        if let Some(px) = px {
            let (x, y) = ((i % open.width) as i32, (i / open.width) as i32);
            let colour = pals.scene.colors[usize::from(*px)];
            pixels.push((left + x, top + y, Some(colour)));
        }
    }
    if let Some(it) = who.as_mut()
        && let Some(sp) = art.sprite(&it.sprite)
    {
        let bottom = it.y + sp.height as i32;
        let up = ((bottom - top) as f32 * depth).round() as i32;
        it.y -= up;
        if let Some(shadow) = it.shadow.as_mut() {
            shadow.1 -= up;
        }
        let inside = sill - (bottom - up);
        if inside > 0 {
            let dark = (inside as f32 / open.height as f32).min(1.0) * 0.7;
            let frame = sp.frame_or_first(&it.frame);
            for p in &mut pixels {
                let (x, y) = (p.0 - it.x, p.1 - it.y);
                if x < 0 || y < 0 || x >= sp.width as i32 || y >= sp.height as i32 {
                    continue;
                }
                if let Some(px) = frame.pixels[y as usize * sp.width + x as usize] {
                    let to = it.recolor.iter().find(|(from, _)| *from == px);
                    let px = to.map_or(px, |(_, to)| *to);
                    p.2 = Some(pals.people.colors[usize::from(px)].lerp(INK, dark));
                }
            }
            *who = None;
        }
    }
    Some(Footing { feet, pixels })
}

/// The hero on the steps of `cell`, `near` of the way onto it and `depth` of the way along
/// them: `who` is moved there, or gone if a rail or the edge of the floor hides part of them,
/// and drawn only as far as that. Down a flight their feet are on one step after the other, and
/// they grow darker with each, as the steps do.
pub fn on_stair(
    art: &Art,
    pals: Palettes,
    stair: &crate::content::Stair,
    cell: (i32, i32),
    (near, depth): (f32, f32),
    who: &mut Option<Item>,
) -> Option<Footing> {
    let it = who.as_mut()?;
    let along = |by: i32| (by as f32 * depth).round() as i32;
    let across = along(stair.by.0);
    let (step, lower) = stair.tread(TILE / 2 + across);
    let down = if stair.treads.is_empty() {
        along(stair.by.1)
    } else {
        lower
    };
    let up = down + ((stair.foot - TILE) as f32 * near).round() as i32;
    let dark = step as f32 * 0.1;
    it.x += across;
    it.y += up;
    // On the way to the cell nothing but the rail is in front.
    let sill = stair.sill.filter(|_| depth > 0.0);
    if sill.is_none() && stair.rail.is_none() {
        if let Some(shadow) = it.shadow.as_mut() {
            shadow.0 += across;
            shadow.1 += up;
        }
        return None;
    }
    let (left, top) = (cell.0 * TILE, cell.1 * TILE);
    // The edge comes up to its place as the first step is taken.
    let sill = sill.map_or(i32::MAX, |s| top + TILE + along(s - TILE));
    // The rail starts past the post at the foot of the flight.
    const POST: i32 = 2;
    let edge = |x: i32| match stair.rail {
        Some((from, to)) if x >= left + POST => {
            sill.min(top + from + (to - from) * (x - left) / TILE)
        }
        _ => sill,
    };
    // Under the handrail, where no post stands.
    const HANDRAIL: i32 = 2;
    let between = |x: i32, y: i32| {
        stair.posts.is_some_and(|(first, every)| {
            y >= edge(x) + HANDRAIL && (x - left - first).rem_euclid(every) != 0
        })
    };
    let sp = art.sprite(&it.sprite)?;
    let pixels = (sp.frame_or_first(&it.frame).pixels.iter().enumerate())
        .filter_map(|(i, px)| {
            let (x, y) = (it.x + (i % sp.width) as i32, it.y + (i / sp.width) as i32);
            let px = (*px).filter(|_| y < edge(x) || between(x, y))?;
            let to = it.recolor.iter().find(|(from, _)| *from == px);
            let px = to.map_or(px, |(_, to)| *to);
            let colour = pals.people.colors[usize::from(px)];
            Some((x, y, Some(colour.lerp(INK, dark))))
        })
        .collect();
    // The steps go on in the cell below, up to the rail: the hero is on them, not under.
    let feet = it.feet + if stair.treads.is_empty() { 0 } else { TILE };
    *who = None;
    Some(Footing { feet, pixels })
}

/// The shadow of one building on the ground of its map: the world pixel of its top left, its
/// width, and how dark each pixel is, row by row (0 lit, else one more than `SHADE`'s index).
struct LongShadow {
    /// The light it was worked out in.
    reach: f32,
    x: i32,
    y: i32,
    width: usize,
    tones: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq)]
enum Quarter {
    /// Not in view since the tiles last changed.
    Unknown,
    /// Worked out at every frame: an inset strip runs through it, or its ground does not
    /// blend and is not a texture (see `Painter::paint_ground`).
    Live,
    /// All that ground tile's texture.
    Plain(usize),
    /// At a border: the index of its looks.
    Mixed(usize),
}

/// A quarter at a border: the grounds round its corner and the look of each of its pixels,
/// row by row, with the distance for those on a shore.
struct Mixed {
    grounds: [(usize, u8); 4],
    n: usize,
    looks: [u8; 64],
    gaps: Option<Box<[f32; 64]>>,
}

impl GroundCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget everything when the field's tiles are not those last worked out.
    fn follow(&mut self, field: &Field) {
        let size = (field.width * 2, field.height * 2);
        if self.generation != field.generation || self.size != size || self.quarters.is_empty() {
            self.generation = field.generation;
            self.size = size;
            self.quarters.clear();
            self.quarters
                .resize((size.0 * size.1).max(0) as usize, Quarter::Unknown);
            self.mixed.clear();
            self.shadows.clear();
            self.footings.clear();
        }
    }

    /// Where quarter (`qx`, `qy`) is kept, if it lies on the map.
    fn slot(&self, qx: i32, qy: i32) -> Option<usize> {
        ((0..self.size.0).contains(&qx) && (0..self.size.1).contains(&qy))
            .then(|| (qy * self.size.0 + qx) as usize)
    }

    /// How many quarters at a border it keeps.
    pub fn borders(&self) -> usize {
        self.mixed.len()
    }
}

/// What the renderer needs to know about each tile kind, looked up once per frame.
struct Kind<'a> {
    def: &'a TileDef,
    sprite: Option<&'a Sprite>,
    /// How `sprite` moves, from its `[anim]` table.
    anim: Option<&'a Anim>,
    terrain: usize,
    edge: Option<Rgb>,
    /// The rim is in the line ink: an outline (the edge of a wood's roof), drawn whole,
    /// where any other rim is ground showing through, in patches.
    outline: bool,
}

pub struct Painter<'a> {
    art: &'a Art,
    /// The map's biome palette, or the base: everything a painter draws is scenery.
    palette: &'a Palette,
    /// The same for tiles that give light: after dark they keep their warm colours.
    lit: &'a Palette,
    content: &'a Content,
    field: &'a Field,
    kinds: Vec<Kind<'a>>,
    /// Ground tile under each map tile, for the tiles in view (plus a margin): origin, width
    /// and the tiles row by row.
    grounds: (i32, i32, i32, Vec<Option<usize>>),
    frame: u64,
    /// Dusk, night and dawn: animations play their night frames.
    night: bool,
    sun: Sun,
    /// Some tile has an `inset`: without one, a cell's ground is the same for every pixel.
    insets: bool,
}

impl<'a> Painter<'a> {
    pub fn new(art: &'a Art, content: &'a Content, field: &'a Field, frame: u64) -> Self {
        let palette = art.scene_palette(field.biome.as_deref());
        Self::with(art, content, field, frame, palette, palette)
    }

    /// A painter for a moment outdoors: the scenery and its lights take `look`'s colours.
    pub fn new_at(
        art: &'a Art,
        content: &'a Content,
        field: &'a Field,
        frame: u64,
        look: &'a Look,
    ) -> Self {
        Self::with(art, content, field, frame, &look.scene, &look.lit)
    }

    fn with(
        art: &'a Art,
        content: &'a Content,
        field: &'a Field,
        frame: u64,
        palette: &'a Palette,
        lit: &'a Palette,
    ) -> Self {
        let mut names: Vec<String> = Vec::new();
        // An outline is told by the base colours, the same at any hour.
        let base = &art.palette;
        let ink = base.by_name("line-ink");
        let kinds = content
            .tiles
            .iter()
            .map(|def| {
                let name = def.terrain.clone().unwrap_or_else(|| def.id.clone());
                let terrain = match names.iter().position(|n| *n == name) {
                    Some(i) => i,
                    None => {
                        names.push(name);
                        names.len() - 1
                    }
                };
                let edge = def
                    .edge
                    .and_then(|k| palette.index(k))
                    .map(|i| palette.colors[i as usize]);
                let base_edge = def
                    .edge
                    .and_then(|k| base.index(k))
                    .map(|i| base.colors[i as usize]);
                Kind {
                    def,
                    sprite: art.sprite(&def.sprite),
                    anim: content.anims.get(&def.sprite),
                    terrain,
                    edge,
                    outline: base_edge.is_some() && base_edge == ink,
                }
            })
            .collect();
        let insets = content.tiles.iter().any(|d| d.inset != Inset::None);
        Painter {
            art,
            palette,
            lit,
            content,
            field,
            kinds,
            grounds: (0, 0, 0, Vec::new()),
            frame,
            night: false,
            sun: Sun::PLAIN,
            insets,
        }
    }

    /// Draw the night frames of animations: from dusk to dawn, when lamps and windows are lit.
    pub fn at_night(mut self, night: bool) -> Self {
        self.night = night;
        self
    }

    /// The light its shadows follow, outdoors.
    pub fn in_light(mut self, sun: Sun) -> Self {
        self.sun = sun;
        self
    }

    /// The palette scenery is drawn with on this map.
    pub fn palette(&self) -> &'a Palette {
        self.palette
    }

    /// The palettes for `paint_items`, with `people` for people and chests.
    pub fn palettes(&self, people: &'a Palette) -> Palettes<'a> {
        Palettes {
            scene: self.palette,
            lit: self.lit,
            people,
        }
    }

    fn kind(&self, idx: usize) -> &Kind<'a> {
        &self.kinds[idx]
    }

    fn tile(&self, tx: i32, ty: i32) -> Option<usize> {
        self.field.tile(tx, ty)
    }

    fn layer(&self, tx: i32, ty: i32) -> Option<Layer> {
        self.tile(tx, ty).map(|i| self.kind(i).def.layer)
    }

    /// Whether the cell is water, as its tile says.
    fn water(&self, tx: i32, ty: i32) -> bool {
        self.tile(tx, ty).is_some_and(|i| self.kind(i).def.water)
    }

    /// Work out the ground under every tile of a window.
    pub fn prepare(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (ox, oy, w) = (x0 - 2, y0 - 2, x1 - x0 + 5);
        let mut v = Vec::with_capacity((w * (y1 - y0 + 5)) as usize);
        for ty in oy..=(y1 + 2) {
            for tx in ox..=(x1 + 2) {
                v.push(self.infer_ground(tx, ty));
            }
        }
        self.grounds = (ox, oy, w, v);
    }

    fn infer_ground(&self, tx: i32, ty: i32) -> Option<usize> {
        self.field.ground_under(self.content, tx, ty)
    }

    fn ground(&self, tx: i32, ty: i32) -> Option<usize> {
        let (ox, oy, w, v) = &self.grounds;
        let (dx, dy) = (tx - ox, ty - oy);
        if dx >= 0
            && dy >= 0
            && dx < *w
            && let Some(g) = v.get((dy * w + dx) as usize)
        {
            return *g;
        }
        self.infer_ground(tx, ty)
    }

    /// The side of cell (`tx`, `ty`) its tile's `inset` is on: 1 east, -1 west, 0 none.
    fn inset(&self, tx: i32, ty: i32) -> i32 {
        if !self.insets {
            return 0;
        }
        match self.tile(tx, ty).map(|i| self.kind(i).def.inset) {
            Some(Inset::E) => 1,
            Some(Inset::W) => -1,
            _ => 0,
        }
    }

    /// The side of its cell whose inset strip the world pixel (`wx`, `wy`) lies in: 1 east,
    /// -1 west, 0 none.
    fn strip(&self, wx: i32, wy: i32) -> i32 {
        let (tx, ty) = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        let side = self.inset(tx, ty);
        let x = wx - tx * TILE;
        if (side == 1 && x >= TILE - INSET) || (side == -1 && x < INSET) {
            side
        } else {
            0
        }
    }

    /// The cell whose ground cell (`tx`, `ty`) has for the world pixel (`wx`, `wy`): its own,
    /// or, when its tile has an `inset`, its neighbour's on that side for the pixels beyond
    /// it and those in a strip on the same side of a cell of its column, so a run of them
    /// down a scarp is one strip of the lower ground, its edge inside the cells.
    fn source(&self, tx: i32, ty: i32, wx: i32, wy: i32) -> (i32, i32) {
        let side = self.inset(tx, ty);
        if side == 0 {
            return (tx, ty);
        }
        let col = wx.div_euclid(TILE);
        if col == tx + side || (col == tx && self.strip(wx, wy) == side) {
            (tx + side, ty)
        } else {
            (tx, ty)
        }
    }

    /// The ground of cell (`tx`, `ty`) for the world pixel (`wx`, `wy`) (see `source`).
    fn ground_for(&self, tx: i32, ty: i32, wx: i32, wy: i32) -> Option<usize> {
        let (x, y) = self.source(tx, ty, wx, wy);
        self.ground(x, y)
    }

    /// The frame a sprite with an `[anim]` table shows now at this cell; None for one
    /// without a table.
    pub fn anim_frame<'s>(
        &self,
        sp: &'s Sprite,
        tx: i32,
        ty: i32,
    ) -> Option<&'s crate::render::sprite::Frame> {
        let a = self.content.anims.get(&sp.name)?;
        Some(self.frame_of(sp, Some(a), tx, ty))
    }

    /// The frame of a sprite standing on tile (`tx`, `ty`): by its `[anim]` table, or else
    /// animation frames (`f…`) by time and other frames as variants by place.
    fn pick<'s>(&self, sp: &'s Sprite, tx: i32, ty: i32) -> &'s crate::render::sprite::Frame {
        self.frame_of(sp, self.content.anims.get(&sp.name), tx, ty)
    }

    fn frame_of<'s>(
        &self,
        sp: &'s Sprite,
        anim: Option<&Anim>,
        tx: i32,
        ty: i32,
    ) -> &'s crate::render::sprite::Frame {
        if let Some(a) = anim {
            if a.wind && !self.field.wind {
                return &sp.frames[a.still()];
            }
            let place = || mix(tx as i64, ty as i64, 41);
            return &sp.frames[a.frame(self.frame, self.night, place)];
        }
        let n = sp.frames.len();
        if n == 1 {
            return &sp.frames[0];
        }
        if sp.frames[0].name.starts_with('f') {
            // Slow and gentle: each frame holds for half a second.
            return &sp.frames[(self.frame / 15) as usize % n];
        }
        &sp.frames[mix(tx as i64, ty as i64, 11) as usize % n]
    }

    fn texel(&self, idx: usize, tx: i32, ty: i32, wx: i32, wy: i32) -> Rgb {
        let k = self.kind(idx);
        let Some(sp) = k.sprite else {
            return INK;
        };
        let f = self.frame_of(sp, k.anim, tx, ty);
        let x = wx.rem_euclid(sp.width as i32) as usize;
        let y = wy.rem_euclid(sp.height as i32) as usize;
        f.pixels[y * sp.width + x]
            .map(|i| self.palette.colors[i as usize])
            .unwrap_or(INK)
    }

    /// The colour of the ground at a world pixel.
    pub fn ground_px(&self, wx: i32, wy: i32) -> Rgb {
        let (x, y) = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        self.ground_of(self.source(x, y, wx, wy), wx, wy)
    }

    /// The colour of the ground at a world pixel, the ground of cell (`tx`, `ty`) its own.
    fn ground_of(&self, (tx, ty): (i32, i32), wx: i32, wy: i32) -> Rgb {
        match self.corner_of((tx, ty), wx, wy) {
            None => INK,
            Some((own, None)) => self.texel(own, tx, ty, wx, wy),
            Some((_, Some(corner))) => self.colour(&corner, wx, wy, |k| {
                self.texel(corner.grounds[k].0, tx, ty, wx, wy)
            }),
        }
    }

    /// The ground of cell (`tx`, `ty`) at a world pixel and, when it blends with others round
    /// the corner of the cells nearest the pixel, that corner; none for a cell without ground.
    fn corner_of(&self, (tx, ty): (i32, i32), wx: i32, wy: i32) -> Option<(usize, Option<Corner>)> {
        let own = self.ground(tx, ty)?;
        if !self.kind(own).def.blend {
            return Some((own, None));
        }
        let (cx, cy) = (
            (wx - TILE / 2).div_euclid(TILE),
            (wy - TILE / 2).div_euclid(TILE),
        );
        let corner = self.corner(own, cx, cy, (wx, wy));
        Some((own, (corner.n > 1).then_some(corner)))
    }

    /// For tests: the ground under a quarter, as the painter picks it.
    #[doc(hidden)]
    pub fn low_ground(&self, wx: i32, wy: i32) -> Option<usize> {
        let (x, y) = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        let (own, corner) = self.corner_of(self.source(x, y, wx, wy), wx, wy)?;
        Some(corner.map_or(own, |c| c.grounds[c.n - 1].0))
    }

    /// The grounds round the corner where cells (`cx`, `cy`) to (`cx + 1`, `cy + 1`) meet, for
    /// the world pixel (`wx`, `wy`) on ground `own`: a cell whose ground does not blend counts as
    /// `own`.
    fn corner(&self, own: usize, cx: i32, cy: i32, (wx, wy): (i32, i32)) -> Corner {
        let own_t = self.kind(own).terrain;
        let mut grounds = [(0usize, 0u8); 4];
        let mut terrains = [usize::MAX; 4];
        let mut n = 0;
        for (i, (x, y)) in [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)]
            .into_iter()
            .enumerate()
        {
            let t = self
                .ground_for(x, y, wx, wy)
                .filter(|t| self.kind(*t).def.blend)
                .unwrap_or(own);
            let terr = self.kind(t).terrain;
            match terrains[..n].iter().position(|&g| g == terr) {
                Some(k) => grounds[k].1 |= 1 << i,
                None => {
                    terrains[n] = terr;
                    grounds[n] = (if terr == own_t { own } else { t }, 1 << i);
                    n += 1;
                }
            }
        }
        grounds[..n].sort_by_key(|g| std::cmp::Reverse(self.kind(g.0).def.priority));
        Corner {
            x: (cx + 1) * TILE,
            y: (cy + 1) * TILE,
            grounds,
            n,
            stones: OnceCell::new(),
            foam: OnceCell::new(),
            lattice: OnceCell::new(),
        }
    }

    /// Which ground of `c` the world pixel (`wx`, `wy`) shows. The highest that reaches the
    /// pixel takes it: each reaches its own cells and spills a few pixels past their edge,
    /// by the noise of the place; the lowest takes what is left.
    fn show(&self, c: &Corner, wx: i32, wy: i32) -> Show {
        let (dx, dy) = ((wx - c.x) as f32 + 0.5, (wy - c.y) as f32 + 0.5);
        // The ground just above water, when the lowest here is water, has a shore instead.
        let shore = self.kind(c.grounds[c.n - 1].0).def.water;
        // Too far to reach the pixel, or to foam there: nothing to work out.
        let far = |over_water: bool| {
            if over_water {
                SHORE.0 + SHORE.1 + FOAM.0 + FOAM.1 + FOAM.2
            } else {
                SPILL_MAX
            }
        };
        // The spill and the width of the rim vary along the edge, a different run on each
        // line of the grid: the coarse noise has its lattice points on the middle of the
        // cells, so each cell's stretch of an edge spills its own depth, and the fine noise
        // makes the tufts. Never less than nothing: a ground covers its own cells up to
        // their edge.
        // Pixels go in pairs along the edge, so neither a tuft nor a patch of the rim is
        // ever a lone pixel. An outline is one pixel wide along the outside of the spill,
        // and down the side of each step in it, so it never breaks.
        let along = |t: i32, line: i32, over_water: bool, outline: bool| {
            let spill = |t: i32| {
                if over_water {
                    SHORE.0 + SHORE.1 * noise(t, 8, line, 10)
                } else {
                    (SPILL
                        + SPILL_CELL * noise(t + TILE / 2, TILE, line, 9)
                        + SPILL_FINE * noise(t, 3, line, 8))
                    .clamp(0.0, SPILL_MAX)
                }
            };
            let t = t & !1;
            let here = spill(t);
            let rim = if outline {
                here - spill(t - 2).min(spill(t + 2)).min(here) + 1.0
            } else {
                2.0 * RIM * noise(t, 3, line, 13)
            };
            (here, rim)
        };
        // How far a ground covering `cells` spills here, and how wide its rim is. Round a
        // corner both edges count, the one running east to west more on its side of the
        // slant, with a soft change across it so the tufts do not jump there.
        let spill_at = |cells: u8, over_water: bool, outline: bool| {
            let east_west = match cells {
                0b0011 | 0b1100 => 1.0,
                0b0101 | 0b1010 => 0.0,
                _ => ((dx.abs() - dy.abs()) / 4.0 + 0.5).clamp(0.0, 1.0),
            };
            if east_west == 1.0 {
                along(wx, c.y, over_water, outline)
            } else if east_west == 0.0 {
                along(wy, c.x, over_water, outline)
            } else {
                let ((s1, r1), (s0, r0)) = (
                    along(wx, c.y, over_water, outline),
                    along(wy, c.x, over_water, outline),
                );
                (
                    s1 * east_west + s0 * (1.0 - east_west),
                    r1 * east_west + r0 * (1.0 - east_west),
                )
            }
        };
        // Ground `k` reaching the pixel `d` from its cells: its rim, if it has one, along the
        // outside of the spill.
        let reach = |k: usize, d: f32, spill: f32, rim: f32| {
            if self.kind(c.grounds[k].0).edge.is_some() && d > spill - rim {
                Show::Rim(k)
            } else {
                Show::Ground(k)
            }
        };
        let mut gap = f32::MAX;
        // The cells of the grounds above, that spill, met so far; how many; the nearest.
        let (mut union, mut spilling, mut near) = (0u8, 0, (f32::MAX, 0));
        for (k, &(tile, cells)) in c.grounds[..c.n - 1].iter().enumerate() {
            let d = cover(cells, dx, dy);
            let kind = self.kind(tile);
            if let Some(bank) = kind.def.bank {
                if d < BANK.1 + STONE_R.1 && d > BANK.0 - STONE_R.1 {
                    let lattice = c.lattice.get_or_init(|| Box::new(Lattice::new(c.x, c.y)));
                    let (i, (mx, my, r, h), joint) = lattice.nearest(wx, wy);
                    let (vx, vy) = (wx as f32 + 0.5 - mx, wy as f32 + 0.5 - my);
                    if vx.hypot(vy) < r && self.banked(lattice, i, kind.terrain) {
                        return Show::Bank(
                            bank,
                            vx / r,
                            vy / r,
                            if joint { None } else { Some(h) },
                        );
                    }
                }
                if d < BANK_IN {
                    return Show::Ground(k);
                }
                gap = gap.min(d - BANK_IN);
                continue;
            }
            if d < -2.0 * RIM {
                return Show::Ground(k);
            }
            // Water over water is one water: no shore, foam or rim between them, only the
            // ragged spill of the one into the other (a river's mouth into the sea).
            let wet = shore && kind.def.water;
            let over_water = shore && k == c.n - 2 && !wet;
            if d < far(over_water) {
                let (spill, rim) = spill_at(cells, over_water, kind.outline);
                if d < spill {
                    return if wet {
                        Show::Ground(k)
                    } else {
                        reach(k, d, spill, rim)
                    };
                }
                if !wet {
                    gap = gap.min(d - spill);
                }
            }
            // Two or more higher grounds round a lower one: the corner they make together is
            // rounded off or filled in as one ground's would be, its pixels going to the
            // nearest of them, so the lower ground never keeps a sharp corner between them.
            union |= cells;
            spilling += 1;
            if d < near.0 {
                near = (d, k);
            }
            if spilling > 1 {
                let du = cover(union, dx, dy);
                if du < near.0 && du < far(over_water) {
                    let nearest = self.kind(c.grounds[near.1].0);
                    let (spill, rim) = spill_at(union, over_water, nearest.outline);
                    let wet = shore && nearest.def.water;
                    if du < spill {
                        return if wet {
                            Show::Ground(near.1)
                        } else {
                            reach(near.1, du, spill, rim)
                        };
                    }
                    if !wet {
                        gap = gap.min(du - spill);
                    }
                }
            }
        }
        Show::Shore(gap)
    }

    /// Whether stone `i` of `lattice` is one of the bank of the ground of `terrain`, worked out
    /// once for each stone.
    fn banked(&self, lattice: &Lattice, i: usize, terrain: usize) -> bool {
        match lattice.banked[i].get() {
            Some((t, b)) if t == terrain => b,
            _ => {
                let (mx, my, _, _) = lattice.stones[i];
                let b = self.in_bank(terrain, mx, my);
                lattice.banked[i].set(Some((terrain, b)));
                b
            }
        }
    }

    /// Whether the stone with its middle at (`mx`, `my`) is one of the bank of the ground of
    /// `terrain`: worked out from the cells round the corner nearest that middle, so every
    /// pixel of the stone gets the same answer, whichever corner it lies nearest.
    fn in_bank(&self, terrain: usize, mx: f32, my: f32) -> bool {
        let half = (TILE / 2) as f32;
        let cx = ((mx - half) / TILE as f32).floor() as i32;
        let cy = ((my - half) / TILE as f32).floor() as i32;
        let mut cells = 0;
        for (i, (x, y)) in [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)]
            .into_iter()
            .enumerate()
        {
            if self
                .ground(x, y)
                .is_some_and(|t| self.kind(t).terrain == terrain)
            {
                cells |= 1 << i;
            }
        }
        let m = cover(
            cells,
            mx - ((cx + 1) * TILE) as f32,
            my - ((cy + 1) * TILE) as f32,
        );
        m > BANK.0 && m < BANK.1
    }

    /// The colour of the world pixel (`wx`, `wy`) near corner `c`, with `texel(k)` the colour
    /// of ground `k`'s texture there. Foam laps where water meets other ground.
    fn colour(&self, c: &Corner, wx: i32, wy: i32, texel: impl Fn(usize) -> Rgb) -> Rgb {
        self.tint(c, self.look(c, wx, wy), wx, wy, texel)
    }

    /// What the world pixel (`wx`, `wy`) near corner `c` shows, whatever the time.
    fn look(&self, c: &Corner, wx: i32, wy: i32) -> Seen {
        match self.show(c, wx, wy) {
            Show::Ground(k) => Seen::Ground(k as u8),
            Show::Rim(k) => Seen::Rim(k as u8),
            // The joint.
            Show::Bank(Bank::Stone, _, _, None) => Seen::Stone(0),
            Show::Bank(Bank::Stone, vx, vy, Some(h)) => {
                // Lit from the top left: light on that side of each stone, dark on the other.
                let base = 1 + u8::from(h % 3 == 0);
                let lit = vx + vy;
                Seen::Stone(if lit < -0.7 {
                    base + 1
                } else if lit > 0.6 {
                    base - 1
                } else {
                    base
                })
            }
            Show::Shore(gap) => Seen::Shore(gap),
        }
    }

    /// The colour of `look` at the world pixel (`wx`, `wy`) near corner `c` at this moment,
    /// with `texel(k)` the colour of ground `k`'s texture there.
    fn tint(&self, c: &Corner, look: Seen, wx: i32, wy: i32, texel: impl Fn(usize) -> Rgb) -> Rgb {
        match look {
            Seen::Ground(k) => texel(k as usize),
            Seen::Rim(k) => self.kind(c.grounds[k as usize].0).edge.unwrap_or(INK),
            Seen::Stone(t) => {
                let stones = c.stones.get_or_init(|| {
                    ["stone-2", "stone-3", "stone-4", "stone-5"].map(|s| self.palette.named(s))
                });
                stones[t as usize]
            }
            Seen::Shore(gap) => {
                let low = c.n - 1;
                let col = texel(low);
                let def = self.kind(c.grounds[low].0).def;
                if !def.water {
                    return col;
                }
                // Coming and going.
                let t = self.frame as f32 * 0.08 + wx as f32 * 0.3 + wy as f32 * 0.17;
                let solid = FOAM.0 + FOAM.1 * t.sin();
                if def.walk {
                    if gap >= solid
                        || noise(wx + wy, WADE.0, (wx - wy).div_euclid(WADE.1), 21) < WADE.2
                    {
                        return col;
                    }
                } else if gap >= solid + FOAM.2 || (gap >= solid && (wx + wy) % 2 == 0) {
                    return col;
                }
                let foam = c
                    .foam
                    .get_or_init(|| [self.palette.named("cream"), self.palette.named("ice")]);
                foam[usize::from(gap >= solid * 0.5)]
            }
        }
    }

    /// Ground for the whole canvas, a quarter of a tile at a time. Each pixel of a quarter
    /// lies nearest the same corner of the cells and is decided by the four cells that meet
    /// there (see `ground_px`): when they all blend as the tile's
    /// own terrain, or the tile does not blend at all, every pixel of the quarter is the
    /// tile's own texture, and its frame is picked once and copied. Only quarters at a border
    /// between terrains go pixel by pixel. The picture is the same as `ground_px` everywhere.
    pub fn paint_ground(&self, c: &mut Canvas, cam_x: i32, cam_y: i32) {
        self.paint_quarters(c, (cam_x, cam_y), None);
    }

    /// The same picture as `paint_ground`, with what does not change from frame to frame
    /// kept in `cache`, worked out the first time each quarter comes into view.
    pub fn paint_ground_with(
        &self,
        c: &mut Canvas,
        cam_x: i32,
        cam_y: i32,
        cache: &mut GroundCache,
    ) {
        cache.follow(self.field);
        self.paint_quarters(c, (cam_x, cam_y), Some(cache));
    }

    fn paint_quarters(
        &self,
        c: &mut Canvas,
        (cam_x, cam_y): (i32, i32),
        mut cache: Option<&mut GroundCache>,
    ) {
        let (w, h) = (c.width as i32, c.height as i32);
        let (qx0, qy0) = (cam_x.div_euclid(HALF), cam_y.div_euclid(HALF));
        let (qx1, qy1) = (
            (cam_x + w - 1).div_euclid(HALF),
            (cam_y + h - 1).div_euclid(HALF),
        );
        let cam = (cam_x, cam_y);
        for qy in qy0..=qy1 {
            let y0 = (qy * HALF - cam_y).max(0);
            let y1 = (qy * HALF + HALF - cam_y).min(h);
            for qx in qx0..=qx1 {
                let x0 = (qx * HALF - cam_x).max(0);
                let x1 = (qx * HALF + HALF - cam_x).min(w);
                let (q, rows) = ((qx, qy), (x0, x1, y0, y1));
                let Some((k, i)) = cache
                    .as_deref_mut()
                    .and_then(|k| k.slot(qx, qy).map(|i| (k, i)))
                else {
                    self.paint_quarter(c, q, rows, cam);
                    continue;
                };
                if k.quarters[i] == Quarter::Unknown {
                    k.quarters[i] = self.work_out(q, &mut k.mixed);
                }
                let t = (qx.div_euclid(2), qy.div_euclid(2));
                match k.quarters[i] {
                    Quarter::Plain(idx) => {
                        if let Some(sp) = self.kind(idx).sprite {
                            self.paint_plain(c, idx, sp, t, rows, cam);
                        }
                    }
                    Quarter::Mixed(m) => self.paint_kept(c, &k.mixed[m], q, rows, cam),
                    _ => self.paint_quarter(c, q, rows, cam),
                }
            }
        }
    }

    /// Quarter `q` (in quarters of a cell, across and down the world) worked out pixel by
    /// pixel, on the canvas pixels `x0..x1` by `y0..y1`.
    fn paint_quarter(
        &self,
        c: &mut Canvas,
        (qx, qy): (i32, i32),
        (x0, x1, y0, y1): (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
    ) {
        let (tx, ty) = (qx.div_euclid(2), qy.div_euclid(2));
        // The corner of the cells nearest its pixels.
        let (cx, cy) = (tx - 1 + qx.rem_euclid(2), ty - 1 + qy.rem_euclid(2));
        let cam = (cam_x, cam_y);
        if let Some((idx, sp)) = self.plain_quarter(tx, ty, cx, cy, (qx * HALF, qy * HALF)) {
            self.paint_plain(c, idx, sp, (tx, ty), (x0, x1, y0, y1), cam);
            return;
        }
        // A strip of an inset splits the quarter in two.
        let split = match self.inset(tx, ty) {
            1 => tx * TILE + TILE - INSET - cam_x,
            -1 => tx * TILE + INSET - cam_x,
            _ => x0,
        }
        .clamp(x0, x1);
        let (t, cell) = ((tx, ty), (cx, cy));
        let painted = [(x0, split), (split, x1)]
            .into_iter()
            .all(|(a, b)| a == b || self.paint_mixed_quarter(c, t, cell, (a, b, y0, y1), cam));
        if !painted {
            for y in y0..y1 {
                for x in x0..x1 {
                    c.set(x, y, self.ground_px(x + cam_x, y + cam_y));
                }
            }
        }
    }

    /// Ground tile `idx`'s texture `sp`, as it stands on cell `t`, on the canvas pixels
    /// `x0..x1` by `y0..y1`.
    fn paint_plain(
        &self,
        c: &mut Canvas,
        idx: usize,
        sp: &Sprite,
        (tx, ty): (i32, i32),
        (x0, x1, y0, y1): (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
    ) {
        let f = self.frame_of(sp, self.kind(idx).anim, tx, ty);
        let (sw, sh) = (sp.width as i32, sp.height as i32);
        for y in y0..y1 {
            let row = (y + cam_y).rem_euclid(sh) * sw;
            for x in x0..x1 {
                let i = (row + (x + cam_x).rem_euclid(sw)) as usize;
                let col = f.pixels[i]
                    .map(|i| self.palette.colors[i as usize])
                    .unwrap_or(INK);
                c.set(x, y, col);
            }
        }
    }

    /// What quarter `q` is, whatever the time: all one texture, or one to work out at every
    /// frame (`Quarter::Live`); or, at a border, the look of each of its pixels, added to
    /// `mixed`.
    fn work_out(&self, (qx, qy): (i32, i32), mixed: &mut Vec<Mixed>) -> Quarter {
        let (tx, ty) = (qx.div_euclid(2), qy.div_euclid(2));
        let (cx, cy) = (tx - 1 + qx.rem_euclid(2), ty - 1 + qy.rem_euclid(2));
        let at = (qx * HALF, qy * HALF);
        if let Some((idx, _)) = self.plain_quarter(tx, ty, cx, cy, at) {
            return Quarter::Plain(idx);
        }
        if self.strip(at.0, at.1) != 0 || self.strip(at.0 + HALF - 1, at.1) != 0 {
            return Quarter::Live;
        }
        let Some(own) = self.ground(tx, ty).filter(|&o| self.kind(o).def.blend) else {
            return Quarter::Live;
        };
        let corner = self.corner(own, cx, cy, at);
        let mut looks = [0u8; 64];
        let mut gaps: Option<Box<[f32; 64]>> = None;
        for (i, look) in looks.iter_mut().enumerate() {
            let (wx, wy) = (at.0 + i as i32 % HALF, at.1 + i as i32 / HALF);
            let seen = if corner.n == 1 {
                Seen::Ground(0)
            } else {
                self.look(&corner, wx, wy)
            };
            let (code, gap) = seen.pack();
            *look = code;
            if let Seen::Shore(_) = seen {
                gaps.get_or_insert_with(|| Box::new([0.0; 64]))[i] = gap;
            }
        }
        mixed.push(Mixed {
            grounds: corner.grounds,
            n: corner.n,
            looks,
            gaps,
        });
        Quarter::Mixed(mixed.len() - 1)
    }

    /// Quarter `q` at a border from its kept looks, in the colours and frames of the moment,
    /// on the canvas pixels `x0..x1` by `y0..y1`.
    fn paint_kept(
        &self,
        c: &mut Canvas,
        m: &Mixed,
        (qx, qy): (i32, i32),
        (x0, x1, y0, y1): (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
    ) {
        let corner = Corner {
            x: 0,
            y: 0,
            grounds: m.grounds,
            n: m.n,
            stones: OnceCell::new(),
            foam: OnceCell::new(),
            lattice: OnceCell::new(),
        };
        let textures = self.textures(&corner, qx.div_euclid(2), qy.div_euclid(2));
        let (ox, oy) = (qx * HALF, qy * HALF);
        for y in y0..y1 {
            let wy = y + cam_y;
            for x in x0..x1 {
                let wx = x + cam_x;
                let i = ((wy - oy) * HALF + wx - ox) as usize;
                let gap = m.gaps.as_ref().map_or(0.0, |g| g[i]);
                let seen = Seen::unpack(m.looks[i], gap);
                let col = self.tint(&corner, seen, wx, wy, |k| self.sample(textures[k], wx, wy));
                c.set(x, y, col);
            }
        }
    }

    /// The frame of the texture of each ground round corner `c` for cell (`tx`, `ty`), now.
    fn textures(&self, c: &Corner, tx: i32, ty: i32) -> [Option<(&'a Sprite, &'a Frame)>; 4] {
        let mut out = [None; 4];
        for (t, &(idx, _)) in out.iter_mut().zip(&c.grounds[..c.n]) {
            let kind = self.kind(idx);
            *t = kind
                .sprite
                .map(|sp| (sp, self.frame_of(sp, kind.anim, tx, ty)));
        }
        out
    }

    /// The colour of texture `t` at the world pixel (`wx`, `wy`).
    fn sample(&self, t: Option<(&Sprite, &Frame)>, wx: i32, wy: i32) -> Rgb {
        match t {
            Some((sp, f)) => {
                let x = wx.rem_euclid(sp.width as i32) as usize;
                let y = wy.rem_euclid(sp.height as i32) as usize;
                f.pixels[y * sp.width + x]
                    .map(|i| self.palette.colors[i as usize])
                    .unwrap_or(INK)
            }
            None => INK,
        }
    }

    /// A quarter of tile `t` at a border between terrains, whose pixels all lie nearest the
    /// corner where cells `corner` to `corner + (1, 1)` meet: what `ground_px` does for each
    /// pixel, with everything that is the same across the quarter worked out once. The canvas
    /// pixels `x0..x1` by `y0..y1` are painted, all on the same side of the edge of an inset
    /// strip; false, painting nothing, when the tile is not one this handles (no ground, or
    /// ground that does not blend).
    fn paint_mixed_quarter(
        &self,
        c: &mut Canvas,
        (tx, ty): (i32, i32),
        (cx, cy): (i32, i32),
        (x0, x1, y0, y1): (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
    ) -> bool {
        let at = (x0 + cam_x, y0 + cam_y);
        let (tx, ty) = self.source(tx, ty, at.0, at.1);
        let Some(own) = self.ground(tx, ty) else {
            return false;
        };
        if !self.kind(own).def.blend {
            return false;
        }
        let corner = self.corner(own, cx, cy, at);
        let textures = self.textures(&corner, tx, ty);
        let texel = |k: usize, wx: i32, wy: i32| self.sample(textures[k], wx, wy);
        for y in y0..y1 {
            let wy = y + cam_y;
            for x in x0..x1 {
                let wx = x + cam_x;
                let col = if corner.n == 1 {
                    texel(0, wx, wy)
                } else {
                    self.colour(&corner, wx, wy, |k| texel(k, wx, wy))
                };
                c.set(x, y, col);
            }
        }
        true
    }

    /// The ground tile at (`tx`, `ty`) and its sprite when a quarter of it whose pixels lie
    /// nearest the corner of cells (`cx`..=`cx + 1`, `cy`..=`cy + 1`) is simply the tile's texture: the
    /// tile does not blend, or those four blend as its own terrain, and no inset strip lies in
    /// it. (`wx`, `wy`): its top left world pixel.
    fn plain_quarter(
        &self,
        tx: i32,
        ty: i32,
        cx: i32,
        cy: i32,
        (wx, wy): (i32, i32),
    ) -> Option<(usize, &'a Sprite)> {
        if self.strip(wx, wy) != 0 || self.strip(wx + TILE / 2 - 1, wy) != 0 {
            return None;
        }
        let own = self.ground(tx, ty)?;
        let k = self.kind(own);
        let sp = k.sprite?;
        if k.def.blend {
            for (x, y) in [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)] {
                let t = self
                    .ground_for(x, y, wx, wy)
                    .filter(|t| self.kind(*t).def.blend)
                    .unwrap_or(own);
                if self.kind(t).terrain != k.terrain {
                    return None;
                }
            }
        }
        Some((own, sp))
    }

    /// Small details on ground tiles away from any border.
    pub fn paint_decals(&self, c: &mut Canvas, cam_x: i32, cam_y: i32, win: (i32, i32, i32, i32)) {
        let (x0, y0, x1, y1) = win;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                if k.def.layer != Layer::Ground || k.def.decals.is_empty() {
                    continue;
                }
                let same = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().all(|(dx, dy)| {
                    self.ground(tx + dx, ty + dy)
                        .is_some_and(|g| self.kind(g).terrain == k.terrain)
                });
                if !same {
                    continue;
                }
                let mut placed = 0;
                for (i, (name, chance)) in k.def.decals.iter().enumerate() {
                    if placed == 2 {
                        break;
                    }
                    let h = mix(tx as i64, ty as i64, 100 + i as u64);
                    if unit(h) >= *chance {
                        continue;
                    }
                    let Some(sp) = self.art.sprite(name) else {
                        continue;
                    };
                    let room_x = (TILE - sp.width as i32).max(1);
                    let room_y = (TILE - sp.height as i32).max(1);
                    let ox = (h >> 8) as i32 % room_x;
                    let oy = (h >> 16) as i32 % room_y;
                    c.draw(
                        self.palette,
                        sp,
                        "base",
                        tx * TILE + ox - cam_x,
                        ty * TILE + oy - cam_y,
                        DrawOpts::default(),
                    );
                    placed += 1;
                }
            }
        }
    }

    fn structure(&self, tx: i32, ty: i32) -> Option<(Autotile, usize)> {
        let i = self.tile(tx, ty)?;
        let d = self.kind(i).def;
        (d.layer == Layer::Structure)
            .then_some(d.autotile)
            .flatten()
            .map(|a| (a, i))
    }

    fn wallish(&self, tx: i32, ty: i32) -> bool {
        matches!(
            self.structure(tx, ty),
            Some((Autotile::Wall | Autotile::Overlay, _))
        )
    }

    /// The wall sprite an overlay sits on: the nearest wall to its left or right.
    fn wall_under(&self, tx: i32, ty: i32) -> Option<usize> {
        for d in 1..=4 {
            for x in [tx - d, tx + d] {
                if let Some((Autotile::Wall, i)) = self.structure(x, ty) {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Whether a cell of the map has no wall in it: floor, or something standing on it.
    fn open(&self, tx: i32, ty: i32) -> bool {
        self.tile(tx, ty).is_some() && !self.wallish(tx, ty)
    }

    /// Whether the wall at a cell shows its front: there is floor below it and it runs left or
    /// right, or something hangs on it, or it is the upper row of such a wall.
    fn wall_front(&self, tx: i32, ty: i32) -> bool {
        let runs = self.wallish(tx - 1, ty) || self.wallish(tx + 1, ty);
        match self.structure(tx, ty) {
            Some((Autotile::Overlay, _)) => {}
            Some((Autotile::Wall, _)) if runs => {}
            _ => return false,
        }
        self.open(tx, ty + 1) || self.wall_front(tx, ty + 1)
    }

    /// The piece of a wall seen from above at a cell (of `WALL_PIECES`), indoors: the sides
    /// of a room, the wall at its bottom, what divides it. None where the wall shows its front
    /// or stands alone in one cell, and inside a wall thicker than one cell.
    fn wall_piece(&self, tx: i32, ty: i32) -> Option<&'static str> {
        if self.field.kind != MapKind::Interior || self.wall_front(tx, ty) {
            return None;
        }
        let (w, e) = (self.wallish(tx - 1, ty), self.wallish(tx + 1, ty));
        let (open_w, open_e) = (self.open(tx - 1, ty), self.open(tx + 1, ty));
        if self.open(tx, ty + 1) {
            return self.wallish(tx, ty - 1).then_some("v_end");
        }
        match (self.wall_front(tx - 1, ty), self.wall_front(tx + 1, ty)) {
            (true, true) => return Some("tee"),
            (true, false) if open_e => return Some("tee_l"),
            (false, true) if open_w => return Some("tee_r"),
            (true, false) => return Some("side_r_tee"),
            (false, true) => return Some("side_l_tee"),
            _ => {}
        }
        if self.open(tx, ty - 1) {
            return Some(match (w, e) {
                (false, false) => "v_top",
                (true, _) if open_e => "bottom_r",
                (_, true) if open_w => "bottom_l",
                _ => "bottom",
            });
        }
        match (open_w, open_e) {
            (true, true) => Some("v"),
            (false, true) => Some("side_l"),
            (true, false) => Some("side_r"),
            _ if !self.wallish(tx, ty - 1) => None,
            _ => match (w, e) {
                (true, true) => Some("bottom_tee"),
                (false, true) => Some("corner_l"),
                (true, false) => Some("corner_r"),
                _ => None,
            },
        }
    }

    /// Which row of a wall two cells high seen from the front a cell is: `up` or `low`. None for
    /// a wall one cell high, which has its cornice and its skirting in the same cell.
    fn wall_row(&self, tx: i32, ty: i32) -> Option<&'static str> {
        if !self.wall_front(tx, ty) {
            None
        } else if self.wall_front(tx, ty + 1) {
            Some("up")
        } else {
            self.wall_front(tx, ty - 1).then_some("low")
        }
    }

    /// The frame of a wall's sprite at a cell where its front would be `front` (l, c or r): one
    /// of `WALL_PIECES`, if the sprite has them and the cell is indoors.
    fn wall_frame(&self, sp: &'a Sprite, tx: i32, ty: i32, front: &str) -> &'a Frame {
        let plain = sp.frame_or_first(front);
        if self.field.kind != MapKind::Interior {
            return plain;
        }
        let piece = self.wall_piece(tx, ty);
        let row = match piece {
            None => self.wall_row(tx, ty),
            // It shows a little of the walls it joins.
            Some("tee" | "tee_l" | "tee_r") => {
                let rows = [tx - 1, tx + 1].map(|x| (self.wall_front(x, ty), self.wall_row(x, ty)));
                match rows {
                    [(true, w), (true, e)] => w.filter(|_| w == e),
                    [(true, row), _] | [_, (true, row)] => row,
                    _ => None,
                }
            }
            Some(_) => None,
        };
        let name = piece.unwrap_or(front);
        match row {
            Some(row) => sp.frame(&format!("{name}_{row}")),
            None => sp.frame(name),
        }
        .unwrap_or(plain)
    }

    /// The sprite and frame of the wall at a cell when it is drawn as a piece seen from above.
    /// Such a piece may be narrower than its cell, with ground beside it.
    fn wall_above(&self, tx: i32, ty: i32) -> Option<(&'a Sprite, &'a Frame)> {
        let (Autotile::Wall, i) = self.structure(tx, ty)? else {
            return None;
        };
        let sp = self.kind(i).sprite?;
        sp.frame(self.wall_piece(tx, ty)?)?;
        Some((sp, self.wall_frame(sp, tx, ty, "c")))
    }

    /// The cell nearest to an open one, itself first, whose tile says what its ground is, without
    /// going through a wall: under a run of furniture lies the floor of its own room.
    fn floor_near(&self, from: (i32, i32)) -> (i32, i32) {
        let mut cells = vec![from];
        let mut next = 0;
        while let Some(&(x, y)) = cells.get(next) {
            next += 1;
            let says = |i: usize| {
                let d = self.kind(i).def;
                d.layer == Layer::Ground || d.ground.is_some()
            };
            if self.tile(x, y).is_some_and(says) {
                return (x, y);
            }
            for cell in [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)] {
                if self.open(cell.0, cell.1) && !cells.contains(&cell) {
                    cells.push(cell);
                }
            }
        }
        from
    }

    /// The ground beside a wall that divides two rooms: on each half of its cell that of the
    /// room on that side, or of the other when there is a wall there.
    fn ground_beside(&self, c: &mut Canvas, cam_x: i32, cam_y: i32, tx: i32, ty: i32) {
        let own = self.ground(tx, ty);
        let side = |x: i32| self.open(x, ty).then(|| self.floor_near((x, ty)));
        let (w, e) = (side(tx - 1), side(tx + 1));
        for (from, cell) in [(0, w.or(e)), (TILE / 2, e.or(w))] {
            let Some(cell) = cell.filter(|&(x, y)| self.ground(x, y) != own) else {
                continue;
            };
            for dy in 0..TILE {
                for dx in from..from + TILE / 2 {
                    let (wx, wy) = (tx * TILE + dx, ty * TILE + dy);
                    c.set(wx - cam_x, wy - cam_y, self.ground_of(cell, wx, wy));
                }
            }
        }
    }

    /// The sprite of a tile at a place: its own, or one of its alternatives.
    fn sprite_name<'d>(&self, d: &'d TileDef, tx: i32, ty: i32) -> &'d str {
        if d.alt.is_empty() {
            return &d.sprite;
        }
        let all = d.alt.len() + 1;
        match (mix(tx as i64, ty as i64, 31) % all as u64) as usize {
            0 => &d.sprite,
            i => &d.alt[i - 1],
        }
    }

    /// Bridges and docks, after the ground and before anything that stands on them.
    pub fn paint_floor(&self, c: &mut Canvas, cam_x: i32, cam_y: i32, win: (i32, i32, i32, i32)) {
        let (x0, y0, x1, y1) = win;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let d = self.kind(idx).def;
                // The shade east of a scarp is drawn with the others (`scarp_shades`).
                if d.layer != Layer::Floor || d.id.starts_with("scarp_shade_e") {
                    continue;
                }
                if let Some(sp) = self.art.sprite(self.sprite_name(d, tx, ty)) {
                    let frame = &self.pick(sp, tx, ty).name;
                    self.draw_named(c, sp, frame, tx * TILE - cam_x, ty * TILE - cam_y);
                }
            }
        }
    }

    fn draw_named(&self, c: &mut Canvas, sp: &Sprite, frame: &str, x: i32, y: i32) {
        c.draw(self.palette, sp, frame, x, y, DrawOpts::default());
    }

    /// Roofs, walls with their doors and windows, fences, and the shadows of buildings.
    pub fn paint_structures(
        &self,
        c: &mut Canvas,
        cam_x: i32,
        cam_y: i32,
        win: (i32, i32, i32, i32),
    ) {
        self.paint_structures_with(c, cam_x, cam_y, win, &mut GroundCache::new());
    }

    /// The same, with the shadows of buildings kept in `cache` once worked out.
    pub fn paint_structures_with(
        &self,
        c: &mut Canvas,
        cam_x: i32,
        cam_y: i32,
        win: (i32, i32, i32, i32),
        cache: &mut GroundCache,
    ) {
        self.paint_structures_under(c, cam_x, cam_y, win, cache, &mut []);
    }

    /// The same, with the shadows of `items` too: under the open sky, all that stands on the
    /// map casts its own shape, in place of the soft oval at its feet. To be drawn after, with
    /// `paint_items_with`.
    pub fn paint_structures_under(
        &self,
        c: &mut Canvas,
        cam_x: i32,
        cam_y: i32,
        win: (i32, i32, i32, i32),
        cache: &mut GroundCache,
        items: &mut [Item],
    ) {
        cache.follow(self.field);
        let (x0, y0, x1, y1) = win;
        // Shadows first, on the ground beside and below buildings (light from the top left):
        // walls in tiles, and whole buildings that ask for it (`wall_shadow`). They all go in
        // one mask, so a pixel in two shadows is darkened once.
        let (width, height) = (c.width, c.height);
        let mut mask = vec![0u8; width * height];
        let mut tone = |x: i32, y: i32, tone: u8| {
            if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
                let at = &mut mask[y as usize * width + x as usize];
                *at = tone.max(*at);
            }
        };
        self.long_shadows(
            win,
            cam_x,
            cam_y,
            (width, height),
            &mut cache.shadows,
            &mut tone,
        );
        let mut shade = |x: i32, y: i32| tone(x, y, 1);
        for ty in y0 - 1..=y1 {
            for tx in x0 - 1..=x1 {
                let px = tx * TILE - cam_x;
                let py = ty * TILE - cam_y;
                if let Some((sp, f)) = self.wall_above(tx, ty) {
                    self.ground_beside(c, cam_x, cam_y, tx, ty);
                    // As wide as the wall drawn, from its own edges.
                    let drawn = |x: i32, y: i32| sp.pixel(f, x as usize, y as usize).is_some();
                    for dy in 0..TILE {
                        if let Some(edge) = (0..TILE).rev().find(|&x| drawn(x, dy)) {
                            for dx in 1..=4 - dy / 8 {
                                shade(px + edge + dx, py + dy);
                            }
                        }
                    }
                    // The front of a wall it hangs from shades the ground beside it.
                    let joined = self.wall_above(tx, ty - 1);
                    for dx in 0..TILE {
                        let under = match joined {
                            Some((s, f)) => s.pixel(f, dx as usize, s.height - 1).is_some(),
                            None => self.wallish(tx, ty - 1),
                        };
                        for dy in (0..3).filter(|_| under) {
                            shade(px + dx, py + dy);
                        }
                    }
                    if self.open(tx, ty + 1) {
                        for dx in 0..TILE {
                            if let Some(edge) = (0..TILE).rev().find(|&y| drawn(dx, y)) {
                                for dy in 1..=3 {
                                    shade(px + dx, py + edge + dy);
                                }
                            }
                        }
                    }
                    continue;
                }
                if tx < x0 || ty < y0 || self.layer(tx, ty) == Some(Layer::Structure) {
                    continue;
                }
                let left = matches!(
                    self.structure(tx - 1, ty),
                    Some((Autotile::Roof | Autotile::Wall | Autotile::Overlay, _))
                ) && self.wall_above(tx - 1, ty).is_none();
                let above = self.wallish(tx, ty - 1) && self.wall_above(tx, ty - 1).is_none();
                if !left && !above {
                    continue;
                }
                for dy in 0..TILE {
                    for dx in 0..TILE {
                        if (left && dx < 4 - dy / 8) || (above && dy < 3) {
                            shade(px + dx, py + dy);
                        }
                    }
                }
            }
        }
        let lit = self.building_shadows(win, cam_x, cam_y, (width, height), &mut shade);
        self.scarp_shades(win, cam_x, cam_y, &mut shade);
        let sky = self.field.open_sky();
        if sky {
            self.cast(items, win, (cam_x, cam_y), cache, &lit, &mut mask, width);
        }
        for ty in cam_y.div_euclid(TILE)..=(cam_y + height as i32 - 1).div_euclid(TILE) {
            for tx in cam_x.div_euclid(TILE)..=(cam_x + width as i32 - 1).div_euclid(TILE) {
                // On the ground about a fence too, not on a wall or a roof.
                let fence = matches!(self.structure(tx, ty), Some((Autotile::Fence, _)));
                let ground = fence
                    || self.layer(tx, ty) != Some(Layer::Structure)
                    || self.wall_above(tx, ty).is_some();
                if !ground {
                    continue;
                }
                // Outdoors no shadow falls on water: it ends along the shore as it is drawn.
                let shore = sky
                    && (-1..=1).any(|y| {
                        (-1..=1).any(|x| {
                            (self.ground(tx + x, ty + y)).is_some_and(|g| self.takes_no_shadow(g))
                        })
                    });
                let (left, top) = (tx * TILE - cam_x, ty * TILE - cam_y);
                for y in top.max(0)..(top + TILE).min(height as i32) {
                    for x in left.max(0)..(left + TILE).min(width as i32) {
                        let at = y as usize * width + x as usize;
                        let dark = match mask[at] {
                            0 => continue,
                            _ if shore && self.wet(cam_x + x, cam_y + y) => continue,
                            CAST => SHADE[0],
                            tone => SHADE[usize::from(tone) - 1],
                        };
                        c.pixels[at] = c.pixels[at].lerp(INK, dark * self.sun.dark);
                    }
                }
            }
        }
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some((auto, idx)) = self.structure(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                let Some(sp) = k.sprite else {
                    continue;
                };
                let (px, py) = (tx * TILE - cam_x, ty * TILE - cam_y);
                match auto {
                    // Roofs stand in front of people: see `roofs`.
                    Autotile::Roof => {}
                    Autotile::Wall => {
                        let front = match (self.wallish(tx - 1, ty), self.wallish(tx + 1, ty)) {
                            (false, _) => "l",
                            (true, false) => "r",
                            _ => "c",
                        };
                        let f = self.wall_frame(sp, tx, ty, front);
                        c.draw_frame(self.palette, sp, f, px, py, DrawOpts::default());
                    }
                    Autotile::Overlay => {
                        if let Some(w) = self.wall_under(tx, ty)
                            && let Some(ws) = self.kind(w).sprite
                        {
                            let f = self.wall_frame(ws, tx, ty, "c");
                            c.draw_frame(self.palette, ws, f, px, py, DrawOpts::default());
                        }
                        // Anchored at the bottom: a hearth's chimney breast rises above it.
                        let f = self.pick(sp, tx, ty).name.clone();
                        let pal = if k.def.glow.is_some() {
                            self.lit
                        } else {
                            self.palette
                        };
                        let y = py + TILE - sp.height as i32;
                        c.draw(pal, sp, &f, px, y, DrawOpts::default());
                    }
                    Autotile::Fence => {
                        let fence = |x: i32, y: i32| {
                            matches!(self.structure(x, y), Some((Autotile::Fence, _)))
                        };
                        for (dir, dx, dy) in [("n", 0, -1), ("w", -1, 0), ("e", 1, 0), ("s", 0, 1)]
                        {
                            if fence(tx + dx, ty + dy) {
                                self.draw_named(c, sp, dir, px, py);
                            }
                        }
                        self.draw_named(c, sp, "post", px, py);
                    }
                }
            }
        }
    }

    /// Roof tiles and their chimneys, as items to sort with people. A roof stands at the
    /// bottom of its building (the row below the lowest wall), so anyone north of the walls
    /// is behind it and anyone in front of the house is drawn over it.
    pub fn roofs(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        let (x0, y0, x1, y1) = win;
        let mut out = Vec::new();
        for ty in y0..=(y1 + 1) {
            for tx in x0..=x1 {
                let Some((Autotile::Roof, idx)) = self.structure(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                let Some(sp) = k.sprite else {
                    continue;
                };
                let same = |x: i32, y: i32| {
                    self.tile(x, y)
                        .is_some_and(|i| self.kind(i).def.sprite == k.def.sprite)
                };
                let (l, r, u) = (same(tx - 1, ty), same(tx + 1, ty), same(tx, ty - 1));
                let col = match (l, r) {
                    (false, _) => "l",
                    (true, false) => "r",
                    _ => "c",
                };
                let frame = if k.def.eave {
                    format!("b{col}").replace("bc", "b")
                } else if !u {
                    format!("t{col}").replace("tc", "t")
                } else {
                    col.to_string()
                };
                let mut base = ty + 1;
                while matches!(
                    self.structure(tx, base),
                    Some((Autotile::Roof | Autotile::Wall | Autotile::Overlay, _))
                ) {
                    base += 1;
                }
                let feet = base * TILE;
                out.push(Item {
                    feet,
                    x: tx * TILE,
                    y: ty * TILE,
                    sprite: sp.name.clone(),
                    frame,
                    recolor: Vec::new(),
                    shadow: None,
                    scenery: true,
                    lit: false,
                });
                // A chimney near the right end of each roof's top row: the one the roof names.
                if let Some(ch) = k.def.chimney.as_deref().and_then(|c| self.art.sprite(c))
                    && !u
                    && !k.def.eave
                    && l
                    && r
                    && !same(tx + 2, ty)
                {
                    out.push(Item {
                        feet,
                        x: tx * TILE,
                        y: ty * TILE - (ch.height as i32 - TILE / 2),
                        sprite: ch.name.clone(),
                        frame: "base".into(),
                        recolor: Vec::new(),
                        shadow: None,
                        scenery: true,
                        lit: false,
                    });
                }
            }
        }
        out
    }

    /// How far from a window, in tiles, an object can stand and still reach into it: rows
    /// below and columns to each side, from the largest object sprite.
    fn reach(&self) -> (i32, i32) {
        let (w, h) = self.content.object_size;
        let tile = TILE as usize;
        let below = (h.div_ceil(tile) as i32).max(3);
        let side = ((w / 2 + 2).div_ceil(tile) as i32).max(2);
        (below, side)
    }

    /// What stands on a cell: an object, a wood's tree, or a wood's low bushes, each with its
    /// sprite and where it stands (see `stand`), the one behind first.
    fn placed(&self, def: &'a TileDef, tx: i32, ty: i32) -> Vec<(&'a str, &'a Sprite, (i32, i32))> {
        let sprite = |name: &'a str| self.art.sprite(name).map(|sp| (name, sp));
        match &def.forest {
            Some(f) => {
                if let Some(&(front, back)) = self.field.bushes.get(&(tx, ty)) {
                    return self.bushes(f, tx, ty, front, back);
                }
                if f.trees.is_empty() {
                    return Vec::new();
                }
                let name = f.trees[mix(tx as i64, ty as i64, 83) as usize % f.trees.len()].as_str();
                sprite(name)
                    .map(|(n, sp)| (n, sp, self.stand_in_wood(f, tx, ty)))
                    .into_iter()
                    .collect()
            }
            None if def.layer == Layer::Object => sprite(self.sprite_name(def, tx, ty))
                .map(|(n, sp)| (n, sp, self.stand(def, tx, ty)))
                .into_iter()
                .collect(),
            None => Vec::new(),
        }
    }

    /// A wood cell's low bushes (`Low`): the one in front placed like a tree, on alternate
    /// columns a little up or down, but never reaching out of the cell's top, and the one
    /// behind moved from it.
    fn bushes(
        &self,
        f: &'a Forest,
        tx: i32,
        ty: i32,
        front: usize,
        back: Option<usize>,
    ) -> Vec<(&'a str, &'a Sprite, (i32, i32))> {
        let Some(low) = &f.low else {
            return Vec::new();
        };
        let get = |i: usize| {
            self.art
                .sprite(&low.bushes[i])
                .map(|sp| (low.bushes[i].as_str(), sp))
        };
        let Some((name, sp)) = get(front) else {
            return Vec::new();
        };
        let behind = back
            .zip(low.behind.as_ref())
            .and_then(|(i, b)| Some((get(i)?, b.offset)));
        // The highest the feet may stand so that neither bush pokes out above the cell.
        let top = ty * TILE;
        let mut highest = top + sp.height as i32;
        if let Some(((_, bsp), (_, dy))) = behind {
            highest = highest.max(top + bsp.height as i32 - dy);
        }
        // As high in the cell as they go, and on odd columns `stagger` lower, so a row of them
        // zigzags instead of lining up.
        let (mid, _) = self.stand_in_wood(f, tx, ty);
        let feet = highest
            + if tx.rem_euclid(2) == 1 {
                low.stagger
            } else {
                0
            };
        let mut out = Vec::new();
        if let Some(((bname, bsp), (dx, dy))) = behind {
            out.push((bname, bsp, (mid + dx, feet + dy)));
        }
        out.push((name, sp, (mid, feet)));
        out
    }

    /// Where a wood's tree stands: on the middle of its cell's bottom edge, moved right on
    /// odd rows and strayed by its place, less upward on the wood's north edge.
    fn stand_in_wood(&self, f: &Forest, tx: i32, ty: i32) -> (i32, i32) {
        let h = mix(tx as i64, ty as i64, 89);
        let pick = |v: u64, lo: i32, hi: i32| lo + (v % (hi - lo + 1).max(1) as u64) as i32;
        let jx = pick(h >> 8, -f.jitter.0, f.jitter.0);
        let north = self
            .tile(tx, ty - 1)
            .is_some_and(|n| self.kind(n).def.forest.is_none());
        let (lo, hi) = match f.north_edge {
            Some(e) if north => e,
            _ => (-f.jitter.1, f.jitter.1),
        };
        let jy = pick(h >> 24, lo, hi);
        let shift = if ty.rem_euclid(2) == 1 { f.shift } else { 0 };
        (tx * TILE + TILE / 2 + shift + jx, ty * TILE + TILE + jy)
    }

    /// Where an object's sprite stands, in world pixels: the middle of its bottom edge and
    /// the bottom edge itself, on its tile give or take its jitter.
    fn stand(&self, d: &TileDef, tx: i32, ty: i32) -> (i32, i32) {
        let (jx, jy) = if d.jitter {
            let h = mix(tx as i64, ty as i64, 31);
            ((h >> 8) as i32 % 5 - 2, (h >> 16) as i32 % 3 - 1)
        } else {
            (0, 0)
        };
        (tx * TILE + TILE / 2 + jx, ty * TILE + TILE + jy)
    }

    /// The id of the scarp piece at a cell, without its skin: "e", "ne", "s_in_w"...
    fn scarp(&self, tx: i32, ty: i32) -> Option<&'a str> {
        let id = self
            .kind(self.tile(tx, ty)?)
            .def
            .id
            .strip_prefix("scarp_")?;
        ["earth_", "rock_", "stone_"]
            .iter()
            .find_map(|skin| id.strip_prefix(skin))
    }

    /// Whether the scarp piece at a cell is a face, seen from the south.
    fn scarp_face(&self, tx: i32, ty: i32) -> bool {
        self.scarp(tx, ty)
            .is_some_and(|p| p == "s" || p.starts_with("s_"))
    }

    /// The shade that scarps cast on the lower ground east of them, one band all the way down
    /// a side whatever stands or lies on that ground: it opens under the north corner, and
    /// thins out beside the face at the south end. It comes from the scarp's own cells, not from
    /// the cells it falls on. None on water, in a wood, or where a face has its shade already.
    fn scarp_shades(
        &self,
        win: (i32, i32, i32, i32),
        cam_x: i32,
        cam_y: i32,
        shade: &mut impl FnMut(i32, i32),
    ) {
        if !self.insets {
            return;
        }
        let (x0, y0, x1, y1) = win;
        for ty in y0..=y1 {
            for tx in (x0 - 1)..=x1 {
                // Rows of face from the south end of a side to here, this one included.
                let mut faces = 0;
                while self.scarp_face(tx, ty - faces) {
                    faces += 1;
                }
                if self.inset(tx, ty - faces) != 1 {
                    continue;
                }
                let east = self.tile(tx + 1, ty).map(|i| self.kind(i).def);
                if self.water(tx + 1, ty) || east.is_some_and(|d| d.forest.is_some()) {
                    continue;
                }
                let corner = self.scarp(tx, ty) == Some("ne");
                let shaded = east.is_some_and(|d| {
                    d.id.starts_with("scarp_shade") && !d.id.starts_with("scarp_shade_e")
                });
                let mut left = 0;
                while faces > 0 && self.scarp_face(tx, ty + left + 1) {
                    left += 1;
                }
                let end = (faces + left - 1) * TILE + SCARP_SHADE_END;
                let steps = SCARP_SHADE.len() as i32;
                let wide = self.sun.stretch(steps).max(1);
                // With the sun low it is wider than a cell: the next one takes it or not too.
                let stops = self.water(tx + 2, ty)
                    || self.scarp(tx + 2, ty).is_some()
                    || (self.tile(tx + 2, ty)).is_some_and(|i| self.kind(i).def.forest.is_some());
                let wide = if stops { wide.min(TILE + INSET) } else { wide };
                for y in 0..TILE {
                    for d in 0..wide {
                        let full = SCARP_SHADE[(d * steps / wide) as usize];
                        if corner && y < SCARP_SHADE_START + d
                            || shaded && y < FACE_SHADE && d >= INSET
                        {
                            continue;
                        }
                        // In sixteenths, times `end` beside a face.
                        let (full, of) = match faces {
                            0 => (full, 1),
                            n => (full * (end - (n - 1) * TILE - y).max(0), end),
                        };
                        let (wx, wy) = (tx * TILE + TILE - INSET + d, ty * TILE + y);
                        let order = DITHER[((wx + wy) & 3) as usize] + (wx & 3);
                        if order * of < full {
                            shade(wx - cam_x, wy - cam_y);
                        }
                    }
                }
            }
        }
    }

    /// The shadows of what stands on the map and is no building: each thing's shape as it is
    /// drawn now, laid on the ground from its lowest pixel up and to the right, as long as the
    /// light makes it. They go in `mask` as `CAST`, where nothing shades already and the ground
    /// is not `lit`: a pixel in two shadows is darkened once. The items that cast one lose
    /// their oval.
    #[allow(clippy::too_many_arguments)]
    fn cast(
        &self,
        items: &mut [Item],
        win: (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
        cache: &mut GroundCache,
        lit: &[bool],
        mask: &mut [u8],
        width: usize,
    ) {
        let reach = self.sun.reach;
        if cache.reach != reach {
            cache.reach = reach;
            cache.shapes.clear();
        }
        let shapes = &mut cache.shapes;
        let height = (mask.len() / width.max(1)) as i32;
        // `foot`: the row of the ground the lowest pixel stands on.
        let mut lay = |sp: &Sprite, f: &Frame, left: i32, foot: i32| {
            if !shapes
                .get(&sp.name)
                .is_some_and(|s| s.contains_key(&f.name))
            {
                let of = shapes.entry(sp.name.clone()).or_default();
                let def = self.kinds.iter().find(|k| {
                    let of = k.sprite.is_some_and(|s| s.name == sp.name);
                    of && k.def.unshaded.is_some()
                });
                let not = def.and_then(|k| k.def.unshaded);
                of.insert(f.name.clone(), Self::shape(sp, f, reach, not));
            }
            for &(up, from, to) in &shapes[&sp.name][&f.name] {
                let y = foot - up - cam_y;
                let from = (left + from - cam_x).max(0) as usize;
                let to = (left + to - cam_x).clamp(0, width as i32) as usize;
                if y < 0 || y >= height || from >= to {
                    continue;
                }
                let row = y as usize * width;
                for (x, m) in mask[row + from..row + to].iter_mut().enumerate() {
                    if *m == 0 && !lit.get(row + from + x).is_some_and(|l| *l) {
                        *m = CAST;
                    }
                }
            }
        };
        let (x0, y0, x1, y1) = win;
        let fence = |x: i32, y: i32| match self.structure(x, y) {
            Some((Autotile::Fence, i)) => self.kind(i).sprite,
            _ => None,
        };
        for ty in y0..=y1 + 2 {
            for tx in x0 - 2..=x1 {
                let Some(sp) = fence(tx, ty) else { continue };
                let foot = |name: &str| {
                    let f = sp.frame(name)?;
                    let (_, y, _, h) = sp.bounds(f)?;
                    Some((f, (y + h) as i32 - 1))
                };
                let Some((_, post)) = foot("post") else {
                    continue;
                };
                for (arm, there) in [
                    ("post", true),
                    ("w", fence(tx - 1, ty).is_some()),
                    ("e", fence(tx + 1, ty).is_some()),
                ] {
                    if let Some((f, low)) = foot(arm).filter(|_| there) {
                        // A rail hangs over the line its posts stand on.
                        let up = ((post - low).max(0) as f32 * reach).round() as i32;
                        lay(sp, f, tx * TILE + up, ty * TILE + post - up);
                    }
                }
            }
        }
        let walls: Vec<(&str, bool)> = (self.kinds.iter())
            .filter(|k| k.def.wall_shadow)
            .filter_map(|k| Some((k.sprite?, k.def)))
            .map(|(sp, def)| (sp.name.as_str(), self.casts_long(def, sp)))
            .collect();
        // What stands just out of view, to the left and below, may still shade what is in it.
        let far = (self.reach().0 as f32 * reach).ceil() as i32;
        let (left, bottom) = (x0 * TILE, (y1 + 1) * TILE);
        for o in self.standing((x0 - far, y0, x1, y1 + far)) {
            let unseen = o.x + o.sprite.width as i32 <= left || o.y >= bottom;
            if items.is_empty() || !o.def.casts() || !unseen || self.casts_long(o.def, o.sprite) {
                continue;
            }
            let f = self.pick(o.sprite, o.tx, o.ty);
            if let Some((_, y, _, h)) = o.sprite.bounds(f) {
                lay(o.sprite, f, o.x, o.y + (y + h) as i32 - 1);
            }
        }
        for it in items {
            let wall = walls.iter().find(|w| w.0 == it.sprite).map(|w| w.1);
            if wall == Some(true) || (wall.is_none() && it.shadow.is_none()) {
                continue;
            }
            let Some(sp) = self.art.sprite(&it.sprite) else {
                continue;
            };
            let f = sp.frame_or_first(&it.frame);
            let Some((_, y, _, h)) = sp.bounds(f) else {
                continue;
            };
            // One in the air is over the ground its oval lies on.
            let aloft = it.shadow.filter(|_| it.y + (sp.height as i32) < it.feet);
            let foot = aloft.map_or(it.y + (y + h) as i32 - 1, |(_, on, _)| on);
            lay(sp, f, it.x, foot);
            it.shadow = None;
        }
    }

    /// The shape a frame lays on the ground.
    fn shape(sp: &Sprite, f: &Frame, reach: f32, not: Option<Unshaded>) -> Shape {
        let Some((x, y, w, h)) = sp.bounds(f) else {
            return Vec::new();
        };
        let from = match not {
            Some(Unshaded::Top(rows)) => rows,
            _ => 0,
        };
        let hung = |x: usize| {
            let low = (0..2).any(|over| sp.pixel(f, x, y + h - 1 - over).is_some());
            matches!(not, Some(Unshaded::Hung)) && !low
        };
        let mut rows: BTreeMap<i32, Vec<bool>> = BTreeMap::new();
        for over in 0..h {
            let up = (over as f32 * reach).round() as i32;
            let row = rows.entry(up).or_insert_with(|| vec![false; sp.width + 1]);
            let y = y + h - 1 - over;
            for (x, dark) in row.iter_mut().enumerate().skip(x).take(w) {
                *dark |= y >= from && !hung(x) && sp.pixel(f, x, y).is_some();
            }
        }
        let mut out = Vec::new();
        for (up, row) in rows {
            let mut at = 0;
            for run in row.chunk_by(|a, b| a == b) {
                let to = at + run.len() as i32;
                if run[0] {
                    out.push((up, at + up, to + up));
                }
                at = to;
            }
        }
        out
    }

    /// Whether the building of a tile casts a long shadow: a whole building of a village, or a
    /// stall that asks for it.
    fn casts_long(&self, d: &TileDef, sp: &Sprite) -> bool {
        self.field.kind == MapKind::Town
            && d.wall_shadow
            && d.layer == Layer::Object
            && (sp.width >= BUILDING_WIDTH || d.long_shadow)
    }

    /// The front of the building at a cell that casts a long shadow.
    fn front(&self, tx: i32, ty: i32) -> Option<Front<'a>> {
        let (sprite, frame, left, top) = self.building(tx, ty)?;
        let (w, h) = (sprite.width, sprite.height);
        let foot: Vec<Option<i32>> = (0..w)
            .map(|x| (0..h).rev().find(|&y| sprite.pixel(frame, x, y).is_some()))
            .map(|y| y.map(|y| y as i32))
            .collect();
        let base = foot.iter().flatten().max().copied()?;
        // Each end: the last column of the front that reaches the lowest one.
        let end = |mut x: i32, step: i32| {
            let at = |x: i32| foot.get(usize::try_from(x).ok()?).copied().flatten();
            while at(x)
                .zip(at(x + step))
                .is_some_and(|(a, b)| (a - b).abs() <= FOOT_STEP)
            {
                x += step;
            }
            x
        };
        let lowest = |f: &Option<i32>| *f == Some(base);
        let first = end(foot.iter().position(lowest)? as i32, -1);
        let last = end(foot.iter().rposition(lowest)? as i32, 1);
        Some(Front {
            sprite,
            frame,
            left,
            top,
            foot,
            base,
            first,
            last,
        })
    }

    /// The building at a cell that casts a long shadow, as it stands: its sprite and frame, and
    /// the world pixel of its top left.
    fn building(&self, tx: i32, ty: i32) -> Option<(&'a Sprite, &'a Frame, i32, i32)> {
        let d = self.kind(self.tile(tx, ty)?).def;
        if !d.wall_shadow {
            return None;
        }
        let sp = self.art.sprite(self.sprite_name(d, tx, ty))?;
        if !self.casts_long(d, sp) {
            return None;
        }
        let (mid, feet) = self.stand(d, tx, ty);
        let (left, top) = (mid - sp.width as i32 / 2, feet - sp.height as i32);
        Some((sp, &sp.frames[0], left, top))
    }

    /// The long shadows that can reach the window, each worked out when its building first
    /// comes near it. `tone` takes the canvas pixels in shadow and how dark each is.
    fn long_shadows(
        &self,
        win: (i32, i32, i32, i32),
        cam_x: i32,
        cam_y: i32,
        size: (usize, usize),
        kept: &mut BTreeMap<(i32, i32), LongShadow>,
        tone: &mut impl FnMut(i32, i32, u8),
    ) {
        if self.field.kind != MapKind::Town || !self.kinds.iter().any(|k| k.def.wall_shadow) {
            return;
        }
        let (x0, y0, x1, y1) = win;
        let (below, side) = self.reach();
        let left = self.sun.stretch(LONG_SHADOW.1) / TILE + 1 + side;
        // As the light moves they follow one at a time, a frame each.
        let mut moved = false;
        for ty in (y0 - 1)..=(y1 + below) {
            for tx in (x0 - left)..=(x1 + side) {
                if self.building(tx, ty).is_none() {
                    continue;
                }
                let s = match kept.entry((tx, ty)) {
                    Entry::Vacant(e) => e.insert(self.long_shadow(tx, ty)),
                    Entry::Occupied(e) => {
                        let s = e.into_mut();
                        if s.reach != self.sun.reach && !moved {
                            *s = self.long_shadow(tx, ty);
                            moved = true;
                        }
                        s
                    }
                };
                for (row, y) in s.tones.chunks(s.width.max(1)).zip(s.y - cam_y..) {
                    if y < 0 || y >= size.1 as i32 {
                        continue;
                    }
                    for (&t, x) in row.iter().zip(s.x - cam_x..) {
                        if t > 0 {
                            tone(x, y, t);
                        }
                    }
                }
            }
        }
    }

    /// Whether a ground is water to a shadow: a river and a pond are too.
    fn takes_no_shadow(&self, ground: usize) -> bool {
        let def = self.kind(ground).def;
        def.water || def.no_shadow
    }

    /// Whether the ground at a world pixel is water, along the shore as it is drawn. A jetty
    /// over it is not.
    fn wet(&self, wx: i32, wy: i32) -> bool {
        let (tx, ty) = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        if let Some(k) = self.tile(tx, ty).map(|i| self.kind(i))
            && k.def.layer == Layer::Floor
            && let Some(sp) = k.sprite
        {
            let (x, y) = (wx.rem_euclid(TILE) as usize, wy.rem_euclid(TILE) as usize);
            if sp.pixel(&sp.frames[0], x, y).is_some() {
                return false;
            }
        }
        self.ground_shown(wx, wy)
            .is_some_and(|g| self.takes_no_shadow(g))
    }

    /// The ground a world pixel shows, along the borders as they are drawn; none on the stones
    /// of a bank.
    fn ground_shown(&self, wx: i32, wy: i32) -> Option<usize> {
        let cell = self.source(wx.div_euclid(TILE), wy.div_euclid(TILE), wx, wy);
        let (own, corner) = self.corner_of(cell, wx, wy)?;
        let Some(c) = corner else {
            return Some(own);
        };
        match self.look(&c, wx, wy) {
            Seen::Ground(k) | Seen::Rim(k) => Some(c.grounds[usize::from(k)].0),
            Seen::Stone(_) => None,
            Seen::Shore(_) => Some(c.grounds[c.n - 1].0),
        }
    }

    /// What grows or is heaped at the foot of the buildings that can reach the window, for
    /// `paint_items_with`, each worked out when its building first comes near it.
    pub fn footings(&self, win: (i32, i32, i32, i32), cache: &mut GroundCache) -> Vec<Footing> {
        cache.follow(self.field);
        let mut out = Vec::new();
        if self.field.kind != MapKind::Town || !self.kinds.iter().any(|k| k.def.wall_shadow) {
            return out;
        }
        let (x0, y0, x1, y1) = win;
        let side = self.reach().1;
        // The foot of a building is on its own cell's row.
        for ty in (y0 - 1)..=(y1 + 1) {
            for tx in (x0 - side)..=(x1 + side) {
                if self.building(tx, ty).is_none() {
                    continue;
                }
                let kept = cache
                    .footings
                    .entry((tx, ty))
                    .or_insert_with(|| self.footing(tx, ty));
                let colour = |x: i32, y: i32, ink: Foot| match ink {
                    Foot::Ground(g) => Some(self.texel(g, tx, ty, x, y)),
                    Foot::Ink(i) => Some(self.palette.colors[usize::from(i)]),
                    Foot::Contact => None,
                };
                out.push(Footing {
                    feet: ty * TILE + TILE,
                    pixels: kept
                        .iter()
                        .map(|&(x, y, i)| (x, y, colour(x, y, i)))
                        .collect(),
                });
            }
        }
        out
    }

    /// The foot of the building at a cell, by the ground each column of its front stands on:
    /// tufts climb it from grass, tallest at the corners, and earth and sand lie against it in
    /// low swells; paving, stone, wood and water leave it as it is drawn. A cell that leads
    /// inside is its door: no grass there, and a little earth trodden into the grass beside it.
    fn footing(&self, tx: i32, ty: i32) -> Vec<FootPixel> {
        let mut out = Vec::new();
        let Some(f) = self.front(tx, ty) else {
            return out;
        };
        // A round tower's rises to the sides, and the grass there is drawn with it.
        if f.base - f.stands(f.first).min(f.stands(f.last)) > CLIMB {
            return out;
        }
        let place = i64::from(ty) << 16 | i64::from(tx);
        let rnd = |k: i32, n: u64| (mix(place, k.into(), n) % 4096) as f32 / 4096.0;
        // A smooth run of values along the wall.
        let swell = |x: i32, step: i32, n: u64| {
            let (i, t) = (x / step, ((x % step) as f32 + 0.5) / step as f32);
            let t = t * t * (3.0 - 2.0 * t);
            rnd(i, n) * (1.0 - t) + rnd(i + 1, n) * t
        };
        let heap = |x: i32| 1 + (2.4 * swell(x, 9, 6) + 0.6 * rnd(x / 2, 7)).round() as i32;
        // How high the grass stands at each column.
        let mut grass: Vec<i32> = (0..f.sprite.width as i32)
            .map(|x| 1 + i32::from(rnd(x / 3, 1) > 0.4) + i32::from(rnd(x / 7, 11) > 0.6))
            .collect();
        let (mut x, mut k) = (f.first - 2, 0);
        while x <= f.last + 2 {
            let wide = 7 + (rnd(k, 2) * 6.0) as i32;
            let mid = x + wide / 2;
            let tall = if (mid - f.first).abs().min((mid - f.last).abs()) < 9 {
                CLIMB + 1
            } else {
                3 + (rnd(k, 3) * (CLIMB - 3) as f32).round() as i32
            };
            for i in (0..wide).filter(|i| (f.first..=f.last).contains(&(x + i))) {
                // Round, its blades uneven.
                let e = 1.0 - ((i as f32 + 0.5) / wide as f32 * 2.0 - 1.0).powi(2);
                let blade = (tall as f32 * (0.4 + 0.6 * e)).round() as i32
                    - (i % 2) * (1 + i32::from(rnd(x + i, 4) > 0.5));
                let at = &mut grass[(x + i) as usize];
                *at = blade.max(*at);
            }
            x += wide + (rnd(k, 5).powi(2) * 13.0) as i32;
            k += 1;
        }
        for x in (f.last - LOW_GRASS + 1).max(f.first)..=f.last {
            let at = &mut grass[x as usize];
            *at = (1 + i32::from(rnd(x / 3, 13) > 0.5)).min(*at);
        }
        let key = |k: char| Foot::Ink(self.art.palette.index(k).unwrap_or(0));
        let warps = &self.content.map(&self.field.map_id).def.warps;
        let opens = warps.iter().any(|w| w.at == (tx, ty));
        let (door0, door1) = (tx * TILE - f.left, tx * TILE + TILE - 1 - f.left);
        let earthy = |ground: usize| {
            let d = self.kind(ground).def;
            let name = d.terrain.as_deref().unwrap_or(&d.id);
            ["path", "field", "garden_soil", "sand", "sand_damp"].contains(&name)
        };
        let grassy = |ground: usize| {
            let d = self.kind(ground).def;
            d.terrain.as_deref().unwrap_or(&d.id) == "grass"
        };
        // The way that comes up to the door, if there is one.
        let way = self.ground(tx, ty + 1).filter(|&g| opens && earthy(g));
        for x in f.first..=f.last {
            let own = f.stands(x);
            let Some(mut ground) = self.ground_shown(f.left + x, f.top + own + 1) else {
                continue;
            };
            let door = opens && (door0..=door1).contains(&x);
            if let Some(way) = way.filter(|_| door && grassy(ground)) {
                // It is drawn round where it ends, short of the step: trodden on to it here.
                let side = (x - door0).min(door1 - x);
                if side < 3 && rnd(x, 30) * 3.0 > side as f32 {
                    continue;
                }
                ground = way;
                for y in f.top + own + 1..=f.top + own + TILE / 2 {
                    if self.ground_shown(f.left + x, y).is_none_or(|g| !grassy(g)) {
                        break;
                    }
                    out.push((f.left + x, y, Foot::Ground(way)));
                }
            }
            let (green, earth) = (grassy(ground), earthy(ground));
            if !(earth || green && !door) {
                continue;
            }
            let high = if green { grass[x as usize] } else { heap(x) };
            let off = if opens { (door0 - x).max(x - door1) } else { 9 };
            for up in 0..high {
                let (wx, wy) = (f.left + x, f.top + own - up);
                let left = grass[(x - 1).max(0) as usize];
                let ink = if !green {
                    Foot::Ground(ground)
                } else if off < 9 && rnd(x / 2, 14 + up as u64) > off as f32 / 9.0 {
                    key(if rnd(x, 25 + up as u64) > 0.3 {
                        'X'
                    } else {
                        'z'
                    })
                } else if up == high - 1 && high > 2 {
                    key(if rnd(x, 8) > 0.3 { 'J' } else { 'j' })
                } else if high > 3 && up < high - 1 && left > high {
                    key('I')
                } else {
                    Foot::Ground(ground)
                };
                // Bare ground shows by itself where the sprite's edge is eaten.
                if f.solid(x, own - up) || !matches!(ink, Foot::Ground(_)) {
                    out.push((wx, wy, ink));
                }
            }
            if f.solid(x, own - high) {
                out.push((f.left + x, f.top + own - high, Foot::Contact));
            }
        }
        out
    }

    /// Whether the ground just before the front of a building stays lit at a world pixel (see
    /// `LIT_FRONT`), among `near`, the buildings about.
    fn lit_front(near: &[(&Sprite, &Frame, i32, i32)], wx: i32, wy: i32) -> bool {
        near.iter().any(|&(sp, frame, left, top)| {
            let (x, y) = (wx - left, wy - top);
            if x < 0 || x >= sp.width as i32 || y < 0 || y >= sp.height as i32 + LIT_FRONT {
                return false;
            }
            let ink = |y: i32| {
                (0..sp.height as i32).contains(&y)
                    && sp.pixel(frame, x as usize, y as usize).is_some()
            };
            (y..sp.height as i32).all(|y| !ink(y)) && (1..=LIT_FRONT).any(|d| ink(y - d))
        })
    }

    /// The long shadow of the building at a cell. Its outline is laid down from the foot of the
    /// wall: what stands `h` over the foot shades the ground as far up, and as far right, as `h`
    /// takes of the shadow's length. So it never comes down past the foot, and nothing dark lies
    /// before the front. Row by row it ends at the first water, along the shore as drawn, and
    /// where a scarp rises. Down a scarp it goes on over the lower ground, one tone with the
    /// scarp's own shade.
    fn long_shadow(&self, tx: i32, ty: i32) -> LongShadow {
        let mut out = LongShadow {
            reach: self.sun.reach,
            x: 0,
            y: 0,
            width: 0,
            tones: Vec::new(),
        };
        let Some(front) = self.front(tx, ty) else {
            return out;
        };
        let (left, top, base, wall) = (front.left, front.top, front.base, front.last);
        let (w, foot) = (front.sprite.width as i32, &front.foot);
        let wide = foot.iter().flatten().count() as i32;
        let roof = wide * ROOF_DEPTH.0 / ROOF_DEPTH.1;
        let tall = base + 1 - roof;
        let depth = roof / 2;
        let long = (self.sun).stretch((tall / 2).clamp(LONG_SHADOW.0, LONG_SHADOW.1));
        let (width, high) = (w + long + 1, long + depth);
        // In shadow: `x` in the sprite's columns, `up` rows over the foot. The front, laid down,
        // and the same from every row of the building's depth behind it.
        let mut dark = vec![false; (width * (high + 1)) as usize];
        for (x, foot) in (0..w).zip(foot) {
            let Some(foot) = *foot else { continue };
            let own = front.stands(x);
            for u in 0..=long {
                let y = own - u * base / long;
                if front.solid(x, y) || (x <= wall && y > foot) {
                    let first = base - own + u;
                    for up in first..=(first + depth).min(high) {
                        dark[(up * width + x + u) as usize] = true;
                    }
                }
            }
        }
        // The buildings whose lit front this shadow can reach.
        let (below, side) = self.reach();
        let mut near = Vec::new();
        for y in ty - high.max(base) / TILE - 1..=ty + below {
            for x in tx - side..=tx + 2 * side + long / TILE + 1 {
                near.extend(self.building(x, y).filter(|_| (x, y) != (tx, ty)));
            }
        }
        // How far the next building stands, when it is only an alley away.
        // A wall between the two is no building.
        let alley = near
            .iter()
            .filter(|b| b.0.width >= BUILDING_WIDTH)
            .filter(|b| (b.3 + b.0.height as i32 - (top + base)).abs() <= TILE)
            .map(|b| b.2 - (left + wall))
            .find(|gap| (1..=ALLEY).contains(gap));
        let laid = high;
        let high = if alley.is_some() {
            base.max(laid)
        } else {
            laid
        };
        let shaded = |x: i32, up: i32| {
            (alley.is_some() && x > wall && up <= high)
                || (x < width && up <= laid && dark[(up * width + x) as usize])
        };
        out.x = left;
        out.y = top + base - high;
        out.width = width as usize;
        out.tones = vec![0; (width * (high + 1)) as usize];
        // Where the ground stops taking the shadow: water, or a scarp that rises, its face or
        // the edge of the ground on it. Down a scarp the shadow goes on, over the lower ground.
        let face = |x: i32, y: i32| {
            self.scarp_face((left + x).div_euclid(TILE), (top + y).div_euclid(TILE))
        };
        let stops = |x: i32, y: i32| {
            face(x, y) || self.strip(left + x, top + y) == -1 || self.wet(left + x, top + y)
        };
        for up in 0..=high {
            let y = base - up;
            // To the last column in shadow: high up the shape stands clear of the wall.
            let last = (wall + 1..width).rev().find(|&x| shaded(x, up));
            let past = last.map_or(wall + 1, |x| x + 1);
            let cut = (wall + 1..past).find(|&x| stops(x, y)).unwrap_or(past);
            // Past a face beside the wall itself all the ground is higher.
            if face(wall + 1, y) {
                break;
            }
            let sliver = shaded(cut, up) && cut - wall <= SHADOW_STRIP;
            let end = if sliver { wall + 1 } else { cut };
            let end = end.min(alley.map_or(width, |gap| wall + gap + 1));
            // None on the half towards the light, beside a plinth or under eaves wider than the wall.
            for x in w / 2..end {
                let (wx, wy) = (left + x, top + y);
                let before = x <= wall && foot[x as usize].is_some_and(|f| y > f);
                if before || !shaded(x, up) || Self::lit_front(&near, wx, wy) {
                    continue;
                }
                // Seen past the wall's own edge, over a lake.
                if x <= wall && !front.solid(x, y) && self.wet(wx, wy) {
                    continue;
                }
                let mut tone = 1;
                if SOFT_EDGE > 0 {
                    let order = DITHER[((wx + wy) & 3) as usize] + (wx & 3);
                    // The higher what casts it, the wider the edge fades.
                    let fade = 1 + up.min(long) * SOFT_EDGE.min(long / 3) / long;
                    let edge = (1..=fade).find(|&d| {
                        !(shaded(x + d, up) && shaded(x, up + d) && shaded(x + d, up + d))
                    });
                    if edge.is_some_and(|d| order * (fade + 1) >= d * 16) {
                        continue;
                    }
                    // Darker close to the wall, in dots at the end.
                    let near_wall = (long / 4 - (x - wall)) * 16 / (long / 8 + 1);
                    if edge.is_none() && order < near_wall {
                        tone = 2;
                    }
                }
                out.tones[((high - up) * width + x) as usize] = tone;
            }
        }
        out
    }

    /// The shadows of the other things with `wall_shadow` that can reach the window: each one's
    /// sprite, as it is drawn, moved by `building_shadow`. `shade` takes the canvas pixels in
    /// shadow, the ones the sprite covers included (the sprite is drawn over them later).
    /// Outdoors none of it lies under the sprite's own foot, column by column, not even where a
    /// part of the front stands nearer than the rest.
    /// In a village it does not fall on the ground just before another building's front either
    /// (`LIT_FRONT`). `size` is the canvas: nothing outside it is worked out.
    /// A shadow does not fall on water (tiles with `water`): the sea beside a tall lighthouse
    /// stays its own colour, by day and at night.
    fn building_shadows(
        &self,
        win: (i32, i32, i32, i32),
        cam_x: i32,
        cam_y: i32,
        size: (usize, usize),
        shade: &mut impl FnMut(i32, i32),
    ) -> Vec<bool> {
        if !self.kinds.iter().any(|k| k.def.wall_shadow) {
            return Vec::new();
        }
        let (x0, y0, x1, y1) = win;
        let (below, side) = self.reach();
        let (width, height) = size;
        let on_canvas = |x: i32, y: i32| -> Option<usize> {
            let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
            (x < width && y < height).then_some(y * width + x)
        };
        let mut casters = Vec::new();
        // The ground just before each building of a village, a flag to a pixel of the canvas.
        let mut lit = vec![false; width * height];
        for ty in (y0 - 1)..=(y1 + below) {
            for tx in (x0 - 1 - side)..=(x1 + side) {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let d = self.kind(idx).def;
                if !d.wall_shadow || d.layer != Layer::Object {
                    continue;
                }
                let Some(sp) = self.art.sprite(self.sprite_name(d, tx, ty)) else {
                    continue;
                };
                let long = self.casts_long(d, sp);
                let frame = self.pick(sp, tx, ty);
                let (mid, feet) = self.stand(d, tx, ty);
                let left = mid - sp.width as i32 / 2 - cam_x;
                let top = feet - sp.height as i32 - cam_y;
                // The foot of each column of the sprite: outdoors the ground below it stays lit.
                let foot: Vec<Option<usize>> = (0..sp.width)
                    .map(|x| {
                        (0..sp.height)
                            .rev()
                            .find(|&y| sp.pixel(frame, x, y).is_some())
                    })
                    .collect();
                if self.field.kind == MapKind::Town && sp.width >= BUILDING_WIDTH {
                    for (x, f) in foot.iter().enumerate() {
                        let Some(f) = f else { continue };
                        let ground = top + *f as i32 + 1;
                        for y in ground..ground + LIT_FRONT {
                            if let Some(at) = on_canvas(left + x as i32, y) {
                                lit[at] = true;
                            }
                        }
                    }
                }
                if !long && !self.field.open_sky() {
                    casters.push((sp, frame, left, top, foot));
                }
            }
        }
        for (sp, frame, left, top, foot) in casters {
            let (sx, sy) = building_shadow(self.field.kind, sp.height);
            let before = |x: usize, y: usize| {
                let under = foot.get(x + sx as usize).copied().flatten();
                sy == 0 && under.is_some_and(|f| y > f)
            };
            for y in 0..sp.height {
                for x in 0..sp.width {
                    if before(x, y) || sp.pixel(frame, x, y).is_none() {
                        continue;
                    }
                    let (px, py) = (left + sx + x as i32, top + sy + y as i32);
                    let Some(at) = on_canvas(px, py) else {
                        continue;
                    };
                    let cell = ((px + cam_x).div_euclid(TILE), (py + cam_y).div_euclid(TILE));
                    if !lit[at] && !self.water(cell.0, cell.1) {
                        shade(px, py);
                    }
                }
            }
        }
        lit
    }

    /// Objects that show in a window, with where they stand, ready to be sorted with people.
    /// One whose sprite and shadow lie wholly outside the window's tiles is left out, wherever
    /// its own tile is.
    /// The animals walking about, in view: on the bottom edge of their cell and centred, a
    /// step or a flight on its way, turned to the party while they react, and otherwise as
    /// they would stand still.
    pub fn animals(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        let (x0, y0, x1, y1) = win;
        let mut out = Vec::new();
        for a in self.field.animals.iter().filter(|a| !a.away) {
            // A bird in the air is kept or left out by where it is drawn, not where it lands.
            let (fx, fy, lift) = a.flight.map_or((0, 0, 0), |f| f.offset((a.x, a.y)));
            let (mut px, mut py) = (a.x * TILE + fx, a.y * TILE + fy);
            let (cx, cy) = (px.div_euclid(TILE), (py - lift).div_euclid(TILE));
            // Its shadow may still be in view under it.
            let below = py.div_euclid(TILE);
            if cx < x0 - 2 || cx > x1 + 2 || below < y0 - 1 || cy > y1 + 3 {
                continue;
            }
            let d = self.kind(a.tile).def;
            let name = self.sprite_name(d, a.start.0, a.start.1);
            let Some(sp) = self.art.sprite(name) else {
                continue;
            };
            let idle = || self.pick(sp, a.start.0, a.start.1).name.clone();
            let has = |f: &str| sp.frame(f).is_some();
            let frame = if let Some(f) = a.flight {
                let way = a.facing.name();
                // Some beats, then a glide; only beats while it climbs and as it lands.
                let beat = f.age() / 4;
                let names = if f.labours() || beat % 11 < 6 {
                    [
                        format!("fly_{way}_{}", beat % 4),
                        format!("fly_{}", beat % 2),
                    ]
                } else {
                    [format!("glide_{way}"), "fly_0".to_string()]
                };
                names.into_iter().find(|f| has(f)).unwrap_or_default()
            } else if a.step_anim > 0 {
                let (dx, dy) = a.facing.delta();
                let k = a.step_anim as i32 * TILE / a.step_frames.max(1) as i32;
                px -= dx * k;
                py -= dy * k;
                let half = u32::from(a.step_anim * 2 <= a.step_frames);
                format!("walk_{}_{half}", a.facing.name())
            } else if a.react > 0 {
                let k = (crate::field::REACT_FRAMES - a.react) * 3 / crate::field::REACT_FRAMES;
                format!("react_{}", k.min(2))
            } else {
                idle()
            };
            let frame = if has(&frame) { frame } else { idle() };
            let (mid, feet) = (px + TILE / 2, py + TILE);
            let w = sp
                .bounds(sp.frame(&frame).unwrap_or(&sp.frames[0]))
                .map(|b| b.2 as i32)
                .unwrap_or(12);
            out.push(Item {
                feet,
                x: mid - sp.width as i32 / 2,
                y: feet - sp.height as i32 - lift,
                sprite: name.to_string(),
                frame,
                recolor: Vec::new(),
                // Smaller the higher it is, down to less than half.
                shadow: Some((
                    mid,
                    feet - 2,
                    ((w * 2 / 5).clamp(4, 12) * (64 - lift) / 64).max(2),
                )),
                scenery: true,
                lit: false,
            });
        }
        out
    }

    /// What stands in the window: objects, and the trees of woods.
    pub fn objects(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        self.items(self.standing(win))
    }

    /// The same, split: the woods' trees (and whatever stands in a wood instead of a tree),
    /// then everything else. To check what the woods hide.
    pub fn woods_and_objects(&self, win: (i32, i32, i32, i32)) -> (Vec<Item>, Vec<Item>) {
        let (woods, rest) = self
            .standing(win)
            .into_iter()
            .partition(|o| o.def.forest.is_some());
        (self.items(woods), self.items(rest))
    }

    fn items(&self, standing: Vec<Standing<'a>>) -> Vec<Item> {
        standing
            .into_iter()
            .map(|o| Item {
                feet: o.feet,
                x: o.x,
                y: o.y,
                sprite: o.name.to_string(),
                frame: self.pick(o.sprite, o.tx, o.ty).name.clone(),
                recolor: Vec::new(),
                shadow: (o.def.forest.is_some() || o.def.shadow.unwrap_or(!o.def.walk)).then(
                    || {
                        let w = o
                            .sprite
                            .bounds(self.pick(o.sprite, o.tx, o.ty))
                            .map(|b| b.2 as i32)
                            .unwrap_or(12);
                        (o.mid, o.feet - 2, (w * 2 / 5).clamp(4, 12))
                    },
                ),
                scenery: true,
                lit: o.def.glow.is_some(),
            })
            .collect()
    }

    /// The objects whose sprite, or the shadow at its feet, reaches into the window.
    fn standing(&self, win: (i32, i32, i32, i32)) -> Vec<Standing<'a>> {
        let (x0, y0, x1, y1) = win;
        let (left, top, right, bottom) = (x0 * TILE, y0 * TILE, (x1 + 1) * TILE, (y1 + 1) * TILE);
        let mut out = Vec::new();
        // Tall objects reach into view from below and wide ones from the sides: an object's
        // sprite stands on its tile's bottom edge, centred on it give or take its jitter, so
        // look as far out as the largest object sprite can reach.
        let (below, side) = self.reach();
        for ty in (y0 - 1)..=(y1 + below) {
            for tx in (x0 - side)..=(x1 + side) {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let def = self.kind(idx).def;
                for (name, sprite, (mid, feet)) in self.placed(def, tx, ty) {
                    let (x, y) = (mid - sprite.width as i32 / 2, feet - sprite.height as i32);
                    // The sprite, and the shadow at its feet (at most 12 pixels to each side and
                    // 3 above and below `feet - 2`).
                    let (lo_x, hi_x) = (x.min(mid - 12), (x + sprite.width as i32).max(mid + 13));
                    let (lo_y, hi_y) = (y.min(feet - 5), feet + 2);
                    if hi_x <= left || lo_x >= right || hi_y <= top || lo_y >= bottom {
                        continue;
                    }
                    out.push(Standing {
                        tx,
                        ty,
                        def,
                        name,
                        sprite,
                        mid,
                        feet,
                        x,
                        y,
                    });
                }
            }
        }
        out
    }

    /// Leaves blown off the trees in view (tiles with `leaves`), on maps with wind. Now and
    /// then a tree lets one go from a point in its crown; it drifts slowly down and away with
    /// the wind, turning, and is gone. When, where and from which tree come only from places
    /// and the frame counter, so a moment always looks the same.
    ///
    /// The map is cut into blocks of `LEAF_BLOCK` tiles, and each block has at most one leaf
    /// in the air at a time, from one of its trees. A screen at the usual zoom touches at most
    /// four blocks, so no more than `LEAVES` leaves fly on it. Nothing depends on what is in
    /// view: a leaf never appears or vanishes in mid-air, even as the view moves.
    pub fn leaves(&self, win: (i32, i32, i32, i32)) -> Vec<Leaf> {
        if !self.field.wind {
            return Vec::new();
        }
        // Trees out of view to the left and above can blow a leaf into it.
        let (rx, ry) = LEAF_REACH;
        let standing = self.standing((win.0 - rx, win.1 - ry, win.2 + 1, win.3 + 1));
        let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
            standing.iter().map(|o| o.tx).min(),
            standing.iter().map(|o| o.tx).max(),
            standing.iter().map(|o| o.ty).min(),
            standing.iter().map(|o| o.ty).max(),
        ) else {
            return Vec::new();
        };
        let (bw, bh) = LEAF_BLOCK;
        let mut out = Vec::new();
        for by in y0.div_euclid(bh)..=y1.div_euclid(bh) {
            for bx in x0.div_euclid(bw)..=x1.div_euclid(bw) {
                let Some((tree, age)) = self.block_leaf(bx, by) else {
                    continue;
                };
                let Some(o) = standing.iter().find(|o| (o.tx, o.ty) == tree) else {
                    continue;
                };
                let Some((leaf, sp)) = o
                    .def
                    .leaves
                    .as_deref()
                    .and_then(|n| Some((n, self.art.sprite(n)?)))
                else {
                    continue;
                };
                let h = mix(o.tx as i64, o.ty as i64, 67);
                // From the middle half of the crown's width and its top half.
                let (w, ht) = (o.sprite.width as i32, o.sprite.height as i32);
                let from_x = o.x + w / 4 + ((h >> 4) % (w as u64 / 2).max(1)) as i32;
                let from_y = o.y + ((h >> 12) % (ht as u64 / 2).max(1)) as i32;
                let (a, turn) = (age as f32, (h % 628) as f32 / 100.0);
                let dx = a * 0.38 + 3.0 * (a * 0.07 + turn).sin();
                let dy = a * 0.16 + 2.0 * (a * 0.11 + turn).sin();
                let frame = &sp.frames[(age / 8) as usize % sp.frames.len()];
                out.push(Leaf {
                    tree,
                    age,
                    item: Item {
                        // In front of everything.
                        feet: i32::MAX,
                        x: from_x + dx as i32 - sp.width as i32 / 2,
                        y: from_y + dy as i32 - sp.height as i32 / 2,
                        sprite: leaf.to_string(),
                        frame: frame.name.clone(),
                        recolor: Vec::new(),
                        shadow: None,
                        scenery: true,
                        lit: false,
                    },
                });
            }
        }
        out
    }

    /// The leaf in the air over block (`bx`, `by`), if there is one: the tree it left and
    /// how many frames ago. The block lets one go on a beat of its own: a lone tree about
    /// once a minute, more trees more often, but never a second before the first is gone.
    /// Which of its trees it comes from changes with every leaf.
    fn block_leaf(&self, bx: i32, by: i32) -> Option<((i32, i32), i64)> {
        let (bw, bh) = LEAF_BLOCK;
        let trees: Vec<(i32, i32)> = (by * bh..(by + 1) * bh)
            .flat_map(|y| (bx * bw..(bx + 1) * bw).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                self.tile(x, y).is_some_and(|i| {
                    let d = self.kind(i).def;
                    d.layer == Layer::Object && d.leaves.is_some()
                })
            })
            .collect();
        if trees.is_empty() {
            return None;
        }
        let every = (LEAF_EVERY / trees.len() as i64).max(2 * LEAF_LIFE);
        let frame = self.frame as i64;
        let t = frame.rem_euclid(every) + (mix(bx as i64, by as i64, 67) % every as u64) as i64;
        let age = t % every;
        if age >= LEAF_LIFE {
            return None;
        }
        // Which leaf of the block this is: counts up by one with each.
        let nth = frame.div_euclid(every) + t / every;
        let pick = mix(nth, ((bx as i64) << 32) | (by as i64 & 0xffff_ffff), 71);
        Some((trees[(pick % trees.len() as u64) as usize], age))
    }
}

/// A leaf in the air.
pub struct Leaf {
    /// The tile of the tree it left.
    pub tree: (i32, i32),
    /// Frames since it left.
    pub age: i64,
    /// Where it is and how it looks, drawn in front of everything.
    pub item: Item,
}

/// The front of a building that casts a long shadow, in the pixels of its sprite.
struct Front<'a> {
    sprite: &'a Sprite,
    frame: &'a Frame,
    /// The world pixel of its top left.
    left: i32,
    top: i32,
    /// The lowest pixel of each column.
    foot: Vec<Option<i32>>,
    /// The lowest of them.
    base: i32,
    /// The columns the front begins and ends at: past them eaves or a sign hang.
    first: i32,
    last: i32,
}

impl Front<'_> {
    fn solid(&self, x: i32, y: i32) -> bool {
        let (w, h) = (self.sprite.width as i32, self.sprite.height as i32);
        (0..w).contains(&x)
            && (0..h).contains(&y)
            && (self.sprite.pixel(self.frame, x as usize, y as usize)).is_some()
    }

    /// Where a column stands: the lowest of the front about it, so a foot ragged with tufts and
    /// stones counts as if it were whole, and a round tower's rises to the sides. What hangs
    /// past the front stands on nothing, and counts from the front's lowest row.
    fn stands(&self, x: i32) -> i32 {
        if x < self.first || x > self.last {
            return self.base;
        }
        let about = (x - FOOT_NEAR).max(self.first)..=(x + FOOT_NEAR).min(self.last);
        let low = about.filter_map(|x| self.foot[x as usize]).max();
        low.unwrap_or(self.base)
    }
}

/// An object on the map, where its sprite stands.
struct Standing<'a> {
    tx: i32,
    ty: i32,
    def: &'a TileDef,
    name: &'a str,
    sprite: &'a Sprite,
    /// The middle of its bottom edge, and that edge, in world pixels.
    mid: i32,
    feet: i32,
    /// The top left of its sprite, in world pixels.
    x: i32,
    y: i32,
}

/// The most leaves in the air at once on a screen at the usual zoom: one for each of the
/// four blocks (`LEAF_BLOCK`) it can touch.
pub const LEAVES: usize = 4;
/// How long a leaf flies, in frames (30 a second).
pub const LEAF_LIFE: i64 = 210;
/// The blocks a map is cut into for its leaves, in tiles: as wide and tall as what a screen
/// at the usual zoom shows (twenty tiles by twelve, plus the objects reaching into it from
/// the sides and from below), so a screen touches at most two by two of them.
pub const LEAF_BLOCK: (i32, i32) = (24, 16);
/// How far a leaf drifts from its tree's sprite, in tiles to the right and down: at most
/// 83 pixels across and 38 down by the end of its flight (and 3 the other way as it turns, so
/// a tile more on the other sides).
const LEAF_REACH: (i32, i32) = (6, 3);
/// How often a block with a single tree lets a leaf go, in frames: about once a minute. A
/// block with more trees divides this among them.
const LEAF_EVERY: i64 = 1800;

/// Something standing on the map: an object, a chest or a person.
#[derive(Clone)]
pub struct Item {
    /// World y of the bottom of the sprite, for sorting.
    pub feet: i32,
    pub x: i32,
    pub y: i32,
    pub sprite: String,
    pub frame: String,
    pub recolor: Vec<(u8, u8)>,
    /// A soft oval shadow: centre x, centre y and half width, in world pixels.
    pub shadow: Option<(i32, i32, i32)>,
    /// Part of the map (from tiles.toml), drawn in the map's biome; people and chests are not.
    pub scenery: bool,
    /// Scenery that gives light: keeps its warm colours after dark.
    pub lit: bool,
}

/// The palettes items are drawn with.
#[derive(Clone, Copy)]
pub struct Palettes<'p> {
    /// Scenery: the map's biome, after dark its twilight or night colours.
    pub scene: &'p Palette,
    /// Scenery that gives light.
    pub lit: &'p Palette,
    /// People and chests.
    pub people: &'p Palette,
}

/// How much of `who` the items in front of it hide: the share of its opaque pixels under an
/// opaque pixel of an item in `front` that is drawn after it (its feet lower down).
pub fn hidden(art: &Art, who: &Item, front: &[Item]) -> f32 {
    let Some((sp, f)) = art
        .sprite(&who.sprite)
        .and_then(|sp| Some((sp, sp.frame(&who.frame)?)))
    else {
        return 0.0;
    };
    let (w, h) = (sp.width as i32, sp.height as i32);
    let covers: Vec<_> = front
        .iter()
        .filter(|o| o.feet > who.feet)
        .filter_map(|o| {
            let s = art.sprite(&o.sprite)?;
            let (ow, oh) = (s.width as i32, s.height as i32);
            let apart =
                o.x >= who.x + w || o.x + ow <= who.x || o.y >= who.y + h || o.y + oh <= who.y;
            (!apart).then_some((s, s.frame(&o.frame)?, o.x, o.y))
        })
        .collect();
    let (mut all, mut under) = (0, 0);
    for (i, px) in f.pixels.iter().enumerate() {
        if px.is_none() {
            continue;
        }
        all += 1;
        let (wx, wy) = (who.x + i as i32 % w, who.y + i as i32 / w);
        under += usize::from(covers.iter().any(|(s, fr, x, y)| {
            let (lx, ly) = (wx - x, wy - y);
            lx >= 0
                && ly >= 0
                && (lx as usize) < s.width
                && (ly as usize) < s.height
                && fr.pixels[ly as usize * s.width + lx as usize].is_some()
        }));
    }
    if all == 0 {
        0.0
    } else {
        under as f32 / all as f32
    }
}

/// The party seen through the trees: someone more than half hidden by what stands in front
/// of them shows again over it as a faint checker of their own colours, so the player never
/// loses them in a wood. Draw after `paint_items`, with the ones `hidden` picked out; `dense`
/// for the one the player moves, who shows three pixels in four.
pub fn paint_ghosts(
    c: &mut Canvas,
    art: &Art,
    pals: Palettes,
    ghosts: &[Item],
    dense: bool,
    cam_x: i32,
    cam_y: i32,
) {
    for it in ghosts {
        if let Some(sp) = art.sprite(&it.sprite) {
            let opts = DrawOpts {
                recolor: (!it.recolor.is_empty()).then_some(&it.recolor[..]),
                dither: true,
                dense,
                ..Default::default()
            };
            c.draw(pals.people, sp, &it.frame, it.x - cam_x, it.y - cam_y, opts);
        }
    }
}

/// More than this share of someone hidden by the trees in front, and they show through.
pub const GHOST_FROM: f32 = 0.5;

/// Draw shadows, then everything sorted so nearer things overlap farther ones. Scenery takes
/// the map's palettes, people and chests theirs.
pub fn paint_items(
    c: &mut Canvas,
    art: &Art,
    pals: Palettes,
    items: &mut [Item],
    cam_x: i32,
    cam_y: i32,
) {
    paint_items_with(c, art, pals, items, &mut [], cam_x, cam_y);
}

/// The same, with the grass and the earth at the foot of the buildings among them.
pub fn paint_items_with(
    c: &mut Canvas,
    art: &Art,
    pals: Palettes,
    items: &mut [Item],
    footings: &mut [Footing],
    cam_x: i32,
    cam_y: i32,
) {
    for it in items.iter() {
        if let Some((sx, sy, rx)) = it.shadow {
            let ry = 2.5f32;
            for dy in -3..=3 {
                for dx in -rx..=rx {
                    let e = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry).powi(2);
                    if e > 1.0 {
                        continue;
                    }
                    let (x, y) = (sx + dx - cam_x, sy + dy - cam_y);
                    if x >= 0 && y >= 0 && (x as usize) < c.width && (y as usize) < c.height {
                        let amt = if e > 0.6 { 0.2 } else { 0.35 };
                        let col = c.get(x as usize, y as usize).lerp(INK, amt);
                        c.set(x, y, col);
                    }
                }
            }
        }
    }
    items.sort_by_key(|it| it.feet);
    footings.sort_by_key(|f| f.feet);
    let mut footings = footings.iter().peekable();
    // Each after its building, before who stands in the door and what stands nearer.
    let mut grow = |c: &mut Canvas, before: i32| {
        while let Some(f) = footings.next_if(|f| f.feet < before) {
            for &(x, y, colour) in &f.pixels {
                let (x, y) = (x - cam_x, y - cam_y);
                if x >= 0 && y >= 0 && (x as usize) < c.width && (y as usize) < c.height {
                    let there = c.get(x as usize, y as usize);
                    c.set(x, y, colour.unwrap_or_else(|| there.lerp(INK, CONTACT)));
                }
            }
        }
    };
    for it in items.iter() {
        grow(c, it.feet + i32::from(!it.scenery));
        if let Some(sp) = art.sprite(&it.sprite) {
            let opts = DrawOpts {
                recolor: (!it.recolor.is_empty()).then_some(&it.recolor[..]),
                ..Default::default()
            };
            c.draw(
                match (it.scenery, it.lit) {
                    (false, _) => pals.people,
                    (true, false) => pals.scene,
                    (true, true) => pals.lit,
                },
                sp,
                &it.frame,
                it.x - cam_x,
                it.y - cam_y,
                opts,
            );
        }
    }
    grow(c, i32::MAX);
}
