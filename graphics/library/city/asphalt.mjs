import * as T from 'three'

// Pack road and paving scans into a single array. Each surface needs three
// equally sized RGBA byte planes. Supply raw, bottom-row-first pixel data.
// Layer 0 = patch albedo + occlusion. Layer 1 = normal XY + roughness + height.
// Layers 2 and 3 contain the same channels for the paving surface.
export function streetScans(size, patch, paving) {
  if (!Number.isInteger(size) || size < 1 || size > 4096) throw RangeError('Invalid scan size')
  const bytes = 4 * size * size
  const data = new Uint8Array(4 * bytes)
  for (const [j, surface] of [patch, paving].entries()) {
    const {diffuse, normal, arm, displacement} = surface
    for (const source of [diffuse, normal, arm, displacement]) {
      if (source?.length !== bytes || source.BYTES_PER_ELEMENT !== 1)
        throw RangeError('Supply one RGBA byte plane per channel group')
    }
    const base = 2 * j * bytes
    data.set(diffuse, base)
    data.set(normal, base + bytes)
    for (let k = 0; k < bytes; k += 4) {
      data[base + k + 3] = arm[k]
      data[base + bytes + k + 2] = arm[k + 1]
      data[base + bytes + k + 3] = displacement[k]
    }
  }
  const texture = new T.DataArrayTexture(data, size, size, 4)
  texture.wrapS = texture.wrapT = T.RepeatWrapping
  texture.minFilter = T.LinearMipmapLinearFilter
  texture.magFilter = T.LinearFilter
  texture.generateMipmaps = true
  texture.anisotropy = 4
  texture.needsUpdate = true
  return texture
}
