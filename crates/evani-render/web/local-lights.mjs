// Evani.Dev • static spherical and tubular emitters for external surfaces.
// Bake a conservative XZ grid once. Only references overlap between cells.
// No ranked lights or camera-dependent selection, so a moving edge cannot
// pop when another emitter gets closer or a receiver crosses a cell seam.
const zero = [0, 0, 0]
const finite = n => Number.isFinite(n) && Math.abs(n) < 1e15
function vec3(v, label) {
    if (!v || v.length !== 3 || ![...v].every(finite)) throw new TypeError('Expected three finite values for ' + label)
    return v
}

// Inputs are in world units. Color is linear intensity at unit distance.
// Axis runs from the midpoint to one end. Normal selects the emitting side.
export function localLightGrid(lights, cellSize = 6) {
    if (!finite(cellSize) || cellSize < .01) throw new RangeError('Expected a positive grid spacing of at least 0.01')
    if (!lights.length) return new Float32Array(8)
    let xmin = Infinity, xmax = -Infinity, zmin = Infinity, zmax = -Infinity
    const sources = lights.map(({center, axis = zero, normal = zero, radius = .12, reach, color}) => {
        vec3(center, 'center')
        vec3(axis, 'axis')
        vec3(normal, 'normal')
        vec3(color, 'linear intensity')
        if (!finite(radius) || !finite(reach) || !(radius > 0 && reach > radius) || color.some(c => c < 0)) {
            throw new RangeError('Use nonnegative intensity and 0 < radius < reach')
        }
        const length = Math.hypot(...normal)
        const face = length > 0 ? Array.from(normal, n => n / length) : zero
        const dx = Math.abs(axis[0]) + reach, dz = Math.abs(axis[2]) + reach
        const x0 = Math.floor((center[0] - dx) / cellSize), x1 = Math.floor((center[0] + dx) / cellSize)
        const z0 = Math.floor((center[2] - dz) / cellSize), z1 = Math.floor((center[2] + dz) / cellSize)
        xmin = Math.min(xmin, x0)
        xmax = Math.max(xmax, x1)
        zmin = Math.min(zmin, z0)
        zmax = Math.max(zmax, z1)
        return {x0, x1, z0, z1, fields: [...center, reach * reach, ...axis, radius,
            ...color, Math.hypot(...axis), ...face, length > 0 ? 1 : 0]}
    })
    const width = xmax - xmin + 1, height = zmax - zmin + 1, count = width * height
    if (count > 1_048_576 || ![xmin, xmax, zmin, zmax].every(Number.isSafeInteger)) {
        throw new RangeError('Light grid too large. Increase cellSize or partition the world.')
    }
    let refs = 0
    const cells = new Uint32Array(count)
    function visit(light, fn) {
        for (let j = light.z0 - zmin; j <= light.z1 - zmin; j++) {
            const base = j * width - xmin
            for (let i = light.x0; i <= light.x1; i++) fn(base + i)
        }
    }
    for (const light of sources) {
        refs += (light.x1 - light.x0 + 1) * (light.z1 - light.z0 + 1)
        if (refs >= 16_777_216) throw new RangeError('Too many light references. Increase cellSize or partition the world.')
        visit(light, cell => cells[cell]++)
    }
    // Two header vec4s, one range per cell, packed scalar indices, then
    // four vec4s per source. All float offsets are exact 24 bit integers.
    const indices = 2 + count, records = indices + Math.ceil(refs / 4)
    const size = records + sources.length * 4
    if (size > 8_388_608) throw new RangeError('Light data exceeds 128 MiB')
    const data = new Float32Array(size * 4)
    data.set([xmin * cellSize, zmin * cellSize, 1 / cellSize, width, height, indices, records, sources.length])
    let offset = 0
    for (let i = 0; i < cells.length; i++) {
        const n = cells[i]
        data.set([offset, offset + n], (i + 2) * 4)
        cells[i] = offset
        offset += n
    }
    sources.forEach((source, i) => {
        visit(source, cell => { data[indices * 4 + cells[cell]++] = records + i * 4 })
        data.set(source.fields, (records + i * 4) * 4)
    })
    return data
}

