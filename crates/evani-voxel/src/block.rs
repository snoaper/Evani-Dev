//! A voxel block kind as plain data: what an Evani.commons voxel block item
//! is (docs/VOXEL_STYLE.md "Voxel blocks as Evani.commons items"). Its file
//! in evani-procedural-lib holds one `const` [`Block`]; the library draws it
//! with [`crate::mesh::shell`] and its tests hold it to [`Block::findings`].

use crate::palette::{self, Bands, Finding};
use crate::size::Size;

/// The library category every voxel block item is in: its key is
/// `voxel-<id>`, its id `block-<name>` (`voxel-block-stone`).
pub const CATEGORY: &str = "voxel";
/// The Evani art style the blocks are native in (Voxel).
pub const STYLE: &str = "WK08";
/// The most light a block gives (L9: cell light 0 to 15).
pub const MAX_LIGHT: u8 = 15;

/// A face pattern family (S4; Satoshi's Deep `blocks/families.json`): all
/// 24 of the game's families, each drawn by [`crate::surface`] as the game
/// draws it. `Cobble` and `Courses` have no code of their own: they are the
/// common cell path with their numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Soft blotches; some blocks are split into four smaller stones.
    Mottle,
    /// Rounded stones in a running bond (the common cell path).
    Cobble,
    /// Bricks and tiles in courses (the common cell path).
    Courses,
    /// Wood grain along boards.
    Grain,
    /// Overlapping roof shingles or barrel tiles.
    Shingle,
    /// Fine speckle, sometimes clumps.
    Speckle,
    /// Grass tufts.
    Tufts,
    /// Nuggets in a host rock ([`Block::host`]).
    Ore,
    /// Molten rock that glows and churns.
    Molten,
    /// Layers of sediment.
    Strata,
    /// Crystals in a host rock ([`Block::host`]).
    Crystal,
    /// Round blobs or leaves.
    Blobs,
    /// Pits and pores, some glowing in the accent.
    Pits,
    /// Light and dark flecks.
    Flecks,
    /// Gills or blades, lighter towards one end.
    Gills,
    /// Metal plates: brushing, trim, brackets, rust, rivets.
    Plates,
    /// Openings in a frame: louvres, bars, a grate.
    Slots,
    /// Electronics: circuit traces, rows of lights, lines of text.
    Traces,
    /// Painted stripes, chevrons, bands, a checker, a pipe.
    Stripes,
    /// A web of veins between irregular cells.
    Veins,
    /// Wood end on (growth rings) or along its bark.
    Rings,
    /// Threads or boards crossing, or loose strands.
    Weave,
    /// Rows of book spines in a frame.
    Spines,
    /// Glassy or cut facets.
    Facets,
}

impl Family {
    /// Every family, in Satoshi's Deep's order (its id is the index).
    pub const ALL: [Family; 24] = [
        Family::Mottle,
        Family::Cobble,
        Family::Courses,
        Family::Grain,
        Family::Shingle,
        Family::Speckle,
        Family::Tufts,
        Family::Ore,
        Family::Molten,
        Family::Strata,
        Family::Crystal,
        Family::Blobs,
        Family::Pits,
        Family::Flecks,
        Family::Gills,
        Family::Plates,
        Family::Slots,
        Family::Traces,
        Family::Stripes,
        Family::Veins,
        Family::Rings,
        Family::Weave,
        Family::Spines,
        Family::Facets,
    ];

    /// Its name in `families.json` (`plates`).
    pub const fn name(self) -> &'static str {
        match self {
            Family::Mottle => "mottle",
            Family::Cobble => "cobble",
            Family::Courses => "courses",
            Family::Grain => "grain",
            Family::Shingle => "shingle",
            Family::Speckle => "speckle",
            Family::Tufts => "tufts",
            Family::Ore => "ore",
            Family::Molten => "molten",
            Family::Strata => "strata",
            Family::Crystal => "crystal",
            Family::Blobs => "blobs",
            Family::Pits => "pits",
            Family::Flecks => "flecks",
            Family::Gills => "gills",
            Family::Plates => "plates",
            Family::Slots => "slots",
            Family::Traces => "traces",
            Family::Stripes => "stripes",
            Family::Veins => "veins",
            Family::Rings => "rings",
            Family::Weave => "weave",
            Family::Spines => "spines",
            Family::Facets => "facets",
        }
    }
}

