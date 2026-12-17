//! World-space surface weights for procedural mesh games. A height field
//! determines silhouette and support. Its material boundaries are sampled
//! separately, at sub-cell precision, by the kit's fragment shader.
//!
//! An RGBA8 macro layer can carry four independent signed distances or
//! environmental masks. Texel centres match a linear sampler, so adjacent
//! regions of different mesh density can share a material field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceField {
    pub origin: [f32; 2],
    pub extent: [f32; 2],
}
impl SurfaceField {
    pub fn raster(
        &self,
        size: u32,
        mut sample: impl FnMut(f32, f32) -> [f32; 4],
    ) -> Result<Vec<u8>, String> {
        if size == 0
            || size > 4096
            || !self.extent.iter().all(|v| v.is_finite() && *v > 0.)
            || !self.origin.iter().all(|v| v.is_finite())
        {
            return Err("invalid world surface extent or resolution".into());
        }
        let [dx, dz] = self.extent.map(|s| s / size as f32);
        let mut pixels = Vec::with_capacity((size * size * 4) as usize);
        for j in 0..size {
            let z = self.origin[1] + (j as f32 + 0.5) * dz;
            for i in 0..size {
                let x = self.origin[0] + (i as f32 + 0.5) * dx;
                pixels.extend(sample(x, z).map(encode_weight));
            }
        }
        Ok(pixels)
    }
    pub fn uniforms(self) -> [f32; 4] {
        [
            self.origin[0],
            self.origin[1],
            1. / self.extent[0],
            1. / self.extent[1],
        ]
    }
}
/// Encode distance to an edge. Inside is negative. Zero decodes at 0.5.
pub fn signed_edge(metres: f32, reach: f32) -> f32 {
    (0.5 + metres / (2. * reach.max(0.001))).clamp(0., 1.)
}
pub fn encode_weight(value: f32) -> u8 {
    (value.clamp(0., 1.) * 255.).round() as u8
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbouring_patches_and_a_whole_field_agree_at_every_texel() {
        let a = SurfaceField {
            origin: [-7., -4.],
            extent: [8., 8.],
        };
        let read = |x: f32, z: f32| [signed_edge(x, 4.), signed_edge(z, 4.), (x + z).sin(), 1.];
        let full = a.raster(16, read).unwrap();
        for j in 0..2usize {
            for i in 0..2usize {
                let patch = SurfaceField {
                    origin: [-7. + 4. * i as f32, -4. + 4. * j as f32],
                    extent: [4., 4.],
                };
                let data = patch.raster(8, read).unwrap();
                for k in 0..8 {
                    let p = 4 * (16 * (8 * j + k) + 8 * i);
                    assert_eq!(&data[32 * k..32 * k + 32], &full[p..p + 32]);
                }
            }
        }
        assert!(a.raster(0, read).is_err());
    }
}