// A single read-only storage buffer, suitable for a fragment-only binding.
// The caller owns the returned GPUBuffer and releases it with its scene.
export function uploadLocalLights(device, grid) {
    if (!(grid instanceof Float32Array) || grid.length < 8 || grid.length % 4 !== 0) {
        throw new TypeError('Expected a packed Evani local light grid')
    }
    const buffer = device.createBuffer({label: 'Evani local emitters', size: grid.byteLength,
        usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST})
    device.queue.writeBuffer(buffer, 0, grid)
    return buffer
}

// Evaluate the full line integral of inverse square falloff. At short
// distances a tube casts a long reflection, independent of its tessellation.
// "normal" is the emitting hemisphere. Its zero vector means omnidirectional.
export function localLightsWGSL(group, binding, {shadows = false} = {}) {
    for (const slot of [group, binding]) {
        if (!Number.isInteger(slot) || slot < 0 || slot > 65535) throw new RangeError('Invalid shader binding')
    }
    return /* wgsl */ `
@group(${group}) @binding(${binding}) var<storage, read> evaniEmitters: array<vec4f>;
struct EvaniLight {
    diffuse: vec3f,
    specular: vec3f,
}
fn evaniLocalLight(p:vec3f, n:vec3f, view:vec3f, roughness:f32, wrap:f32) -> EvaniLight {
    var result = EvaniLight(vec3f(0.), vec3f(0.));
    let grid = evaniEmitters[0];
    let recordTable = evaniEmitters[1];
    let coord = floor((p.xz - grid.xy) * grid.z);
    if (any(coord < vec2f(0.)) || any(coord >= vec2f(grid.w, recordTable.x))) { return result; }
    let span = vec2u(evaniEmitters[2u + u32(coord.x + coord.y * grid.w)].xy);
    let r = reflect(-view, n);
    let variance = max(.00003, roughness * roughness * roughness * roughness);
    for (var i = span.x; i < span.y; i++) {
        let address = u32(evaniEmitters[u32(recordTable.y) + i / 4u][i % 4u]);
        let at = evaniEmitters[address];
        let a = evaniEmitters[address + 1u];
        let radiance = evaniEmitters[address + 2u];
        let side = evaniEmitters[address + 3u];
        let v = at.xyz - p;
        let halfLength = radiance.w;
        let tangent = a.xyz / max(.00001, halfLength);
        let q = dot(v, tangent);
        let hit = v - tangent * clamp(q, -halfLength, halfLength);
        let d2 = dot(hit, hit);
        if (d2 >= at.w) { continue; }
        let radial = 1. - d2 / at.w;
        let d = sqrt(d2 + a.w * a.w);
        // Representative direction of the finite emitter, not a point
        // glued to the tube. Endpoints converge continuously for a sphere.
        let start = v - a.xyz;
        let end = v + a.xyz;
        let left = start * inverseSqrt(dot(start, start) + a.w * a.w);
        let right = end * inverseSqrt(dot(end, end) + a.w * a.w);
        let mid = left + right;
        let l = mid * inverseSqrt(max(dot(mid, mid), .00001));
        let facing = mix(1., smoothstep(0., .46, -dot(side.xyz, l)), side.w);
        if (facing == 0.) { continue; }
        var falloff = 1. / (d * d);
        if (halfLength > .0001) {
            let b = v - tangent * q;
            let h = sqrt(dot(b, b) + a.w * a.w);
            let angle = atan2(2. * halfLength * h, h * h + q * q - halfLength * halfLength);
            falloff = angle / (2. * halfLength * h);
        }
        let light = radiance.rgb * (falloff * radial * radial * facing)${shadows ? ' * evaniLocalVisibility(address, p, n)' : ''};
        let cosine = max(0., dot(n, l));
        let diffuse = max(0., dot(n, l) + wrap) / (1. + wrap);
        result.diffuse += light * diffuse;
        // Closest point on the luminous axis to the reflected view ray.
        let u = dot(r, tangent);
        let along = clamp((dot(v, r) * u - q) / max(.00001, 1. - u * u), -halfLength, halfLength);
        let aim = v + tangent * along;
        let align = dot(aim, r) * inverseSqrt(max(.00001, dot(aim, aim)));
        let angular = a.w / d;
        let width = variance + .25 * angular * angular;
        let term = width + .5 * max(0., 1. - align);
        let shine = width / max(.00000001, term * term);
        let visibility = max(.03, cosine) * d / (d + halfLength);
        result.specular += light * min(120., shine * .083) * visibility;
    }
    return result;
}
`
}