/// A four-step ramp (sRGB `0xRRGGBB`), darkest first: shade, base, lit,
/// highlight (P1).
pub type Ramp = [u32; 4];

/// How many family numbers a look carries ([`Look::n`]).
pub const NUMBERS: usize = 12;

/// What an overlay draws over a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKind {
    /// Wandering cracks along a grid.
    Cracks,
    /// Moss patches, thicker towards a side's top (none on a bottom).
    Moss,
    /// A 16 by 16 mark on every face ([`Overlay::mark`]).
    Stamp,
    /// Soot streaks down a side from its top; a top all over.
    Soot,
}

/// An overlay drawn over a face look (Satoshi's Deep `Overlay`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Overlay {
    pub kind: OverlayKind,
    /// The ramp its texels take (moss, soot, a stamp's third marks).
    pub ramp: Ramp,
    /// Cracks: how far a crack wanders between crossings (texels); a
    /// stamp: how much its third marks flicker.
    pub wander: f32,
    /// Its numbers (cracks: grid, across and down shares, ramp place; moss:
    /// patch size, cover, reach down a side, ramp place; soot: reach, streak
    /// width, darkening, ramp place; stamp: its number in the game, then the
    /// ramp places of its own-shade, accent and third marks).
    pub n: [f32; 4],
    /// A stamp's mark, 16 by 16 texels at 2 bits each, row by row (two
    /// words a row, low bits first): 0 the look shows through, 1 its own
    /// shade, 2 the accent, 3 the overlay's ramp. Other overlays: zeros.
    pub mark: [u16; 32],
}

impl Overlay {
    /// The stamp code (0 to 3) at texel (`x`, `y`) of the 16 by 16 mark.
    pub const fn code(&self, x: usize, y: usize) -> u8 {
        let (x, y) = (x % 16, y % 16);
        ((self.mark[y * 2 + x / 8] >> (2 * (x % 8))) & 3) as u8
    }
}

/// Below a lip a side shows another block's look ([`Block::lip`]): a grass
/// block's earth, a mushroom's gills under its cap's rim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lip {
    /// Texels from the top edge the lip covers at least.
    pub min: f32,
    /// How many more it may cover, by chance per texel column.
    pub range: f32,
    /// Which face of the block below the lip shows.
    pub face: Face,
}

/// Another block a block shows part of (its ramp, seed and looks): the rock
/// an ore's nuggets or a crystal sit in ([`Block::host`]), the block below a
/// lip ([`Block::lip`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Other {
    pub ramp: Ramp,
    /// Its seed (for a block from Satoshi's Deep, its kind id): the texels
    /// below a lip are built to it.
    pub seed: u32,
    /// Its looks: top, side, bottom.
    pub looks: [Look; 3],
}

/// The numbers of a face look (Satoshi's Deep `families.json` "common"):
/// `cell` texels across and down of one cell; `bond` texels every other row
/// is shifted; `shift` (above 0) each row starts at its own random place up
/// to this many texels along; `tone` how far each cell's own tone moves it
/// along the ramp (steps); `edge` the lighter upper-left edge; `seam` the
/// dark lower-right seam; `grain` one-texel noise; `blotch` four-texel
/// blotches; `line` edge and seam width (texels); `swap` turned a quarter.
/// `n`: the family's own numbers in `families.json` order (Mottle: the
/// share of blocks split into four, and a split stone's width in texels).
/// `accent`: the look's second material (trim, brackets, stripes, traces, a
/// stamp's accent marks); `None`, the block's own ramp. `overlay`: drawn over
/// the look. `lip`: a side shows [`Block::lip`] below it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub family: Family,
    pub cell: [f32; 2],
    pub bond: f32,
    pub shift: f32,
    pub tone: f32,
    pub edge: f32,
    pub seam: f32,
    pub grain: f32,
    pub blotch: f32,
    pub line: f32,
    pub swap: bool,
    pub n: [f32; NUMBERS],
    pub accent: Option<Ramp>,
    pub overlay: Option<Overlay>,
    pub lip: Option<Lip>,
}

