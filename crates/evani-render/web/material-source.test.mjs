import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import {integer,normalize,specialize} from './material-source.mjs'
import {compilePair} from './compile.mjs'

const passthrough={material:s=>s}
const pair=(vs,fs,flags={})=>({mode:'custom',vs,fs,flags})
const simple='void main(){gl_Position=vec4(position,1.);}'
const shaderDir=new URL('../../../target/browser-material/',import.meta.url)
test('explicit short loops resolve macros and preserve independent local scopes',()=>{
 const fs='void main(){float v=0.;\n#pragma evani unroll\n for (int k = 0; k < COUNT; ++k){ float t=float(k); {v+=t;} }gl_FragColor=vec4(v);}'
 const compiled=specialize(fs,{COUNT:3})
 assert.doesNotMatch(compiled,/\bfor\b|pragma|\0/)
 assert.deepEqual([...compiled.matchAll(/const int k=(\d);/g)].map(m=>m[1]),['0','1','2'])
 assert.equal(compiled.match(/float t=float\(k\)/g).length,3)
 assert.match(specialize(fs.replace('#pragma evani unroll',''),{COUNT:3}),/\bfor\b/)
})
test('direct subscripts become static after unrolling without capturing a shadowed name',()=>{
 const prefix='#pragma evani unroll\nfor(int j=0;j<2;j++){'
 const lowered=specialize(prefix+'if(j<n){w+=a[ j ]*lights[j]+a[j+1]+a[q.j];}}')
 for(const i of [0,1])assert.ok(lowered.includes('w+=a['+i+']*lights['+i+']+a[j+1]+a[q.j];'))
 for(const decl of ['int j=1;','int k=1, j=0;','int\n j=1;']){
  const text=specialize(prefix+'{'+decl+'w+=a[j];}}')
  assert.equal(text.match(/a\[j\]/g).length,2)
 }
})
test('compiled lamp reads have static WGSL indices and preserve the active light count',async t=>{
 const api=await compiler(t)
 if(!api)return
 const fs='uniform vec4 lamp[3]; uniform int count; void main(){vec4 c=vec4(0.);\n#pragma evani unroll\nfor(int i=0;i<3;i++){if(i<count){c+=lamp[i];}}gl_FragColor=c;}'
 const {frag}=compilePair(api,pair(simple,fs))
 assert.equal(frag.match(/\.lamp\[[012][iu]?\]/g)?.length,3)
 assert.equal(frag.match(/\.count\b/g)?.length,3)
})
test('unroll hint leaves uncommon flow and large bounds alone',()=>{
 for(const loop of ['for(int i=1;i<3;i++){a();}','for(int i=0;i<32;i++){a();}',
   'for(int i=0;i<n;i++){a();}','for(int i=0;i<4;i++){if(i>2) break;}',
   'for(int i=0;i<3;i++){continue;}','for(int i=0;i<3;i++){'+ 'x++;'.repeat(2800)+'}']){
  assert.equal(specialize('#pragma evani unroll\n'+loop).trim(),loop)
 }
})
test('short sampling loops round-trip through the WebGPU frontend',async t=>{
 const api=await compiler(t)
 if(!api)return
 const fs='uniform sampler2D t; void main(){vec4 c=vec4(0.);\n#pragma evani unroll\nfor(int i=0;i<3;i++){c+=texture2D(t,vec2(float(i)*.1));}gl_FragColor=c;}'
 const {frag}=compilePair(api,pair(simple,fs))
 assert.equal(frag.match(/textureSample\(/g).length,3)
 assert.doesNotMatch(frag,/\bloop\s*\{/)
})
async function compiler(t){
 let api
 try{api=await import(new URL('evani_web_shaders.js',shaderDir))}
 catch(e){
  if(e.code!=='ERR_MODULE_NOT_FOUND')throw e
  t.skip('Build evani-web-shaders to run WGSL translation tests')
  return
 }
 api.initSync({module:await readFile(new URL('evani_web_shaders_bg.wasm',shaderDir))})
 return api
}

test('constant expressions support GLSL precedence, flags, and array lengths',()=>{
 assert.equal(integer('1 + 2 * 3 << 1'),14)
 assert.equal(integer('7 / 3 + -3 % 2'),1)
 assert.equal(integer('~0x0u & 5'),5)
 assert.equal(integer('SLICES * (2 + 1)',new Map([['SLICES',4]])),12)
 assert.equal(integer('1 != 0 && !MISSING && ((1|2) == 3)'),1)
 assert.throws(()=>integer('value()',new Map()),/Invalid constant/)
 assert.throws(()=>integer('0 || 1;'),/Invalid constant/)
 const p=compilePair(passthrough,pair(simple,`
   const int layers=2;
   uniform vec3 tints[COUNTS * layers];
   void main(){gl_FragColor=vec4(tints[3],1.);}
 `,{COUNTS:2}))
 assert.equal(p.pack.fields[0].count,4)
 assert.equal(p.pack.bytes,64)
})

test('function macros preserve nested argument boundaries and multiline expressions',()=>{
 const s=specialize(`
 #define DOUBLE(x) ((x)+(x))
 #define PICK(a,b) b
 #define SAMPLE(s,uv) texture(s,uv)
 #if defined(EDGE) && !defined(LOW) && (CASCADES*2 == 4)
    vec3 result=PICK(wrong, SAMPLE(field,
      vec2(0., DOUBLE(DOUBLE(4.))))).xyz;
 #elif 0
    #error inactive
 #else
    wrong
 #endif
 #undef EDGE
 #ifdef EDGE
    wrong
 #endif
 `,{EDGE:'',LOW:false,CASCADES:2})
 assert.equal(s.replace(/\s/g,''),'vec3result=texture(field,vec2(0.,((((4.)+(4.)))+(((4.)+(4.)))))).xyz;')
 assert.throws(()=>specialize('#define F(x) x\nF(a,b)'),/Wrong argument count/)
 assert.throws(()=>specialize('#else'),/Unexpected else/)
 assert.throws(()=>specialize('#if 1'),/Unclosed/)
 assert.throws(()=>specialize('#include <unknown>'),/Unresolved material/)
})

test('unreachable helpers do not reserve texture slots or scalar uniforms',()=>{
 const spec=pair(simple,`
  uniform sampler2D noisy,liveMap;
  uniform vec3 unreachable;
  vec3 unused(vec2 p){return texture2D(noisy,p).rgb*unreachable;}
  vec3 load(vec2 p){return texture2D(liveMap,p).rgb;}
  vec3 paint(vec2 p);
  vec3 surface(vec2 p){return paint(p);}
  vec3 paint(vec2 p){return load(p);}
  void main(){gl_FragColor=vec4(surface(vec2(0.)),1.);}
 `)
 const p=compilePair(passthrough,spec)
 assert.deepEqual(p.textures.map(t=>t.name),['liveMap'])
 assert.equal(p.pack.fields.length,0)
 assert.doesNotMatch(p.frag,/noisy|unused|unreachable/)
 assert.ok(p.frag.indexOf('vec3 paint(')<p.frag.indexOf('vec3 surface('))
})

test('constant colour palettes preserve binary32 values including signed zero',()=>{
 const text=normalize(`
  const vec3 tint=uintBitsToFloat(uvec3(1065353216u,1037774574u,2147483648u));
  void main(){gl_FragColor=vec4(tint,1.);}
 `)
 const components=/tint=vec3\(([^)]+)\)/.exec(text)[1].split(',').map(Number)
 const data=new Float32Array(components)
 assert.deepEqual([...new Uint32Array(data.buffer)],[1065353216,1037774574,2147483648])
})

test('matrix columns, centroid interpolation, and integer varyings survive translation',async t=>{
 const api=await compiler(t)
 if(!api)return
 const vary='varying mat3 frame; centroid varying vec4 paint; flat varying int surface;'
 const p=compilePair(api,pair(
  vary+`void main(){frame=mat3(modelMatrix);paint=color;surface=int(position.x);gl_Position=vec4(position,1.);}`,
  vary+`void main(){gl_FragColor=vec4(frame*paint.rgb,float(surface));}`),{colorSize:4})
 assert.equal(p.interstage,5)
 for(const code of [p.vert,p.frag]){
  assert.match(code,/@location\(2\).*evVary2/)
  assert.match(code,/@location\(3\) @interpolate\(perspective, centroid\)/)
  assert.match(code,/@location\(4\) @interpolate\(flat\)/)
 }
})

test('PBR hooks, vector remainders and particle rotations translate to WGSL',async t=>{
 const api=await compiler(t)
 if(!api)return
 const p=compilePair(api,pair(`
  void main(){
   vec3 axis=normalize(position);
   mat3 rotation=outerProduct(axis,axis);
   gl_Position=vec4(rotation*position,1.);
  }`,`
  vec3 pigment(const in vec3 tint);
  vec3 material(in const vec3 tint){return pigment(tint);}
  vec3 pigment(const in vec3 tint){return tint*.8;}
  void main(){
   ivec2 tile=ivec2(gl_FragCoord.xy)%3;
   gl_FragColor=vec4(material(vec3(tile,1.)),1.);
  }`))
 assert.match(p.vert,/@vertex/)
 assert.match(p.frag,/@fragment/)
 assert.match(p.frag,/fn pigment\(/)
})

test('structure members with built-in names do not add geometry streams',()=>{
 const vertex=`
  struct Lamp {vec3 color;vec3 normal;};
  void main(){
   Lamp lens=Lamp(vec3(1.),vec3(0.,0.,1.));
   gl_Position=vec4(position + lens.color * lens.normal,1.);
  }`
 const p=compilePair(passthrough,pair(vertex,'void main(){gl_FragColor=vec4(1.);}'))
 assert.deepEqual(p.attributes.map(a=>a.name),['position'])
})

test('padded uniform arrays keep nested indices and boolean flags',async t=>{
 const api=await compiler(t)
 if(!api)return
 const p=compilePair(api,pair(simple,`
  uniform int lookup[4];
  uniform bool activeLayer[4];
  uniform vec2 point[4];
  void main(){
   int slot=lookup[lookup[int(gl_FragCoord.x)%4]];
   gl_FragColor=activeLayer[slot]?vec4(point[lookup[slot]],1.,1.):vec4(0.);
  }
 `))
 assert.equal(p.pack.bytes,192)
 assert.deepEqual(p.pack.fields.map(f=>f.stride),[4,4,4])
 assert.match(p.frag,/evArray_activeLayer: array<vec4<i32>, 4>/)
 assert.match(p.frag,/evArray_point: array<vec4<f32>, 4>/)
})

test('display-space crop macros preserve cube, layered and depth bindings',async t=>{
 const api=await compiler(t)
 if(!api)return
 const p=compilePair(api,pair(simple,`
  #version 300 es
  #define READ(map,uv,scale) texture(map,min(uv,scale.zw)*scale.xy)
  uniform samplerCube sky;
  uniform highp sampler2DArray sheets;
  uniform sampler2D depth;
  uniform vec4 region;
  layout(location=0) out vec4 paint;
  layout(location=1) out vec2 coverage;
  void main(){
   vec2 st=gl_FragCoord.xy*.01;
   paint=texture(sky,vec3(st,1.))+texture(sheets,vec3(st,0.));
   coverage=vec2(READ(depth,st,region).r,paint.a);
  }
 `),{screen:true,depthNames:new Set(['depth'])})
 assert.equal(p.outputCount,2)
 assert.deepEqual(p.textures.map(x=>[x.name,x.dimension,x.depth]),[
  ['sky','cube',false],['sheets','2d-array',false],['depth','2d',true]
 ])
 assert.ok(p.pack.fields.some(x=>x.name==='evViewport'))
 assert.match(p.frag,/texture_depth_2d/)
 assert.match(p.frag,/texture_cube<f32>/)
 assert.match(p.frag,/texture_2d_array<f32>/)
})
