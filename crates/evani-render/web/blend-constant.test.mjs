import test from 'node:test'
import assert from 'node:assert/strict'
import {setBlendConstant} from './blend-constant.mjs'
import {blend} from './programs.mjs'
import {Material,CustomBlending,ConstantAlphaFactor,OneMinusConstantAlphaFactor,ConstantColorFactor,
 OneMinusConstantColorFactor,OneFactor,OneMinusSrcAlphaFactor} from './surfaces.mjs'

function fixture(){
 const events=[]
 const pass={setBlendConstant:c=>events.push({...c})}
 const view={pass,replay:{send:()=>events.push('flush')}}
 const material=new Material()
 material.blending=CustomBlending
 material.blendSrc=ConstantAlphaFactor
 material.blendDst=OneMinusConstantAlphaFactor
 return {events,view,material}
}

test('scalar fade changes pass state only after preceding bundles are issued',()=>{
 const {events,view,material:m}=fixture()
 m.blendColor.setRGB(1,0,0)
 m.blendAlpha=.625
 setBlendConstant(view,m)
 setBlendConstant(view,m)
 const pipeline=blend(m)
 m.blendAlpha=.9
 setBlendConstant(view,m)
 assert.deepEqual(blend(m),pipeline)
 assert.equal(pipeline.color.srcFactor,'constant')
 assert.equal(pipeline.color.dstFactor,'one-minus-constant')
 assert.deepEqual(events,['flush',{r:.625,g:.625,b:.625,a:.625},'flush',{r:.9,g:.9,b:.9,a:.9}])
})
test('independent passes and colour and alpha factors preserve their own components',()=>{
 const {events,view,material:m}=fixture()
 m.blendSrc=ConstantColorFactor
 m.blendDst=OneMinusConstantColorFactor
 m.blendColor.setRGB(1.2,-1,.3)
 m.blendAlpha=.4
 m.blendSrcAlpha=ConstantAlphaFactor
 m.blendDstAlpha=OneMinusConstantAlphaFactor
 setBlendConstant(view,m)
 setBlendConstant({pass:{...view.pass}},m)
 const colour={r:1,g:0,b:.3,a:.4}
 assert.deepEqual(events,['flush',colour,colour])
 m.blendSrc=ConstantAlphaFactor
 assert.throws(()=>setBlendConstant(view,m),/two different/)
})
test('additive overlays need no extra commands, separate constant alpha is still bound',()=>{
 const {events,view,material:m}=fixture()
 m.blendSrc=OneFactor
 m.blendDst=OneMinusSrcAlphaFactor
 setBlendConstant(view,m)
 assert.deepEqual(events,[])
 m.blendDstAlpha=ConstantAlphaFactor
 setBlendConstant(view,m)
 assert.deepEqual(events,['flush',{r:0,g:0,b:0,a:0}])
})