impl Look {
    /// The Mottle family's defaults (S2, Large: tone 0.5, edge 0.6, seam
    /// 1.2, one-texel lines).
    pub const MOTTLE: Look = Look {
        family: Family::Mottle,
        cell: [16.0, 16.0],
        bond: 0.0,
        shift: 0.0,
        tone: 0.5,
        edge: 0.6,
        seam: 1.2,
        grain: 0.18,
        blotch: 0.25,
        line: 1.0,
        swap: false,
        n: [0.4, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        accent: None,
        overlay: None,
        lip: None,
    };

    /// Medium cubes (S2, S7): a cube is its own cell, tone 0.4, edge 0.3,
    /// seam 0.9, half-texel lines.
    pub const MEDIUM: Look = Look {
        family: Family::Mottle,
        cell: [4.0, 4.0],
        bond: 0.0,
        shift: 0.0,
        tone: 0.4,
        edge: 0.3,
        seam: 0.9,
        grain: 0.12,
        blotch: 0.0,
        line: 0.5,
        swap: false,
        n: [0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        accent: None,
        overlay: None,
        lip: None,
    };

    /// Fine and Tiny cubes (S2, S7): one texel a cube, tone 0.45 only.
    pub const FINE: Look = Look {
        family: Family::Mottle,
        cell: [1.0, 1.0],
        bond: 0.0,
        shift: 0.0,
        tone: 0.45,
        edge: 0.0,
        seam: 0.0,
        grain: 0.0,
        blotch: 0.0,
        line: 0.0,
        swap: false,
        n: [0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        accent: None,
        overlay: None,
        lip: None,
    };

    /// The look Medium and Fine cubes take whatever their kind's (S7: their
    /// own detail, never a pattern from the 1 m grid), as Satoshi's Deep
    /// draws them; `None` for Large and Tiny. A Tiny block is on its own
    /// 32-texel grid, one texel a cube, and draws its record's looks there
    /// (thin grass blades, gills): the pattern is its cubes' own detail.
    pub const fn small(size: Size) -> Option<&'static Look> {
        match size {
            Size::Large | Size::Tiny => None,
            Size::Medium => Some(&Look::MEDIUM),
            Size::Fine => Some(&Look::FINE),
        }
    }
}

/// Which face of a block (the looks are kept per face).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,
    Side,
    Bottom,
}

impl Face {
    pub const ALL: [Face; 3] = [Face::Top, Face::Side, Face::Bottom];

    /// Its index in [`Block::looks`].
    pub const fn index(self) -> usize {
        match self {
            Face::Top => 0,
            Face::Side => 1,
            Face::Bottom => 2,
        }
    }
}

/// A voxel block kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    /// Its library key and Evani.commons item key: `voxel-<id>`.
    pub key: &'static str,
    /// Its id inside the library's `voxel` category: `block-<name>`.
    pub id: &'static str,
    /// Its plain name ("Stone").
    pub name: &'static str,
    /// Its default seed: the build every studio and Commons picture shows
    /// (a game re-seeds it through the library's `seed` param). For a block
    /// from Satoshi's Deep, the game's own kind id, so the default is the
    /// game's texels exactly.
    pub seed: u32,
    /// The four-step ramp (sRGB `0xRRGGBB`), darkest first: shade, base,
    /// lit, highlight (P1).
    pub ramp: [u32; 4],
    /// Its cube size (F1).
    pub size: Size,
    /// Its face looks: top, side, bottom.
    pub looks: [Look; 3],
    /// How strongly it glows (0: not at all; drawn unlit, G1).
    pub glow: f32,
    /// The light it gives (0 to 15, L9).
    pub light: u8,
    /// Deliberately dark (bedrock, coal): its lit step may be under 0.40 (P5).
    pub dark: bool,
    /// The rock an ore's nuggets or a crystal sit in, and a bookshelf's
    /// other books (Ore, Crystal, Spines); `None` when it has none.
    pub host: Option<Other>,
    /// The block a side shows below its look's [`Lip`]; `None` when no
    /// look has a lip.
    pub lip: Option<Other>,
}

