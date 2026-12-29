import test from 'node:test'
import assert from 'node:assert/strict'
import {encodeMaterialArchive,materialArchive} from './material-archive.mjs'
import {snapshot} from './library.mjs'
import {specialize} from './shading.mjs'
import {Programs} from './programs.mjs'
import {BoxGeometry,Mesh,MeshBasicMaterial,MeshStandardMaterial,ShaderMaterial} from './index.mjs'

test('authored source layers retain their uniforms and share the final stage transform',()=>{
 const geometry=new BoxGeometry(),m=new MeshBasicMaterial(),o=new Mesh(geometry,m)
 const spec={vs:'vertex',fs:'fragment',uniforms:{uPhase:{value:.3}},flags:{}}
 const calls=[]
 const layer=(material,obj,g,settings,renderer)=>{
  assert.equal(obj,o)
  assert.equal(material,m)
  assert.equal(g,geometry)
  assert.equal(renderer,r)
  assert.equal(settings.test,true)
  return spec
 }
 const r={options:{materialLayers:layer,transformShader(text,stage,mat){
  calls.push([text,stage,mat])
  return text+'!'
 }}}
 const result=specialize(m,o,geometry,{test:true},r)
 assert.equal(result.uniforms,spec.uniforms)
 assert.equal(result.vs,'vertex!')
 assert.equal(result.fs,'fragment!')
 assert.equal(spec.vs,'vertex')
 assert.deepEqual(calls,[[spec.vs,'vertex',m],[spec.fs,'fragment',m]])
 r.options.materialLayers=()=>null
 const fallback=specialize(m,o,geometry,{},r)
 assert.equal(fallback.vs,specialize(m,o,geometry,{}).vs+'!')
 assert.equal(fallback.fs,specialize(m,o,geometry,{}).fs+'!')
})

test('ambient sampling matches the available environment representation',()=>{
 const geometry=new BoxGeometry(),m=new MeshStandardMaterial(),o=new Mesh(geometry,m)
 const basic=specialize(m,o,geometry,{})
 const cube=specialize(m,o,geometry,{cubeProbe:5})
 assert.match(basic.fs,/uniform sampler2DArray evProbe;/)
 assert.doesNotMatch(basic.fs,/samplerCube/)
 assert.match(cube.fs,/uniform samplerCube evProbe;/)
 assert.doesNotMatch(cube.fs,/sampler2DArray evProbe;/)
 assert.match(cube.fs,/textureLod\(evProbe,d,level\)/)
 assert.equal(basic.vs,cube.vs)
})

test('the archive preserves exact source, duplicate stages, whitespace and names',()=>{
 const vert='\nfn work() {\n\n let _e12 = _e18 - _e9;\n}\n'
 const frag='  // $_e11 _e1 _e12z _e0123 __e20 _e1_ $-13 $$$ _e00\n\n\n'
 const shared={vert,frag,pack:{bytes:16,fields:[]},attributes:[],locations:0,interstage:0,outputCount:1,
  textures:[{name:'atlas',dimension:'2d',binding:0,stages:2}]}
 const keys=['aaa\n\nfoo\n','aaa\n\nboo\n','bbb\n\nbar\n','\n','','ñ\r\n\n']
 const entries=keys.map((key,i)=>({...shared,key,frag:frag+i}))
 const archive=encodeMaterialArchive({entries})
 assert.equal(archive.code.length,2*entries.length+1)
 const lookup=materialArchive(JSON.parse(JSON.stringify(archive)))
 assert.deepEqual(keys.map((_,i)=>lookup.keyAt(i)),keys)
 for(const {key,...expected} of entries)assert.deepEqual(lookup(key),expected)
 for(const key of ['aaa\n\nfoX\n','aaa\n\nfoo ','aaa\n foo\n','ñ\n\n\n','\n\n'])assert.equal(lookup(key),undefined)
 lookup(keys[0]).textures[0].unfiltered=true
 assert.equal(lookup(keys[0]).textures[0].unfiltered,undefined)
 assert.equal(materialArchive(null),null)
 assert.throws(()=>materialArchive({version:-1}),/Invalid material archive/)
})

