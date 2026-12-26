// Indexed WebGPU instances for games that own their device and render passes.
// A page has 128 lanes. Each lane handles four neighbours in the source.
// The stable path stores one packed mask and rank per lane, not per instance.
// All three passes share this layout, so a view only needs one bind group.
export const visibilityWGSL = /* wgsl */ `
struct Camera {
    planes: array<vec4f, 6>,
    count: u32,
    pages: u32,
    margin: f32,
}

struct Draw {
    indexCount: u32,
    instances: atomic<u32>,
    firstIndex: u32,
    baseVertex: i32,
    firstInstance: u32,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<storage, read> bounds: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> scratch: array<u32>;
@group(0) @binding(3) var<storage, read_write> ids: array<u32>;
@group(0) @binding(4) var<storage, read_write> draw: Draw;

fn inside(s: vec4f) -> bool {
    let point = vec4f(s.xyz, 1.);
    for (var i = 0u; i < 6u; i++) {
        let p = camera.planes[i];
        // Expand at grazing angles, allowing for cancellation in world space.
        let slack = camera.margin + 0.000002 * dot(abs(p), abs(point));
        if (dot(p, point) < -s.w - slack) { return false; }
    }
    return true;
}

fn laneMask(first: u32) -> u32 {
    var mask = 0u;
    for (var i = 0u; i < 4u && first + i < camera.count; i++) {
        if (inside(bounds[first + i])) { mask |= 1u << i; }
    }
    return mask;
}

fn emit(bits: u32, first: u32, startAt: u32) {
    var dst = startAt;
    var mask = bits;
    while (mask != 0u) {
        ids[dst] = first + firstTrailingBit(mask);
        dst++;
        mask &= mask - 1u;
    }
}

var<workgroup> prefix: array<u32, 128>;
var<workgroup> total: u32;

// Exclusive Blelloch scan. Each level touches disjoint pairs, with every
// invocation reaching the barriers, even on a partially filled last page.
fn scan(lane: u32, n: u32) -> u32 {
    prefix[lane] = n;
    workgroupBarrier();
    for (var gap = 1u; gap < 128u; gap *= 2u) {
        let j = (lane + 1u) * gap * 2u - 1u;
        if (j < 128u) { prefix[j] += prefix[j - gap]; }
        workgroupBarrier();
    }
    if (lane == 0u) {
        total = prefix[127];
        prefix[127] = 0u;
    }
    workgroupBarrier();
    for (var gap = 64u; gap > 0u; gap /= 2u) {
        let j = (lane + 1u) * gap * 2u - 1u;
        if (j < 128u) {
            let left = prefix[j - gap];
            prefix[j - gap] = prefix[j];
            prefix[j] += left;
        }
        workgroupBarrier();
    }
    return prefix[lane];
}

@compute @workgroup_size(128)
fn classify(@builtin(global_invocation_id) id: vec3u,
            @builtin(local_invocation_index) lane: u32,
            @builtin(workgroup_id) page: vec3u) {
    let mask = laneMask(id.x * 4u);
    let rank = scan(lane, countOneBits(mask));
    if (camera.pages == 1u) {
        if (lane == 0u) { atomicStore(&draw.instances, total); }
        emit(mask, id.x * 4u, rank);
    } else {
        scratch[id.x] = (rank << 4u) | mask;
        if (lane == 0u) { scratch[camera.pages * 128u + page.x] = total; }
    }
}

// One workgroup handles all page counts. Each lane scans a contiguous
// range of at most 512 pages, the bound imposed by the dispatch limit.
@compute @workgroup_size(128)
fn pageOffsets(@builtin(local_invocation_index) lane: u32) {
    let width = (camera.pages + 127u) / 128u;
    let base = camera.pages * 128u;
    let first = base + lane * width;
    let end = min(first + width, base + camera.pages);
    var n = 0u;
    for (var j = first; j < end; j++) { n += scratch[j]; }
    var running = scan(lane, n);
    if (lane == 0u) { atomicStore(&draw.instances, total); }
    for (var j = first; j < end; j++) {
        let count = scratch[j];
        scratch[j] = running;
        running += count;
    }
}

@compute @workgroup_size(128)
fn scatter(@builtin(global_invocation_id) id: vec3u, @builtin(workgroup_id) page: vec3u) {
    let packed = scratch[id.x];
    let mask = packed & 15u;
    if (mask != 0u) {
        let base = scratch[camera.pages * 128u + page.x];
        emit(mask, id.x * 4u, base + (packed >> 4u));
    }
}

// Explicit opt-in for order-independent geometry. Only one reservation per
// visible lane. The encoder starts each invocation of this pass at count 0.
@compute @workgroup_size(128)
fn unordered(@builtin(global_invocation_id) id: vec3u) {
    let mask = laneMask(id.x * 4u);
    if (mask != 0u) {
        emit(mask, id.x * 4u, atomicAdd(&draw.instances, countOneBits(mask)));
    }
}
`

