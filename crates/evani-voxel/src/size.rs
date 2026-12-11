//! The four block sizes (docs/VOXEL_STYLE.md F1, S1, L5, L7). Every size is
//! a power of two of the metre, so all four nest exactly; one size per
//! model.

/// Texels to the metre on the world's grid and on Large, Medium and Fine
/// faces (S1): a 1 m face is 16 x 16, a 25 cm face 4 x 4, a 6.25 cm face one.
pub const TEXELS_PER_M: u32 = 16;
/// Texels to the metre on Tiny faces (S1): a Tiny face is half a world
/// texel, so it has its own grid, one texel a cube.
pub const TINY_TEXELS_PER_M: u32 = 32;
/// The most cubes along one side of a model (F1).
pub const MAX_CUBES_PER_SIDE: u32 = 256;

/// A block size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Size {
    /// 1 m: the world's blocks.
    Large,
    /// 25 cm.
    Medium,
    /// 6.25 cm.
    Fine,
    /// 3.125 cm (2026-12-10): half of Fine, for detail seen close up and
    /// for heroes that need it.
    Tiny,
}

impl Size {
    /// Every size, largest first.
    pub const ALL: [Size; 4] = [Size::Large, Size::Medium, Size::Fine, Size::Tiny];

    /// The standard's id: `L`, `M`, `F`, `T`.
    pub const fn id(self) -> &'static str {
        match self {
            Size::Large => "L",
            Size::Medium => "M",
            Size::Fine => "F",
            Size::Tiny => "T",
        }
    }

    /// Its plain name.
    pub const fn name(self) -> &'static str {
        match self {
            Size::Large => "Large",
            Size::Medium => "Medium",
            Size::Fine => "Fine",
            Size::Tiny => "Tiny",
        }
    }

    /// How many fit along a Large block's edge.
    pub const fn per_large(self) -> u32 {
        match self {
            Size::Large => 1,
            Size::Medium => 4,
            Size::Fine => 16,
            Size::Tiny => 32,
        }
    }

    /// The cube's edge (m).
    pub fn edge_m(self) -> f32 {
        1.0 / self.per_large() as f32
    }

    /// Texels to the metre on its faces (S1).
    pub const fn texels_per_m(self) -> u32 {
        match self {
            Size::Tiny => TINY_TEXELS_PER_M,
            _ => TEXELS_PER_M,
        }
    }

    /// Texels along one edge of one cube's face: 16, 4, 1 and 1.
    pub const fn texels_per_cube(self) -> u32 {
        let t = self.texels_per_m() / self.per_large();
        if t == 0 { 1 } else { t }
    }

    /// The darkest inner corner as a share of the open face (L5).
    pub const fn corner_shade(self) -> f32 {
        match self {
            Size::Large => 0.55,
            Size::Medium => 0.68,
            Size::Fine => 0.80,
            Size::Tiny => 0.84,
        }
    }

    /// Cubes over which a model's foot comes back to full brightness (L7):
    /// the square root of the edge in metres, in cubes.
    pub fn contact_reach_cubes(self) -> f32 {
        1.0 / self.edge_m().sqrt()
    }

    /// The largest model of this size (m): [`MAX_CUBES_PER_SIDE`] cubes,
    /// capped at 8 m for Tiny (the standard's `largest_model_m`).
    pub fn largest_model_m(self) -> f32 {
        match self {
            Size::Tiny => 8.0,
            _ => MAX_CUBES_PER_SIDE as f32 * self.edge_m(),
        }
    }

    /// The size whose standard id is `id`.
    pub fn from_id(id: &str) -> Option<Size> {
        Size::ALL.into_iter().find(|s| s.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_sizes_nest_and_carry_the_standards_numbers() {
        let edges: Vec<f32> = Size::ALL.iter().map(|s| s.edge_m()).collect();
        assert_eq!(edges, [1.0, 0.25, 0.0625, 0.03125]);
        // Exact 4x, 4x and 2x steps: every size nests in the one above.
        for w in Size::ALL.windows(2) {
            assert_eq!(w[1].per_large() % w[0].per_large(), 0);
        }
        assert_eq!(Size::ALL.map(Size::texels_per_cube), [16, 4, 1, 1]);
        assert_eq!(Size::ALL.map(Size::corner_shade), [0.55, 0.68, 0.80, 0.84]);
        let reach: Vec<f32> = Size::ALL.iter().map(|s| (s.contact_reach_cubes() * 100.0).round() / 100.0).collect();
        assert_eq!(reach, [1.0, 2.0, 4.0, 5.66]);
        assert_eq!(Size::ALL.map(Size::largest_model_m), [256.0, 64.0, 16.0, 8.0]);
        // Every corner of every size is a whole number of 1/32 m.
        for s in Size::ALL {
            assert_eq!((s.edge_m() * 32.0).fract(), 0.0, "{s:?}");
        }
        assert_eq!(Size::from_id("T"), Some(Size::Tiny));
        assert_eq!(Size::from_id("X"), None);
    }
}
