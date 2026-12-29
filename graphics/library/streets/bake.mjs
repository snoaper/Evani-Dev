// Rebuild the Y-up, metre-scale street kit with Node 24 and Three.js 0.187.0.
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import * as forms from './street/mouldings.js'
import {renown} from './street/renown.js'
import {boulder,lion,horseman,seaGod,goddess} from './geometry/sculpt.js'

const folder=new URL('./meshes/',import.meta.url)
const check=process.argv.includes('--check')
if(!check)mkdirSync(folder,{recursive:true})
const word=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);return b}
const pad=(b,x=0)=>Buffer.concat([b,Buffer.alloc((4-b.length%4)%4,x)])
function bake(name,g,gilt=false){
  const pts=Float32Array.from(g.pos??g.attributes.position.array)
  const indices=g.pos?g.index:(g.index?.array??Array.from({length:pts.length/3},(_,i)=>i))
  const colours=g.attributes?.color?.array
  const count=pts.length/3
  assert(Number.isInteger(count)&&count>0&&count<65536&&pts.every(Number.isFinite))
  const lo=[Infinity,Infinity,Infinity],hi=lo.map(x=>-x)
  for(let i=0;i<pts.length;i++){
    lo[i%3]=Math.min(lo[i%3],pts[i]);hi[i%3]=Math.max(hi[i%3],pts[i])
  }
  const faces=[],normal=new Float32Array(pts.length)
  for(let i=0;i<indices.length;i+=3){
    const a=indices[i],b=indices[i+1],c=indices[i+2]
    for(const p of [a,b,c])assert(Number.isInteger(p)&&p>=0&&p<count)
    const edge=p=>[0,1,2].map(k=>pts[3*p+k]-pts[3*a+k])
    const [x,y,z]=edge(b),[u,v,w]=edge(c)
    const cross=[y*w-z*v,z*u-x*w,x*v-y*u]
    if(Math.hypot(...cross)<1e-12)continue
    faces.push(a,b,c)
    for(const p of [a,b,c])for(let k=0;k<3;k++)normal[3*p+k]+=cross[k]
  }
  assert(faces.length)
  const authored=g.nor??g.attributes.normal.array
  const rgb=new Float32Array(pts.length)
  for(let i=0;i<pts.length;i+=3){
    let n=authored.slice(i,i+3)
    if(!(Math.hypot(...n)>1e-8))n=normal.slice(i,i+3)
    const len=Math.hypot(...n)
    for(let k=0;k<3;k++){
      normal[i+k]=len?n[k]/len:Number(k===1)
      rgb[i+k]=Math.min(1,Math.max(0,colours?.[i+k]??g.hollow?.[i/3]??1))
    }
  }
  assert(normal.every(Number.isFinite)&&rgb.every(Number.isFinite))
  const chunks=[],bufferViews=[],accessors=[]
  let offset=0
  function add(array,bounds={}){
    const idx=array instanceof Uint16Array
    const b=pad(Buffer.from(array.buffer,array.byteOffset,array.byteLength))
    chunks.push(b)
    bufferViews.push({buffer:0,byteOffset:offset,byteLength:array.byteLength,target:idx?34963:34962})
    offset+=b.length
    accessors.push({bufferView:bufferViews.length-1,componentType:idx?5123:5126,
      type:idx?'SCALAR':'VEC3',count:idx?array.length:count,...bounds})
    return accessors.length-1
  }
  const attributes={POSITION:add(pts,{min:lo,max:hi}),NORMAL:add(normal),COLOR_0:add(rgb)}
  const primitive={attributes,indices:add(Uint16Array.from(faces)),material:0}
  const pbrMetallicRoughness=gilt?{baseColorFactor:[1,.65,.19,1],metallicFactor:.8,roughnessFactor:.37}
    :{baseColorFactor:[1,.96,.9,1],metallicFactor:0,roughnessFactor:.83}
  const doc={asset:{version:'2.0',generator:'Lexi-assets streets'},scene:0,scenes:[{nodes:[0]}],
    nodes:[{mesh:0,name}],meshes:[{name,primitives:[primitive]}],materials:[{pbrMetallicRoughness,doubleSided:true}],
    buffers:[{byteLength:offset}],bufferViews,accessors}
  const json=pad(Buffer.from(JSON.stringify(doc)),32)
  const data=Buffer.concat([Buffer.from('glTF'),word(2),word(28+json.length+offset),word(json.length),
    Buffer.from('JSON'),json,word(offset),word(0x004e4942),...chunks])
  const url=new URL(name+'.glb',folder)
  if(check)assert.deepEqual(readFileSync(url),data)
  else writeFileSync(url,data)
}
for(const [key,make] of Object.entries(forms))if(typeof make==='function')bake(key,make())
bake('round-pediment',forms.pediment(true))
for(const [key,make] of Object.entries({boulder,lion,horseman,seaGod,goddess}))bake(key,make())
bake('renown',renown(),true)
bake('renown-mirrored',renown(true),true)