/// sRGB 0..1 to linear light.
pub fn linear(s: f64) -> f32 {
    (if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }) as f32
}

/// The colour (linear) at place `t` on `ramp` (0 shade .. 3 highlight),
/// between steps as Satoshi's Deep's `sd_ramp` does.
pub fn ramp_at(ramp: &Ramp, t: f32) -> [f32; 3] {
    let r = ramp.map(|c| palette::rgb(c).map(linear));
    let x = t.clamp(0.0, 3.0);
    let i = x.floor().min(2.0) as usize;
    let f = x - i as f32;
    [0, 1, 2].map(|c| r[i][c] + (r[i + 1][c] - r[i][c]) * f)
}

impl Block {
    /// The ramp in linear light.
    pub fn ramp_linear(&self) -> [[f32; 3]; 4] {
        self.ramp.map(|c| palette::rgb(c).map(linear))
    }

    /// The colour (linear) at place `t` on the ramp (0 shade .. 3
    /// highlight), between steps as Satoshi's Deep's `sd_ramp` does.
    pub fn ramp_at(&self, t: f32) -> [f32; 3] {
        ramp_at(&self.ramp, t)
    }

    /// The face look of `face` at this block's size: a Medium or Fine cube
    /// takes the small look (S7) unless the look is Molten; a Tiny cube its
    /// record's.
    pub fn look(&self, face: Face) -> &Look {
        let own = &self.looks[face.index()];
        if own.family == Family::Molten {
            return own;
        }
        Look::small(self.size).unwrap_or(own)
    }

    /// Every ramp the block draws with besides its own: each look's accent
    /// and overlay, its host's and the block's below its lip (and theirs).
    pub fn other_ramps(&self) -> Vec<Ramp> {
        let mut out: Vec<Ramp> = Vec::new();
        let mut looks: Vec<&Look> = self.looks.iter().collect();
        let mut ramps: Vec<Ramp> = Vec::new();
        for o in [&self.host, &self.lip].into_iter().flatten() {
            ramps.push(o.ramp);
            looks.extend(o.looks.iter());
        }
        for l in looks {
            ramps.extend(l.accent);
            ramps.extend(l.overlay.map(|o| o.ramp));
        }
        for r in ramps {
            if r != self.ramp && !out.contains(&r) {
                out.push(r);
            }
        }
        out
    }

