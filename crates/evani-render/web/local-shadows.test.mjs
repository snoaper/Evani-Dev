import {test} from 'node:test'
import assert from 'node:assert/strict'
import {localLightsWGSL,localLightGrid} from './local-lights.mjs'
import {selectLocalShadows,localShadowProjection,packLocalShadows,localShadowWGSL} from './local-shadows.mjs'

const bulb={center:[-40,2,-45],color:[2,4,2],reach:7,radius:.16,normal:[1,0,0]}
const close=(a,b)=>assert.ok(Math.abs(a-b)<.00001, [a,b].join(' and '))
test('nearby spherical and tubular lights face their subjects across grid boundaries',()=>{
    const grid=localLightGrid([bulb,{...bulb,axis:[0,0,2]}],1)
    for(let step=-13;step<=13;step++){
        const z=-45+step*.25
        const lamps=selectLocalShadows(grid,[-37.1,1.65,z])
        assert.equal(lamps.length,2)
        const nearest=lamps.find(l=>l.address===grid[6]+4)
        close(nearest.origin[2],Math.min(-43,Math.max(-47,z)))
    }
    for(const x of [-75,-41,-40,-28])assert.deepEqual(selectLocalShadows(grid,[x,2,-45]),[])
    assert.deepEqual(selectLocalShadows(localLightGrid([]),[0,0,0]),[])
})
test('the contribution at a tied rank vanishes continuously and slots clear on a cut',()=>{
    const test=(k)=>{
        const grid=localLightGrid([8,6,4,2+k,2-k].map(l=>({...bulb,color:[l,l,l]})))
        return selectLocalShadows(grid,[-37.1,1.7,-46.2])
    }
    const frame=packLocalShadows(test(1))
    assert.equal(frame.length,100)
    assert.equal(test(0).length,3)
    for(const sign of [-1,1]){
        assert.ok(test(sign*.001)[3].weight<.001)
        assert.equal(test(sign)[3].weight,1)
        assert.equal(frame[3],test(1)[3].address)
    }
    packLocalShadows([],frame)
    assert.ok(frame.every(v=>v===0))
})
test('all six directions centre the focus in camera-relative WebGPU clip space',()=>{
    for(let i=0;i<3;i++)for(const s of [-1,1]){
        const at=[-1951,150,1722],p=at.slice()
        p[i]+=s*3
        const [lamp]=selectLocalShadows(localLightGrid([{...bulb,center:at,normal:[0,0,0]}]),p)
        const m=localShadowProjection(lamp)
        for(const [dist,z] of [[lamp.near,0],[lamp.far,1]]){
            const v=[0,0,0,1]
            v[i]=s*dist
            const q=v.map((_,j)=>v.reduce((a,t,k)=>a+t*m[4*k+j],0))
            close(q[0],0);close(q[1],0);close(q[2]/q[3],z);close(q[3],dist)
        }
    }
})
test('shadow resources are opt-in and malformed inputs fail before allocation',()=>{
    assert.doesNotMatch(localLightsWGSL(1,0),/evaniLocalVisibility/)
    assert.match(localLightsWGSL(1,0,{shadows:true}),/evaniLocalVisibility\(address, p, n\)/)
    assert.throws(()=>localShadowWGSL(0,2,{depth:'shadow;'}))
    assert.throws(()=>localShadowWGSL(0,1,{firstLayer:-1}))
    assert.throws(()=>selectLocalShadows(localLightGrid([bulb]),[1,2]))
    assert.throws(()=>selectLocalShadows(null,[0,0,0]))
    assert.throws(()=>packLocalShadows(new Array(5)))
})
