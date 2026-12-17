use evani_core::plugin::MaterialDesc;

/// The style's named finishes for procedural draws. Use `slot()` with
/// Evani's mesh instance API or `material()` to build a standalone material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Finish {
    Plaster,
    Lacquer,
    GlazedTile,
    Foliage,
    Grass,
    Bark,
    Soil,
    Rubber,
    Asphalt,
    Stone,
    Fabric,
    Gold,
    Steel,
    Water,
    WetStone,
    Glow,
}

/// Linear colours and physical finish factors shared by the look and the
/// game's original content. The forward finish shader uses both factors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub color: [f32; 4],
    pub roughness: f32,
    pub metalness: f32,
    pub emissive: [f32; 3],
    pub unlit: bool,
}

impl Recipe {
    const fn new(rgb: [f32; 3], roughness: f32, metalness: f32) -> Self {
        Self {
            color: [rgb[0], rgb[1], rgb[2], 1.0],
            roughness,
            metalness,
            emissive: [0.0; 3],
            unlit: false,
        }
    }

    pub fn material(self, name: &str) -> MaterialDesc {
        let mut material = MaterialDesc::new(name, self.color);
        material.roughness = self.roughness;
        material.metallic = self.metalness;
        material.emissive = self.emissive;
        material.unlit = self.unlit;
        material
    }
}

/// Tints for the rural surfaces in the isles kit. All of them use
/// the same named material slots as the orchard path and kart circuit.
pub fn country_palette() -> [(u32, [f32; 3]); 11] {
    [
        (Finish::Grass.slot(), [0.72, 0.88, 0.91]),
        (Finish::Grass.slot(), [1.12, 1.06, 0.77]),
        (Finish::Asphalt.slot(), [0.58, 0.62, 0.79]),
        (Finish::Soil.slot(), [1.52, 1.396, 1.072]),
        (Finish::Stone.slot(), [1.342, 1.311, 0.982]),
        (Finish::Soil.slot(), [0.889, 0.881, 0.989]),
        (Finish::Plaster.slot(), [1.312, 1.43, 1.194]),
        (Finish::Stone.slot(), [0.871, 0.843, 0.819]),
        (Finish::Foliage.slot(), [0.93, 1.184, 0.792]),
        (Finish::Gold.slot(), [1.141, 1.117, 0.811]),
        (Finish::Lacquer.slot(), [1.186, 0.94, 1.]),
    ]
}

impl Finish {
    pub const ALL: [Self; 16] = [
        Self::Plaster,
        Self::Lacquer,
        Self::GlazedTile,
        Self::Foliage,
        Self::Grass,
        Self::Bark,
        Self::Soil,
        Self::Rubber,
        Self::Asphalt,
        Self::Stone,
        Self::Fabric,
        Self::Gold,
        Self::Steel,
        Self::Water,
        Self::WetStone,
        Self::Glow,
    ];

    pub const fn slot(self) -> u32 {
        self as u32
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Plaster => "plaster",
            Self::Lacquer => "lacquer",
            Self::GlazedTile => "glazed_tile",
            Self::Foliage => "foliage",
            Self::Grass => "grass",
            Self::Bark => "bark",
            Self::Soil => "soil",
            Self::Rubber => "rubber",
            Self::Asphalt => "asphalt",
            Self::Stone => "stone",
            Self::Fabric => "fabric",
            Self::Gold => "gold",
            Self::Steel => "steel",
            Self::Water => "water",
            Self::WetStone => "wet_stone",
            Self::Glow => "glow",
        }
    }

    pub const fn recipe(self) -> Recipe {
        match self {
            Self::Plaster => Recipe::new([0.92, 0.69, 0.46], 0.82, 0.0),
            Self::Lacquer => Recipe::new([0.80, 0.012, 0.025], 0.16, 0.0),
            Self::GlazedTile => Recipe::new([0.68, 0.020, 0.019], 0.24, 0.0),
            Self::Foliage => Recipe::new([0.041, 0.35, 0.014], 0.255, 0.0),
            Self::Grass => Recipe::new([0.115, 0.408, 0.028], 0.76, 0.0),
            Self::Bark => Recipe::new([0.36, 0.108, 0.039], 0.45, 0.0),
            Self::Soil => Recipe::new([0.433, 0.166, 0.099], 0.65, 0.0),
            Self::Rubber => Recipe::new([0.032, 0.038, 0.052], 0.94, 0.0),
            Self::Asphalt => Recipe::new([0.128, 0.131, 0.169], 0.94, 0.0),
            Self::Stone => Recipe::new([0.62, 0.438, 0.373], 0.76, 0.0),
            Self::Fabric => Recipe::new([0.86, 0.84, 0.77], 0.91, 0.0),
            Self::Gold => Recipe::new([0.96, 0.46, 0.020], 0.27, 0.72),
            Self::Steel => Recipe::new([0.47, 0.53, 0.61], 0.39, 0.76),
            Self::Water => Recipe::new([0.015, 0.42, 0.84], 0.18, 0.18),
            Self::WetStone => Recipe::new([0.38, 0.34, 0.41], 0.31, 0.0),
            Self::Glow => Recipe {
                emissive: [0.0; 3],
                unlit: true,
                ..Recipe::new([1.72, 1.22, 0.63], 1.0, 0.0)
            },
        }
    }

    pub fn material(self) -> MaterialDesc {
        self.recipe().material(self.name())
    }
}