    /// Everything wrong with the block against the standard: its key and
    /// id, its light, and its ramp (P1 to P5 against `bands`).
    pub fn findings(&self, bands: &Bands) -> Vec<Finding> {
        let mut out = Vec::new();
        let name_ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !self.id.starts_with("block-") || !name_ok(self.id) || self.key != format!("{CATEGORY}-{}", self.id) {
            out.push(Finding::new(
                true,
                format!("\"{}\": key and id must be `voxel-block-<name>` and `block-<name>` (got id \"{}\")", self.key, self.id),
                "Name the block `voxel-block-<name>` (lower case, digits and -), its id `block-<name>` (docs/VOXEL_STYLE.md \"Voxel blocks as Evani.commons items\").",
            ));
        }
        if self.light > MAX_LIGHT {
            out.push(Finding::new(true, format!("\"{}\" gives light {} (band 0 to 15)", self.key, self.light), "Give a light level from 0 to 15 (docs/VOXEL_STYLE.md L9)."));
        }
        if !(0.0..=1.5).contains(&self.glow) {
            out.push(Finding::new(true, format!("\"{}\" glow {} (band 0 to 1.5)", self.key, self.glow), "Keep glow from 0 to 1.5 times white (docs/VOXEL_STYLE.md G2)."));
        }
        let rgb = self.ramp.map(palette::rgb);
        out.extend(palette::ramp_findings(self.key, &rgb, self.glow > 0.0, self.dark, bands));
        let uses = |f: Family| self.looks.iter().any(|l| l.family == f);
        if (uses(Family::Ore) || uses(Family::Crystal) || uses(Family::Spines)) && self.host.is_none() {
            out.push(Finding::new(
                true,
                format!("\"{}\" has nuggets, crystals or spines but no host", self.key),
                "Give an Ore, Crystal or Spines block its `host: Some(Other { .. })`: the rock the nuggets or crystals sit in, the other books' block.",
            ));
        }
        if self.looks.iter().any(|l| l.lip.is_some()) && self.lip.is_none() {
            out.push(Finding::new(
                true,
                format!("\"{}\" has a lip but no block below it", self.key),
                "Give a block with a lip its `lip: Some(Other { .. })`: the block its sides show below the lip.",
            ));
        }
        let overlays = self.looks.iter().chain(self.host.iter().chain(self.lip.iter()).flat_map(|o| o.looks.iter())).filter_map(|l| l.overlay);
        if overlays.into_iter().any(|o| (o.kind == OverlayKind::Stamp) == (o.mark == [0; 32])) {
            out.push(Finding::new(
                true,
                format!("\"{}\" has a stamp with no mark, or a mark on another overlay", self.key),
                "Give a stamp overlay its 16 by 16 `mark` and every other overlay `mark: [0; 32]`.",
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const STONE: Block = Block {
        key: "voxel-block-stone",
        id: "block-stone",
        name: "Stone",
        seed: 2,
        ramp: [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7],
        size: Size::Large,
        looks: [Look::MOTTLE; 3],
        glow: 0.0,
        light: 0,
        dark: false,
        host: None,
        lip: None,
    };

    #[test]
    fn a_good_block_has_no_findings_and_a_bad_one_names_each_fault() {
        assert!(STONE.findings(&Bands::STANDARD).is_empty());
        let bad = Block { key: "stone", id: "stone", light: 16, glow: 2.0, ramp: [0x505050, 0x606060, 0x707070, 0xc0c0c0], ..STONE };
        let f = bad.findings(&Bands::STANDARD);
        assert!(f.iter().any(|x| x.what.contains("key and id") && x.fails), "{f:#?}");
        assert!(f.iter().any(|x| x.what.contains("light 16")), "{f:#?}");
        assert!(f.iter().any(|x| x.what.contains("glow 2")), "{f:#?}");
        assert!(f.iter().any(|x| x.what.contains("rises") && x.fails), "{f:#?}");
    }

    #[test]
    fn the_ramp_runs_from_shade_to_highlight_in_linear_light() {
        let r = STONE.ramp_linear();
        assert_eq!(STONE.ramp_at(0.0), r[0]);
        assert_eq!(STONE.ramp_at(3.0), r[3]);
        assert_eq!(STONE.ramp_at(9.0), r[3]);
        let mid = STONE.ramp_at(1.5);
        assert!((0..3).all(|c| mid[c] > r[1][c].min(r[2][c]) - 1e-6 && mid[c] < r[1][c].max(r[2][c]) + 1e-6));
        assert_eq!(STONE.look(Face::Top), &Look::MOTTLE);
        assert_eq!(Block { size: Size::Fine, ..STONE }.look(Face::Top), &Look::FINE);
        assert_eq!(Block { size: Size::Medium, ..STONE }.look(Face::Top), &Look::MEDIUM);
        // A Tiny block draws its record's look on its own grid.
        assert_eq!(Block { size: Size::Tiny, ..STONE }.look(Face::Top), &Look::MOTTLE);
    }
}
