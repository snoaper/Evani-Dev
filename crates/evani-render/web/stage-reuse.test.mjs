import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'
import {Programs} from './programs.mjs'
import {compilePair} from './compile.mjs'
import {Surface} from './device.mjs'

function programs(material=source=>source){
 const device={features:new Set(['float32-filterable']),createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x}
 return new Programs({device,options:{},properties:{get:()=>({})}},{material})
}

test('instance tints are flat only for a constant RGB input across each primitive',()=>{
 const p=programs(),g=new E.BoxGeometry(),m=new E.MeshStandardMaterial({transparent:true,opacity:.25})
 const mesh=new E.InstancedMesh(g,m,2)
 const find=()=>p.find(mesh,m,g,{screen:true,sunOnly:true})
 mesh.setColorAt(0,m.color)
 const colors=mesh.instanceColor,flat=find()
 assert.match(flat.vert,/flat out vec3 vColor/)
 assert.match(flat.frag,/flat in vec3 vColor/)
 assert.match(flat.frag,/diffuseColor\.rgb\*=vColor/)
 assert.match(flat.frag,/outgoingLight,diffuseColor\.a/)
 mesh.instanceColor=new E.Float32BufferAttribute(new Float32Array(24*3),3)
 const smooth=find()
 assert.notEqual(smooth,flat)
 assert.match(smooth.vert,/out vec4 vColor/)
 mesh.instanceColor=new E.InterleavedBufferAttribute(new E.InstancedInterleavedBuffer(new Float32Array(8),4),3,1)
 assert.equal(find(),flat)
 mesh.instanceColor=colors
 m.vertexColors=true
 g.setAttribute('color',new E.Float32BufferAttribute(new Float32Array(24*4),4))
 assert.match(find().vert,/vColor\*=color/)
 assert.match(find().frag,/diffuseColor\*=vColor/)
 m.vertexColors=false
 assert.equal(find(),flat)
 m.onBeforeCompile=s=>{s.fragmentShader=s.fragmentShader.replace('#include <opaque_fragment>',
  'outgoingLight*=vColor.a;\n#include <opaque_fragment>')}
 m.needsUpdate=true
 assert.match(find().frag,/in vec4 vColor/)
 assert.match(find().frag,/outgoingLight\*=vColor\.a/)
})

test('a newly enabled colour define still contributes to a new tint variant',()=>{
 const p=programs(),g=new E.BoxGeometry(),m=new E.MeshStandardMaterial(),mesh=new E.InstancedMesh(g,m,1)
 g.setAttribute('color',new E.Float32BufferAttribute(new Float32Array(24*4),4))
 p.find(mesh,m,g,{screen:true})
 m.defines.USE_COLOR=1
 mesh.setColorAt(0,m.color)
 const program=p.find(mesh,m,g,{screen:true})
 assert.match(program.vert,/vColor\*=color/)
 assert.match(program.vert,/vColor\.rgb\*=instanceColor/)
})

test('reuse the last exact translation per stage and retry failures',()=>{
 const calls=[]
 let fail=true
 const p=programs((source,vertex)=>{
  calls.push(vertex?'vertex':'fragment')
  if(fail&&source.includes('.123')){fail=false;throw Error('retry')}
  return source
 })
 const g=new E.BoxGeometry(),mesh=new E.Mesh(g)
 const find=(x,y)=>p.find(mesh,new E.ShaderMaterial({
  vertexShader:'void main(){gl_Position=vec4(position,'+x+');}',
  fragmentShader:'void main(){gl_FragColor=vec4('+y+');}'
 }),g,{screen:true})
 const first=find(1,1)
 assert.equal(find(1,2).vert,first.vert)
 find(2,2)
 assert.deepEqual(calls,['vertex','fragment','fragment','vertex'])
 assert.throws(()=>find(2,.123),/retry/)
 assert.match(find(2,.123).frag,/\.123/)
 assert.deepEqual(calls.slice(4),['fragment','fragment'])
 find(1,3)
 assert.deepEqual(calls.slice(6),['vertex','fragment'])
})

test('macro changes take effect at their own lines and keep inactive branches out',()=>{
 const vs=[
  'void main(){',
  'float a=GAIN;',
  '#ifdef FLAG',
  '#undef GAIN',
  '#define GAIN 3.',
  '#else',
  '#define GAIN 99.',
  '#endif',
  'float b=GAIN;',
  '#undef GAIN',
  'float GAIN=7.;',
  'gl_Position=vec4(a,b,GAIN,1.);',
  '}'
 ].join('\n')
 const spec={mode:'custom',flags:{GAIN:'2.',FLAG:1},vs,fs:'void main(){gl_FragColor=vec4(GAIN);}'}
 const {vert,frag}=compilePair({material:s=>s},spec)
 assert.match(vert,/float a=2\.;\nfloat b=3\.;\nfloat GAIN=7\.;/)
 assert.match(frag,/evOut=vec4\(2\.\)/)
 assert.doesNotMatch(vert,/99\./)
})

test('prewarming and switching sample counts reuse the correct tint stages',()=>{
 const p=programs(),g=new E.BoxGeometry(),m=new E.MeshStandardMaterial(),mesh=new E.InstancedMesh(g,m,2)
 mesh.setColorAt(0,m.color)
 const camera=new E.PerspectiveCamera(),scene=new E.Scene(),destination={formats:['rgba8unorm'],samples:1}
 scene.add(mesh)
 p.pipeline=program=>program
 const renderer={programs:p,options:{},clippingPlanes:[],screen:()=>destination,streams:{describe:()=>({})}}
 const warm=()=>[...Surface.prototype.compile.call(renderer,mesh,camera,scene)][0]
 const find=()=>p.find(mesh,m,g,{world:scene,screen:true,sunOnly:true,eye:camera,destination})
 const flat=warm()
 assert.equal(find(),flat)
 destination.samples=4
 const smooth=warm()
 assert.notEqual(smooth,flat)
 assert.match(smooth.vert,/out vec4 vColor/)
 for(const samples of [1,4,1,4]){
  destination.samples=samples
  assert.equal(warm(),samples===1?flat:smooth)
  assert.equal(find(),warm())
 }
 assert.equal(p.cache.size,2)
 m.vertexColors=true
 g.setAttribute('color',new E.Float32BufferAttribute(new Float32Array(24*4),4))
 const mixed=warm()
 destination.samples=1
 assert.equal(warm(),mixed)
 assert.equal(p.cache.size,3)
})