// A column-major view projection. For reverse Z the two Z planes swap
// roles, but the same homogeneous inequalities define the visible region.
export function frustumPlanes(matrix, out = new Float32Array(24), negativeOneToOne = false) {
    if (matrix.length !== 16 || out.length !== 24) throw new RangeError('Expected 16 matrix and 24 plane values')
    for (let i = 0; i < 4; i++) {
        const j = i * 4, w = matrix[j + 3]
        out[i] = w + matrix[j]
        out[i + 4] = w - matrix[j]
        out[i + 8] = w + matrix[j + 1]
        out[i + 12] = w - matrix[j + 1]
        out[i + 16] = (negativeOneToOne ? w : 0) + matrix[j + 2]
        out[i + 20] = w - matrix[j + 2]
    }
    return out
}

function cameraPlanes(planes, out, previous) {
    if (planes.length !== 24) throw new RangeError('Supply six inward-facing frustum planes')
    let changed = false
    for (let i = 0; i < 24; i += 4) {
        const x = planes[i], y = planes[i + 1], z = planes[i + 2], w = planes[i + 3]
        if (x === previous[i] && y === previous[i + 1] &&
            z === previous[i + 2] && w === previous[i + 3]) continue
        changed = true
        previous[i] = x
        previous[i + 1] = y
        previous[i + 2] = z
        previous[i + 3] = w
        const len = Math.hypot(x, y, z)
        if (!Number.isFinite(len) || !Number.isFinite(w)) throw new RangeError('Non-finite plane')
        // The far plane of an infinite projection has no spatial normal.
        if (len <= 1e-12) { out.fill(0, i, i + 4); continue }
        out[i] = x / len
        out[i + 1] = y / len
        out[i + 2] = z / len
        out[i + 3] = w / len
        if (!Number.isFinite(out[i + 3])) throw new RangeError('Plane offset does not fit in f32')
    }
    return changed
}

function integer(name, value, min, max) {
    if (!Number.isInteger(value) || value < min || value > max) throw new RangeError('Invalid ' + name)
}

function validate(data) {
    if (!(data instanceof Float32Array) || data.length % 4) throw new TypeError('Expected packed Float32Array [x,y,z,radius] bounds')
    for (let i = 0; i < data.length; i++) {
        if (!Number.isFinite(data[i]) || (i % 4 === 3 && data[i] < 0)) throw new RangeError('Invalid bounding sphere')
    }
}

