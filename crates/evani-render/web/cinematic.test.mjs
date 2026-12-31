import test from 'node:test'
import assert from 'node:assert/strict'
import {cinematicPyramid, cinematicTone, cinematicUniforms, cinematicResolve, thinLens} from './cinematic.mjs'

test('optical pyramid covers odd edges, thin and single-pixel frames', () => {
    assert.deepEqual(cinematicPyramid(65, 43, 3), [[33,22], [17,11], [9,6]])
    assert.deepEqual(cinematicPyramid(1, 3), [[1,2], [1,1]])
    assert.deepEqual(cinematicPyramid(1, 1), [[1,1]])
    for (const n of [0,-1,.5,Infinity,NaN]) {
        assert.throws(() => cinematicPyramid(n, 1), RangeError)
        assert.throws(() => cinematicPyramid(1, 1, n), RangeError)
    }
    assert.throws(() => cinematicPyramid(1, 1, 11), RangeError)
})

const camera = {near:.125, far:100, fovY:Math.PI / 2}
test('projection and source coverage reach the shader without off-screen clamping', () => {
    const uniforms = sunUV => cinematicUniforms(800, 400, {...camera, sunUV})
    const data = uniforms([.25,.75])
    assert.equal(data.byteLength, 64)
    assert.deepEqual([...data.slice(0,4)], [.125,100,1,2])
    assert.deepEqual([...data.slice(12,15)], [.25,.75,1])
    for (const sun of [null, [-.1,.2], [.5,1.5], [NaN,1]]) assert.equal(uniforms(sun)[14], 0)
    for (const options of [{near:0}, {far:.125}, {far:Infinity}, {fovY:Math.PI},
        {exposure:NaN}, {grain:-.1}, {contact:2}])
        assert.throws(() => cinematicUniforms(10, 10, {...camera, ...options}), RangeError)
})

test('resolve reuses bindings, preserves caller textures and replaces same-size inputs', async t => {
    t.after(() => {delete globalThis.GPUBufferUsage; delete globalThis.GPUTextureUsage})
    globalThis.GPUBufferUsage = {UNIFORM:1, COPY_DST:2}
    globalThis.GPUTextureUsage = {RENDER_ATTACHMENT:4, TEXTURE_BINDING:8}
    let allocations = 0, releases = 0, writes = 0, draws = 0, output
    const device = {
        createShaderModule:() => ({getCompilationInfo:async () => ({messages:[]})}),
        createRenderPipelineAsync:async p => ({label:p.label, getBindGroupLayout:() => ({})}),
        createSampler:() => ({}),
        createBuffer:() => ({destroy() {}}),
        createTexture() {
            ++allocations
            return {createView:() => ({}), destroy() { ++releases }}
        },
        createBindGroup:p => p,
        queue:{writeBuffer() { ++writes }},
    }
    const encoder = {beginRenderPass({colorAttachments}) {
        output = colorAttachments[0].view
        return {setPipeline() {}, setBindGroup() {}, draw(n) { assert.equal(n,3); ++draws }, end() {}}
    }}
    const fx = await cinematicResolve(device, {format:'rgba8unorm-srgb', slots:'test', levels:3})
    const color = {width:640, height:360, sampleCount:1, createView:() => ({})}
    const inputs = {...camera, color, depth:{...color, sampleCount:4}, output:{}}
    assert.equal(fx.encode(encoder, inputs), 7)
    assert.equal(output, inputs.output)
    assert.equal(draws, 7)
    assert.equal(allocations, 6)
    const otherView = {}
    fx.encode(encoder, {...inputs, output:otherView})
    assert.equal(output, otherView)
    assert.equal(allocations, 6)
    assert.throws(() => fx.encode(encoder, {...inputs, depth:{...color, width:1}}), RangeError)
    assert.equal(releases, 0)
    fx.encode(encoder, {...inputs, color:{...color}})
    assert.equal(allocations, 12)
    assert.equal(releases, 6)
    assert.equal(writes, 4, 'an unchanged tone is uploaded once')
    fx.release()
    assert.equal(releases, 12)
    assert.equal(fx.encode(encoder, {...inputs, focus:{distance:2}}), 9)
    assert.equal(allocations, 20)
    assert.equal(writes, 6)
    assert.equal(fx.encode(encoder, {...inputs, focus:{distance:5, fStop:2}}), 9)
    assert.equal(allocations, 20, 'pulling focus reuses the tile field')
    assert.equal(writes, 8)
    assert.throws(() => fx.encode(encoder, {...inputs, focus:{distance:1, fStop:0}}), RangeError)
    assert.equal(writes, 8)
    assert.equal(fx.encode(encoder, inputs), 7)
    assert.equal(releases, 20)
    const before = writes
    fx.encode(encoder, {...inputs, look:[1,.5], sunColor:[.2,.6,1]})
    assert.equal(writes, before + 2, 'a new tone needs no new pipeline or texture')
    assert.equal(allocations, 26)
    fx.dispose()
    fx.dispose()
    assert.equal(releases, allocations)
    assert.throws(() => fx.encode(encoder, inputs), /disposed/)
})

test('tone parameters keep the original light path by default and reject invalid values', () => {
    const data = cinematicTone()
    assert.equal(data.byteLength, 112)
    assert.deepEqual([...data.slice(0,8)], [1,.75,.46,.78,8,.62,.97,1].map(Math.fround))
    assert.ok(data.slice(8).every(x => x === 0))
    const tone = cinematicTone({sunColor:[.25,.5,1], sunReach:2, sunFalloff:1.5, sunDepth:[.125,.25],
        contactRadius:.5, contactGrain:.0625, look:[3,-1]})
    assert.deepEqual([...tone.slice(0,10)], [.25,.5,1,2,1.5,.125,.25,.5,3,-1])
    assert.deepEqual([...tone.slice(10)], [...Array(14).fill(0),.0625,0,0,0])
    for (const options of [{sunColor:[1,1]}, {sunColor:[1,-1,1]}, {sunReach:0}, {sunFalloff:-1}, {sunDepth:[.5,.5]},
        {sunDepth:[.2]}, {contactRadius:0}, {contactGrain:-.01}, {contactGrain:NaN}, {look:[NaN]}, {look:Array(17).fill(0)}])
        assert.throws(() => cinematicTone(options), RangeError)
})

test('a 50 mm lens keeps the focal plane sharp and scales the blur radius with aperture and resolution', () => {
    assert.equal(thinLens(1080, camera), null)
    const frame = {near:.1, far:50, fovY:2 * Math.atan(.024 / .100)}
    const [focus, radius, limit, focal] = thinLens(1080, {...frame, focus:{distance:2, fStop:2}})
    assert.ok(Math.abs(focal - .050) < 1e-7)
    assert.equal(focus, 2)
    assert.equal(limit, 22)
    assert.ok(Math.abs(radius - 1080 * .050**2 / (.048 * 2 * 1.95)) < 1e-5)
    const coc = z => radius * (1 - focus / z)
    assert.equal(coc(focus), 0)
    assert.equal(coc(1), -radius)
    assert.equal(coc(4), radius / 2)
    assert.equal(thinLens(2160, {...frame, focus:{distance:2, fStop:4}})[1], radius)
    for (const options of [{distance:0}, {distance:NaN}, {distance:.09}, {distance:51}, {fStop:-1},
        {sensorHeight:0}, {sensorHeight:5}, {maxRadius:33}, {maxRadius:0}, {fStop:1e50}])
        assert.throws(() => thinLens(1080, {...frame, focus:{distance:2, ...options}}), RangeError)
})
