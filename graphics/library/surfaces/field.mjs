// Seamless, seedable linear-height and sRGB albedo tiles. No renderer dependency.
export function field(kind, seed, size = 256) {
  if (!Number.isInteger(seed) || !Number.isInteger(size) || size < 2 || size > 4096)
    throw new RangeError("Supply an integer seed and a tile size from 2 to 4096");
  const paint = {
    asphalt: [47, 49, 52], grass: [71, 101, 40],
    ocean: [12, 78, 102], brick: [145, 78, 58], soil: [109, 75, 50]
  };
  if (!Object.hasOwn(paint, kind)) throw new RangeError("Unknown surface");
  const albedo = new Uint8ClampedArray(size * size * 4);
  const height = new Float32Array(size * size);
  const mix = (a, b, f) => a + (b - a) * f * f * (3 - 2 * f);
  function noise(u, v, nx, ny = nx) {
    const x = u * nx, y = v * ny, i = Math.floor(x), j = Math.floor(y);
    function lattice(a, b) {
      let h = seed ^ Math.imul((a % nx + nx) % nx, 1597334677)
                   ^ Math.imul((b % ny + ny) % ny, 3812015801);
      h = Math.imul(h ^ (h >>> 16), 2246822507);
      h = Math.imul(h ^ (h >>> 13), 3266489909);
      return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
    }
    return mix(mix(lattice(i,j), lattice(i+1,j), x-i),
               mix(lattice(i,j+1), lattice(i+1,j+1), x-i), y-j);
  }
  for (let k = 0; k < height.length; k++) {
    const u = k % size / size, v = Math.floor(k / size) / size;
    const broad = noise(u,v,5), grit = noise(u,v,173);
    let h = 0.25 * broad + 0.75 * grit, tint = 0;
    if (kind === "grass") {
      h = 0.35 * broad + 0.65 * noise(u + 0.03 * broad,v,147,29);
    } else if (kind === "ocean") {
      h = 0.6 * noise(u,v,4,10) + 0.4 * noise(u,v + 0.06 * broad,13,41);
      tint = 140 * Math.max(0, (h - 0.76) / 0.24);
    } else if (kind === "brick") {
      const row = Math.floor(v * 16), x = u * 8 + (row % 2) / 2;
      const joint = x % 1 < 0.03 || v * 16 % 1 < 0.065;
      h = joint ? 0.12 : 0.6 + 0.2 * grit + 0.2 * noise(Math.floor(x)/8,row/16,8,16);
      tint = joint ? 88 : -16;
    } else if (kind === "soil") {
      h = 0.5 * broad + 0.3 * noise(u,v,27) + 0.2 * grit;
    }
    height[k] = h;
    for (let c = 0; c < 3; c++)
      albedo[k * 4 + c] = paint[kind][c] * (0.46 + h) + tint;
    albedo[k * 4 + 3] = 255;
  }
  return { albedo, height, size };
}
