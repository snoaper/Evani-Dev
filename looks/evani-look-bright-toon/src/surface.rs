//! Opt-in procedural surface detail for Evani's forward meshes.

use evani_render::kit_material::{KitDataError, KitMaterial};

/// Pattern parameters. `scale` is the repeat frequency per world metre.
#[cfg(feature = "textures")]
#[derive(Debug, Clone, Copy)]
pub struct Texture {
    pub scale: f32,
    pub joint_width: f32,
    pub contrast: f32,
    pub seed: u16,
}

#[cfg(feature = "textures")]
impl Default for Texture {
    fn default() -> Self {
        Self {
            scale: 2.0,
            joint_width: 0.065,
            contrast: 0.48,
            seed: 1,
        }
    }
}

/// A world-space boundary from paving into a dirt path. The heading points
/// toward the dirt side in the horizontal XZ plane.
#[cfg(feature = "layering")]
#[derive(Debug, Clone, Copy)]
pub struct PavingEdge {
    pub origin: [f32; 2],
    pub heading: f32,
    pub width: f32,
}

/// Wetting around a waterline and a grass lip near downward-facing edges.
#[cfg(feature = "layering")]
#[derive(Debug, Clone, Copy)]
pub struct Layering {
    pub waterline: f32,
    pub wet_width: f32,
    pub wet_strength: f32,
    pub grass_edge_strength: f32,
    pub paving_edge: Option<PavingEdge>,
}

#[cfg(feature = "layering")]
impl Default for Layering {
    fn default() -> Self {
        Self {
            waterline: 0.0,
            wet_width: 0.42,
            wet_strength: 0.54,
            grass_edge_strength: 0.32,
            paving_edge: None,
        }
    }
}

/// Centre and radius of a world-space painted sky. The dome shares the look's
/// unlit material. Only fragments on its distant surface use the gradient.
#[cfg(feature = "textures")]
#[derive(Debug, Clone, Copy)]
pub struct PaintedSky {
    pub center: [f32; 3],
    pub radius: f32,
    pub horizon: [f32; 3],
    pub zenith: [f32; 3],
}

#[cfg(feature = "textures")]
impl Default for PaintedSky {
    fn default() -> Self {
        Self {
            center: [0.0, 6.0, 0.0],
            radius: 350.0,
            horizon: [0.113, 0.54, 1.07],
            zenith: [0.002, 0.158, 0.807],
        }
    }
}

