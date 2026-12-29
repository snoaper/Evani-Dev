// A mesh can opt into testing depth before its expensive colour shader.
// Do not infer this from opacity alone. In particular a refracting material
// can be solid geometry that samples an earlier view, or actual cutouts.
import {NoBlending,NormalBlending} from './surfaces.mjs'

const position=/@builtin\(\s*position\s*\)/
const unsafe=/\b(?:discard|textureStore|atomic\w*)\b|@builtin\(\s*(?:frag_depth|sample_mask)\s*\)|var\s*<\s*storage\s*,\s*read_write\b/

export function primeable(o,m,program,pass){
 if(!pass.depth||pass.depthOnly||pass.formats.length!==1||program.outputCount!==1||
    !o.isMesh||o.isPoints||o.isLine||o.isSprite||o.isBatchedMesh||o.isInstancedMesh||
    o.isSkinnedMesh||o.morphTargetInfluences||o.gpuRegions||o.gpuInstances||
    !m.depthTest||!m.depthWrite||!m.colorWrite||m.depthFunc!==3||m.polygonOffset||
    m.alphaMap||m.alphaTest||m.alphaToCoverage||m.alphaHash||m.transparent||m.transmission||
    m.stencilWrite||m.wireframe||m.blending!==NormalBlending&&m.blending!==NoBlending)return false
 // Only immutable linked shader sources can cache this part. Pipeline
 // selection still rechecks the material and draw state on every use.
 return program.safePrime??=(typeof program.vert==='string'&&typeof program.frag==='string'&&
  position.test(program.vert)&&!unsafe.test(program.frag)&&!unsafe.test(program.vert))
}

export function primeVertex(programs,program){
 // Use the very same invariant position computation for both draws, even
 // when the colour stage needs varyings the depth stage does not consume.
 return program.primeVertex??=programs.module(
  program.vert.includes('@invariant')?program.vert:program.vert.replace(position,'@invariant $&'),
  program.label+' invariant vertex')
}

export function primeDescription(programs,desc){
 const label=desc.label+' depth'
 return {...desc,label,fragment:{
  module:programs.module('@fragment fn main() {}','Solid depth'),entryPoint:'main',
  targets:[{format:desc.fragment.targets[0].format,writeMask:0}]
 }}
}
