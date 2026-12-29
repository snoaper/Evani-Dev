// Run with Node 18+ to rebuild the GLB samples beside this script. No external modules.
import { mkdirSync, writeFileSync } from 'node:fs';
import { grassPatch, grassPresets } from './lawn-grass.mjs';
import { windowFacade } from './window-facade.mjs';

const folder = new URL('./meshes/', import.meta.url);
mkdirSync(folder, {recursive:true});
const sampleSeed = 31057;
const padded = n => Math.ceil(n/4)*4;
function word(n) {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(n);
  return bytes;
}

function normals(p, indices) {
  const result = new Float32Array(p.length);
  for (let i=0; i<indices.length; i+=3) {
    const a=3*indices[i], b=3*indices[i+1], c=3*indices[i+2];
    const x=p[b]-p[a], y=p[b+1]-p[a+1], z=p[b+2]-p[a+2];
    const u=p[c]-p[a], v=p[c+1]-p[a+1], w=p[c+2]-p[a+2];
    for (const k of [a,b,c]) {
      result[k]+=y*w-z*v;
      result[k+1]+=z*u-x*w;
      result[k+2]+=x*v-y*u;
    }
  }
  for (let i=0; i<result.length; i+=3) {
    const r=Math.hypot(result[i],result[i+1],result[i+2]);
    if (!(r>0)) throw new Error('Degenerate vertex');
    for (let k=i; k<i+3; k++) result[k]/=r;
  }
  return result;
}

function writeMesh(name, geometry, materials, groups) {
  const {position, normal, uv, color} = geometry;
  const bufferViews=[], accessors=[], pieces=[];
  let offset=0;
  function append(array, dimensions, options={}) {
    const type = ['','SCALAR','VEC2','VEC3','VEC4'][dimensions];
    const componentType = array instanceof Float32Array ? 5126 :
      array instanceof Uint16Array ? 5123 : array instanceof Uint32Array ? 5125 : 5121;
    const bytes = Buffer.from(array.buffer,array.byteOffset,array.byteLength);
    const bufferView=bufferViews.length;
    bufferViews.push({buffer:0, byteLength:bytes.length, byteOffset:offset,
                      target:dimensions===1 ? 34963 : 34962});
    pieces.push(bytes,Buffer.alloc(padded(bytes.length)-bytes.length));
    offset+=padded(bytes.length);
    return accessors.push({bufferView, componentType, type, count:array.length/dimensions, ...options})-1;
  }
  const min=[Infinity,Infinity,Infinity], max=[-Infinity,-Infinity,-Infinity];
  position.forEach((x,i)=>{
    min[i%3]=Math.min(x,min[i%3]);
    max[i%3]=Math.max(x,max[i%3]);
  });
  const attributes={
    POSITION:append(position,3,{min,max}), NORMAL:append(normal,3), TEXCOORD_0:append(uv,2)
  };
  if (color) {
    const rgba = new Uint8Array(position.length/3*4).fill(255);
    color.forEach((x,i)=>{rgba[4*Math.floor(i/3)+i%3]=Math.round(255*Math.max(0,Math.min(x,1)));});
    attributes.COLOR_0=append(rgba,4,{normalized:true});
  }
  const Index = position.length/3<=65535 ? Uint16Array : Uint32Array;
  const primitives=[];
  groups.forEach((faces,material)=>{
    if (faces.length) primitives.push({attributes, material, indices:append(new Index(faces),1)});
  });
  const document={
    asset:{version:'2.0', generator:'Lexi-assets procedural mesh baker'},
    scene:0, scenes:[{nodes:[0]}], nodes:[{name,mesh:0}], meshes:[{name,primitives}],
    materials, accessors, bufferViews, buffers:[{byteLength:offset}]
  };
  const json=Buffer.from(JSON.stringify(document));
  const length=padded(json.length);
  const output=Buffer.concat([Buffer.from('glTF'),word(2),word(28+length+offset),
    word(length),Buffer.from('JSON'),json,Buffer.alloc(length-json.length,32),
    word(offset),word(0x004e4942),...pieces]);
  writeFileSync(new URL(name+'.glb',folder),output);
}

for (const preset of grassPresets) {
  const tall = grassPresets.indexOf(preset)>=14 && preset!=='seashorePaspalum';
  const patch=grassPatch(preset,sampleSeed,{clumps:20,segments:4,size:tall?1:.28});
  patch.normal=normals(patch.position,patch.index);
  const material={name:'Foliage',doubleSided:true,
    pbrMetallicRoughness:{metallicFactor:0,roughnessFactor:.88}};
  writeMesh('grass-'+preset,patch,[material],[patch.index]);
}

function linear(hex) {
  return [16,8,0].map(bit=>{
    const v=((hex>>>bit)&255)/255;
    return v<=.04045?v/12.92:((v+.055)/1.055)**2.4;
  });
}

function building() {
  const p=[], n=[], tex=[], groups=[];
  const half=7, height=6*3.2+.33;
  let palette;
  for (let side=0;side<4;side++) {
    const face=windowFacade(sampleSeed+side,{bays:4,floors:6,balconyEvery:3});
    palette=face.palette;
    const base=p.length/3;
    const cos=[1,0,-1,0][side],sin=[0,1,0,-1][side];
    for (let i=0;i<face.position.length;i+=3) {
      const x=face.position[i],z=half+face.position[i+2];
      p.push(cos*x+sin*z,face.position[i+1],cos*z-sin*x);
      const nx=face.normal[i],nz=face.normal[i+2];
      n.push(cos*nx+sin*nz,face.normal[i+1],cos*nz-sin*nx);
    }
    tex.push(...face.uv);
    for (const i of face.index) (groups[face.material[i]]??=[]).push(base+i);
  }
  for (const sign of [1,-1]) {
    const base=p.length/3;
    for (const [u,v] of [[0,0],[1,0],[1,1],[0,1]]) {
      p.push((2*u-1)*half,sign===1?height:0,(1-2*v)*half*sign);
      n.push(0,sign,0); tex.push(u,v);
    }
    groups[0].push(base,base+1,base+2,base,base+2,base+3);
  }
  const materials=palette.map(m=>({
    name:m.name,doubleSided:true,
    pbrMetallicRoughness:{baseColorFactor:[...linear(m.rgb),1],
      roughnessFactor:m.roughness,metallicFactor:m.name==='bronze'?.82:0},
    ...(m.emission?{emissiveFactor:linear(m.emission)}:{})
  }));
  writeMesh('window-building',{position:new Float32Array(p),normal:new Float32Array(n),
    uv:new Float32Array(tex)},materials,groups);
}
building();