#[cfg(feature = "textures")]
impl PaintedSky {
    /// Upload once and draw one inside-facing sphere at the chosen centre.
    pub fn dome(
        self,
        library: &mut evani_render::mesh::MeshLibrary,
    ) -> Option<evani_render::world::MeshInstance> {
        let mut sky = evani_render::mesh::sphere(48, 24);
        for triangle in sky.indices.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
        let mut part = evani_render::world::MeshInstance::new(library.add(sky)?, self.center);
        part.material = crate::Finish::Glow.slot();
        part.scale = [self.radius.max(1.0) * 2.0; 3];
        Some(part)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SurfaceControls {
    #[cfg(feature = "textures")]
    pub sky: Option<PaintedSky>,
    #[cfg(feature = "textures")]
    pub texture: Texture,
    #[cfg(feature = "layering")]
    pub layering: Layering,
}

impl SurfaceControls {
    /// Upload the small control table. Projects can call this on existing
    /// surfaces after a parameter edit without rebuilding the shader.
    pub fn apply(self, target: &mut KitMaterial) -> Result<(), KitDataError> {
        #[cfg(feature = "textures")]
        let texture = [
            self.texture.scale.max(0.001),
            self.texture.joint_width.clamp(0.01, 0.35),
            self.texture.contrast.clamp(0.0, 1.0),
            f32::from(self.texture.seed),
        ];
        #[cfg(not(feature = "textures"))]
        let texture = [0.0; 4];
        #[cfg(feature = "layering")]
        let layering = [
            self.layering.waterline,
            self.layering.wet_width.max(0.001),
            self.layering.wet_strength.clamp(0.0, 1.0),
            self.layering.grass_edge_strength.clamp(0.0, 1.0),
        ];
        #[cfg(not(feature = "layering"))]
        let layering = [0.0; 4];
        #[cfg(feature = "layering")]
        let (paving, paving_direction) =
            self.layering
                .paving_edge
                .map_or(([0.0; 4], [0.0; 4]), |edge| {
                    let (sin, cos) = edge.heading.sin_cos();
                    (
                        [edge.origin[0], edge.origin[1], edge.width.max(0.001), 1.0],
                        [sin, cos, 0.0, 0.0],
                    )
                });
        #[cfg(not(feature = "layering"))]
        let (paving, paving_direction) = ([0.0; 4], [0.0; 4]);
        #[cfg(feature = "textures")]
        let sky = self.sky.map_or([[0.0; 4]; 3], |sky| {
            let [x, y, z] = sky.center;
            let rgb = |v: [f32; 3]| [v[0], v[1], v[2], 0.0];
            [
                [x, y, z, sky.radius.max(1.0)],
                rgb(sky.horizon),
                rgb(sky.zenith),
            ]
        });
        #[cfg(not(feature = "textures"))]
        let sky = [[0.0; 4]; 3];
        let controls = [
            texture,
            layering,
            paving,
            paving_direction,
            sky[0],
            sky[1],
            sky[2],
        ];
        if target.data().len() >= controls.len() {
            target.data_mut()[..controls.len()].copy_from_slice(&controls);
            Ok(())
        } else {
            target.set_data(controls.to_vec())
        }
    }

    /// Install Bright Toon's material source in the app's forward hook.
    pub fn install(self, target: &mut KitMaterial) -> Result<(), KitDataError> {
        target.set_data(Vec::new())?;
        self.apply(target)?;
        let mut source = String::new();
        #[cfg(feature = "textures")]
        source.push_str(include_str!("textures.wgsl"));
        #[cfg(feature = "layering")]
        source.push_str(include_str!("layering.wgsl"));
        source.push_str("\nfn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> {\n    var rgb = vec3<f32>(1.0);\n");
        #[cfg(feature = "textures")]
        source.push_str("    rgb *= bt_pattern(p, n, material, kit_data[0]);\n");
        #[cfg(feature = "layering")]
        source.push_str("    rgb = bt_paving(p, n, material, rgb, kit_data[2], kit_data[3].xy);\n    rgb *= bt_layer(p, n, material, kit_data[1]);\n");
        source.push_str("    return vec4<f32>(rgb, 1.0);\n}\n");
        target.set_wgsl(source);
        Ok(())
    }
}

/// Baked contact occlusion for a garden. Stamps accumulate once when the
/// game places its props. The GPU does a single interpolated lookup instead
/// of evaluating every individual tree or ground-cover clump per fragment.
#[cfg(feature = "layering")]
pub struct GroundShade {
    origin: [f32; 2],
    extent: [f32; 2],
    cells: usize,
    weights: Vec<f32>,
}

#[cfg(feature = "layering")]
impl GroundShade {
    pub fn new(origin: [f32; 2], extent: [f32; 2], resolution: usize) -> Self {
        let cells = resolution.clamp(16, 512).next_multiple_of(4);
        Self {
            origin,
            extent: extent.map(|v| v.max(0.01)),
            cells,
            weights: vec![0.0; cells * cells],
        }
    }

    pub fn stamp(&mut self, center: [f32; 2], radii: [f32; 2], strength: f32) {
        let scale = self.extent.map(|v| (self.cells - 1) as f32 / v);
        let x = (center[0] - self.origin[0]) * scale[0];
        let z = (center[1] - self.origin[1]) * scale[1];
        let rx = (radii[0] * scale[0]).max(0.5);
        let rz = (radii[1] * scale[1]).max(0.5);
        let end = |v: f32| ((v.ceil() as usize).saturating_add(1)).min(self.cells);
        for j in (z - rz) as usize..end(z + rz) {
            for i in (x - rx) as usize..end(x + rx) {
                let d = ((i as f32 - x) / rx).powi(2) + ((j as f32 - z) / rz).powi(2);
                let falloff = (1.0 - d).max(0.0);
                let texel = &mut self.weights[j * self.cells + i];
                *texel = texel.max(strength.clamp(0.0, 1.0) * falloff * falloff);
            }
        }
    }

    /// Upload after SurfaceControls::install. Subsequent control edits keep
    /// the baked coverage. Four coverage values fit in one storage record.
    pub fn install(self, target: &mut KitMaterial) -> Result<(), KitDataError> {
        let mut data = target.data().to_vec();
        data.resize(7, [0.0; 4]);
        data.push([
            self.origin[0],
            self.origin[1],
            self.extent[0],
            self.extent[1],
        ]);
        data.push([self.cells as f32, 0.0, 0.0, 0.0]);
        data.extend(self.weights.as_chunks::<4>().0.iter().copied());
        target.set_data(data)
    }
}

#[cfg(all(test, feature = "layering"))]
mod tests {
    use super::*;

    #[test]
    fn live_controls_keep_ground_shade_and_other_projects_begin_clear() {
        let mut target = KitMaterial::default();
        let mut controls = SurfaceControls::default();
        controls.install(&mut target).unwrap();
        let mut shade = GroundShade::new([-8.0, -8.0], [16.0, 16.0], 61);
        shade.stamp([0.0, 0.0], [1.0, 1.5], 0.9);
        shade.install(&mut target).unwrap();
        let baked = target.data()[7..].to_vec();
        assert!(baked[2..].iter().flatten().any(|v| *v > 0.75));
        controls.layering.grass_edge_strength = 0.16;
        controls.apply(&mut target).unwrap();
        assert_eq!(&target.data()[7..], &baked);
        controls.install(&mut target).unwrap();
        assert_eq!(target.data().len(), 7);
    }
}