test('shared reflection stays compact and version 1 and 2 records remain readable',()=>{
 const camera={name:'camera',type:'mat4',offset:0,stride:16,count:0}
 const phase={name:'phase',type:'float',offset:16,stride:1,count:0}
 const first={key:'a',vert:'vs',frag:'fs',pack:{bytes:64,fields:[camera]},
  attributes:[{name:'position',type:'vec3',location:0}],textures:[],locations:1,interstage:1,outputCount:1}
 const second={...first,key:'b',pack:{bytes:80,fields:[{...camera},phase]}}
 const data=JSON.parse(JSON.stringify(encodeMaterialArchive({entries:[first,second]})))
 assert.equal(data.version,3)
 const [a,b]=data.records
 assert.equal(a.attributes,b.attributes)
 assert.notEqual(a.pack,b.pack)
 assert.equal(data.reflection[a.pack].fields[0],data.reflection[b.pack].fields[0])
 const lookup=materialArchive(data)
 for(const {key,...expected} of [first,second])assert.deepEqual(lookup(key),expected)
 const legacy={version:1,table:['a','vs','fs'],blocks:[[0],[1],[2]],code:[[0],[1],[2]],
  records:[{...a,vert:0,frag:1,attributes:first.attributes,textures:[],pack:first.pack}]}
 assert.deepEqual(materialArchive(legacy)('a'),lookup('a'))
 const shared={...legacy,version:2,records:[{...a,vert:0,frag:1}],reflection:data.reflection}
 assert.equal(materialArchive(shared).keyAt(0),'a')
 assert.deepEqual(materialArchive(shared)('a'),lookup('a'))
 assert.throws(()=>materialArchive({...data,reflection:null}),/Invalid material archive/)
})

test('consecutive source lines are packed and read lazily without changing shader keys',()=>{
 const text=Array.from({length:300},(_,i)=>'line '+i).join('\n')
 const base={vert:text+'\n\n'+text,frag:'x\n'+text,pack:{bytes:16,fields:[]},
  attributes:[],textures:[],locations:0,interstage:0,outputCount:1}
 const keys=['z\n\n'+text+'\n\nend','a\n\n'+text+'\n\nend',text+'\n'+text]
 const entries=keys.map(key=>({...base,key}))
 const book=encodeMaterialArchive({entries})
 assert(book.blocks.some(row=>row.some(n=>n< -250)))
 const lookup=materialArchive(book)
 for(const [i,key] of keys.entries()){
  assert.equal(lookup.keyAt(i),key)
  assert.deepEqual(lookup(key),base)
  assert.equal(lookup(key.replace('line 122','line 123')),undefined)
 }
 const damaged=structuredClone(book)
 damaged.blocks[damaged.code[0][0]]=[0,-damaged.table.length]
 const partial=materialArchive(damaged)
 assert.deepEqual(partial(keys[2]),base)
 assert.throws(()=>partial.keyAt(0),/Invalid material line run/)
})

test('portable matches bypass translation and bind live uniforms per adapter',()=>{
 const texture={isTexture:true,type:1015}
 const m=new ShaderMaterial({uniforms:{data:{value:texture}},
  vertexShader:'void main(){gl_Position=vec4(position,1.);}',
  fragmentShader:'uniform sampler2D data; void main(){gl_FragColor=texture(data,vec2(0.));}'})
 const o=new Mesh(new BoxGeometry(),m)
 let translated=0
 function compile(archive,filterable){
  const device={features:new Set(filterable?['float32-filterable']:[]),
   createBindGroupLayout:()=>({}),createPipelineLayout:()=>({}),createShaderModule:()=>({})}
  const programs=new Programs({device,options:{materialArchive:archive},properties:{get:()=>({})},
   unfilteredUniforms:new Set(),depthUniforms:new Set(['tDepth'])},
   {material:(_source,vertex)=>{translated++;return vertex?'@vertex':'@fragment'}})
  const p=programs.find(o,m,o.geometry,{screen:false})
  return {programs,p}
 }
 const first=compile(null,true)
 assert.equal(translated,2)
 const archive=materialArchive(encodeMaterialArchive(snapshot(first.programs)))
 m.uniforms={data:{value:{...texture}}}
 const second=compile(archive,false)
 assert.equal(translated,2)
 assert.equal(second.p.uniforms,m.uniforms)
 assert.notEqual(first.p.uniforms,second.p.uniforms)
 assert.equal(second.p.textures[0].unfiltered,true)
 assert.equal(compile(archive,true).p.textures[0].unfiltered,undefined)
 assert.equal(translated,2)
 m.fragmentShader=m.fragmentShader.replace('vec2(0.)','vec2(1.)')
 compile(archive,true)
 assert.equal(translated,4)
})
