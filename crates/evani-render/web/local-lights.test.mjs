import {test} from 'node:test'
import assert from 'node:assert/strict'
import {localLightGrid, localLightsWGSL} from './local-lights.mjs'

const warm = {center:[-3.27, 2.2, 6.5], radius:.14, axis:[0,0,2], reach:7, color:[5,3,2], normal:[2,0,0]}
const cool = {center:[.21, 2.7, .15], reach:5, color:[.1,.35,.61]}

function references(data, x, z) {
    const [x0,z0,step,width,height,words] = data
    const i = Math.floor((x-x0) * step), k = Math.floor((z-z0) * step)
    if (i < 0 || k < 0 || i >= width || k >= height) return []
    const offset = (2 + i + k*width) * 4
    const a = data[offset], b = data[offset+1]
    return [...data.slice(4*words + a,4*words + b)]
}

test('empty light grid has a valid two-vector header and no sources', () => {
    const empty = localLightGrid([])
    assert.equal(empty.byteLength, 32)
    assert.deepEqual(references(empty, 0, 0), [])
})

test('all influencing sources survive cell boundaries without ranking or double contribution', () => {
    const lights = [warm, cool, {...warm, axis:[3.4,1.7,-4.05], center:[10.2,0,-3.51]}]
    const grid = localLightGrid(lights, 3.25)
    assert.deepEqual(grid,localLightGrid(lights, 3.25))
    assert.equal(grid[7], 3)
    assert.equal(grid[grid[6]*4+12], 1)
    assert.equal(grid[grid[6]*4+16+15], 0)
    for (let i=-30;i<=42;i++) for(let k=-30;k<=42;k++) {
        const x=i*.5, z=k*.5, refs=references(grid,x,z)
        assert.equal(new Set(refs).size, refs.length)
        lights.forEach(({center,axis=[0,0,0],reach},id) => {
            const dx=x-center[0], dz=z-center[2]
            const t=Math.min(1, Math.max(-1, (dx*axis[0]+dz*axis[2])/(axis[0]**2+axis[2]**2 || 1)))
            const distance=Math.hypot(dx-axis[0]*t,dz-axis[2]*t)
            if (distance < reach) assert.ok(refs.includes(grid[6]+id*4))
        })
    }
})

test('densely intersecting light volumes keep every emitter, including the last packed column', () => {
    const lights = Array.from({length:101}, (_,i)=>({...cool,center:[.21,2.7+i*.001,.15]}))
    const grid=localLightGrid(lights)
    assert.deepEqual(references(grid,0,0),lights.map((_,i)=>grid[6]+i*4))
})

test('degenerate input fails before GPU allocation', () => {
    for (const changes of [{axis:[0,0]}, {radius:0}, {reach:NaN}, {normal:[0,1,Infinity]}, {color:[2,-1,0]}]) {
        assert.throws(()=>localLightGrid([{...warm,...changes}]))
    }
    assert.throws(()=>localLightGrid([cool],-1))
    assert.throws(()=>localLightGrid([{...cool, reach:1e9}]))
    assert.throws(()=>localLightsWGSL(0,-1))
    assert.match(localLightsWGSL(0,13),/@group\(0\) @binding\(13\)/)
})
