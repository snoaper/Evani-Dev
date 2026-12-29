// Fragment material lookup for shared pipelines with and without a map.
// A one-texel fallback and a constant UV both have no usable projection
// ellipse. Evaluating anisotropic filtering on a zero footprint can return
// non-finite RGBA, including alpha, and contaminate reflections and bloom.
// Evaluate derivatives before either early return so neighbouring fragments
// keep the correct gradient even at a degenerate chart boundary.
export const samplingWGSL = /* wgsl */ `
fn evaniAlbedo(image: texture_2d<f32>, filtering: sampler, uv: vec2f) -> vec4f {
  let dx = dpdx(uv);
  let dy = dpdy(uv);
  let projected = textureSample(image, filtering, uv);
  if (all(textureDimensions(image) == vec2u(1u))) {
    return textureLoad(image, vec2i(0), 0);
  }
  if (dot(dx, dx) + dot(dy, dy) < 1.e-20) {
    return textureSampleLevel(image, filtering, uv, 0.);
  }
  return projected;
}
`