// Compile once per device. All batches and all eyes share these pipelines.
export async function createVisibility(device) {
    const module = device.createShaderModule({label:'Evani visibility', code:visibilityWGSL})
    const layout = device.createBindGroupLayout({
        label:'Evani visibility',
        entries:['uniform', 'read-only-storage', 'storage', 'storage', 'storage'].map((type, binding) =>
            ({binding, visibility:GPUShaderStage.COMPUTE, buffer:{type}})),
    })
    const pipelines = device.createPipelineLayout({bindGroupLayouts:[layout]})
    const [classify, offsets, scatter, unordered] = await Promise.all(
        ['classify','pageOffsets','scatter','unordered'].map(entryPoint =>
            device.createComputePipelineAsync({label:'Evani ' + entryPoint, layout:pipelines, compute:{module, entryPoint}})))
    const batches = new Set()
    let closed = false
    const usage = GPUBufferUsage
    const storage = usage.STORAGE | usage.COPY_DST
    const maxPages = Math.min(65535, device.limits.maxComputeWorkgroupsPerDimension)
    const maxBytes = Math.min(device.limits.maxStorageBufferBindingSize, device.limits.maxBufferSize)
    const buffer = (label, size, usage) => device.createBuffer({label:'Evani ' + label, size, usage})

    function batch({bounds, capacity = bounds?.length / 4, indexCount, firstIndex = 0, baseVertex = 0, threshold = 128,
                    margin = 0.05, order = 'stable'}) {
        if (closed) throw new Error('Visibility device disposed')
        if (bounds !== undefined) validate(bounds)
        integer('capacity', capacity, 0, 0xffffffff)
        if (bounds && capacity !== bounds.length / 4) throw new RangeError('Capacity must match bounds')
        const pages = Math.ceil(capacity / 512)
        integer('indexCount', indexCount, 0, 0xffffffff)
        integer('firstIndex', firstIndex, 0, 0xffffffff)
        integer('baseVertex', baseVertex, -0x80000000, 0x7fffffff)
        integer('threshold', threshold, 0, 0xffffffff)
        if (!Number.isFinite(margin) || margin < 0 || !Number.isFinite(Math.fround(margin))) throw new RangeError('Invalid margin')
        if (order !== 'stable' && order !== 'unordered') throw new TypeError('Expected stable or unordered mode')
        if (pages > maxPages || capacity * 16 > maxBytes) throw new RangeError('Split this batch to fit the GPU limits')
        const spheres = buffer('bounding spheres', Math.max(16, capacity * 16), storage)
        const views = new Set()
        let disposed = false, identity = new Uint32Array(0)
        // Dynamic bounds can instead be generated by an earlier compute pass
        // in this command encoder and consumed without a trip through JS.
        if (bounds && capacity) device.queue.writeBuffer(spheres, 0, bounds)

        function update(first, data) {
            if (disposed) throw new Error('Batch disposed')
            validate(data)
            integer('first changed sphere', first, 0, capacity - data.length / 4)
            if (data.length) device.queue.writeBuffer(spheres, first * 16, data)
        }

        function view() {
            if (disposed) throw new Error('Batch disposed')
            const ids = buffer('visible indices', Math.max(4, capacity * 4), storage | usage.VERTEX | usage.COPY_SRC)
            const args = buffer('indexed draw', 20, storage | usage.INDIRECT | usage.COPY_SRC)
            let input, ints, camera, scratch, group, lastPlanes
            if (capacity > threshold) {
                input = new Float32Array(28)
                ints = new Uint32Array(input.buffer)
                input[26] = margin
                camera = buffer('visibility camera', input.byteLength, usage.UNIFORM | usage.COPY_DST)
                scratch = buffer('visibility scratch', order === 'stable' && pages > 1 ? pages * 129 * 4 : 4, usage.STORAGE)
                group = device.createBindGroup({layout, entries:[camera,spheres,scratch,ids,args]
                    .map((buffer,binding)=>({binding,resource:{buffer}}))})
            }
            const drawArgs = new Uint32Array([indexCount, 0, firstIndex, baseVertex, 0])
            device.queue.writeBuffer(args, 0, drawArgs)
            let direct = 0, prefix = 0, bundles = new WeakMap(), retired = false
            function check() { if (retired) throw new Error('View disposed') }

            // Call before opening the render pass. Submit before encoding the
            // next frame for this view. Independent views can share an encoder.
            function encode(encoder, planes, count = capacity) {
                check()
                integer('instance count', count, 0, capacity)
                if (count <= threshold || planes === null) {
                    if (direct !== count) {
                        // Shrinking a draw leaves its identity prefix intact.
                        // Grow the shared CPU ramp geometrically, upload only new IDs.
                        if (prefix < count) {
                            if (identity.length < count) {
                                identity = new Uint32Array(Math.min(capacity, Math.max(count, 2 * identity.length, 128)))
                                for (let i = 0; i < identity.length; i++) identity[i] = i
                            }
                            device.queue.writeBuffer(ids, prefix * 4, identity, prefix, count - prefix)
                            prefix = count
                        }
                        drawArgs[1] = direct = count
                        device.queue.writeBuffer(args, 4, drawArgs, 1, 1)
                    }
                    return false
                }
                // Reuse only the camera upload. A preceding GPU simulation can
                // change spheres without touching any JS-visible version.
                const previous = lastPlanes ?? new Float64Array(24).fill(NaN)
                lastPlanes = null // A rejected plane can leave a partially packed camera.
                const changed = cameraPlanes(planes, input, previous)
                if (changed || ints[24] !== count) {
                    ints[24] = count
                    ints[25] = Math.ceil(count / 512)
                    if (changed) device.queue.writeBuffer(camera, 0, input)
                    else device.queue.writeBuffer(camera, 96, ints, 24, 2)
                }
                lastPlanes = previous
                direct = -1
                prefix = 0
                if (order === 'unordered') encoder.clearBuffer(args, 4, 4)
                const pass = encoder.beginComputePass({label:'Evani visible instances'})
                pass.setBindGroup(0, group)
                pass.setPipeline(order === 'unordered' ? unordered : classify)
                pass.dispatchWorkgroups(ints[25])
                if (order === 'stable' && ints[25] > 1) {
                    pass.setPipeline(offsets)
                    pass.dispatchWorkgroups(1)
                    pass.setPipeline(scatter)
                    pass.dispatchWorkgroups(ints[25])
                }
                pass.end()
                return true
            }

            function draw(pass) {
                check()
                pass.drawIndexedIndirect(args, 0)
            }

            // The binder records pipeline, bind groups and vertex/index buffers.
            // Retain both arguments for a cache hit. Invalidate on a resource swap.
            function bundle(descriptor, bind) {
                check()
                let bindings = bundles.get(descriptor)
                if (!bindings) bundles.set(descriptor, bindings = new WeakMap())
                if (!bindings.has(bind)) {
                    const encoder = device.createRenderBundleEncoder(descriptor)
                    bind(encoder, result)
                    draw(encoder)
                    bindings.set(bind, encoder.finish())
                }
                return bindings.get(bind)
            }
            function invalidate() { bundles = new WeakMap() }
            function dispose() {
                if (retired) return
                retired = true
                views.delete(result)
                invalidate()
                for (const resource of [camera, ids, args, scratch]) resource?.destroy()
            }
            const result = {ids, args, encode, draw, bundle, invalidate, dispose}
            views.add(result)
            return result
        }
        function dispose() {
            if (disposed) return
            disposed = true
            for (const item of views) item.dispose()
            batches.delete(result)
            spheres.destroy()
            identity = new Uint32Array(0)
        }
        const result = {capacity, spheres, update, view, dispose}
        batches.add(result)
        return result
    }
    function dispose() {
        closed = true
        for (const item of batches) item.dispose()
    }
    return {batch, dispose}
}
