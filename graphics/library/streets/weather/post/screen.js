import * as T from 'three'

// One triangle that covers the screen, shared by every full-screen pass.
const triangle=new T.BufferGeometry()
triangle.setAttribute('position',new T.Float32BufferAttribute([-1,-1,0,3,-1,0,-1,3,0],3))
triangle.setAttribute('uv',new T.Float32BufferAttribute([0,0,2,0,0,2],2))
const scene=new T.Scene(),eye=new T.OrthographicCamera(-1,1,1,-1,0,1),sheet=new T.Mesh(triangle)
sheet.frustumCulled=false;sheet.matrixAutoUpdate=false
scene.add(sheet);scene.matrixAutoUpdate=scene.matrixWorldAutoUpdate=eye.matrixWorldAutoUpdate=false

const vertex='out vec2 st;void main(){st=uv;gl_Position=vec4(position.xy,0.,1.);}'
/** @param {string} name @param {string} fragmentShader @param {Record<string,{value:any}>} uniforms @param {Record<string,any>} [defines] */
export function pass(name,fragmentShader,uniforms,defines={}){
 return new T.ShaderMaterial({name,glslVersion:T.GLSL3,vertexShader:vertex,fragmentShader,uniforms,defines,
   depthTest:false,depthWrite:false,toneMapped:false,blending:T.NoBlending})
}
export function paint(renderer,material,target){
 sheet.material=material
 renderer.setRenderTarget(target)
 renderer.render(scene,eye)
}
/** A colour target without depth. @param {any} [options] */
export function sheetTarget(options={}){
 return new T.WebGLRenderTarget(1,1,{type:T.HalfFloatType,depthBuffer:false,stencilBuffer:false,generateMipmaps:false,
   minFilter:T.LinearFilter,magFilter:T.LinearFilter,...options})
}
// Positions are rebuilt in view space from depth. The lens includes this
// frame's sub-pixel camera offset.
export const eyeSpace=`
 in vec2 st;
 uniform vec4 lens;
 uniform vec2 clipZ;
 uniform highp sampler2D sceneDepth;
 float viewZ(float d){return clipZ.x*clipZ.y/mix(clipZ.y,clipZ.x,d);}
 vec3 eyePoint(vec2 uv,float z){return vec3((2.*uv-1.+lens.zw)*lens.xy,-1.)*z;}
 vec3 unfold(vec2 e){
   vec3 n=vec3(e,1.-abs(e.x)-abs(e.y));
   float t=max(-n.z,0.);
   n.xy-=vec2(n.x>=0.?t:-t,n.y>=0.?t:-t);
   return normalize(n);
 }
 float glint(vec2 cell,float turn){return fract(52.9829189*fract(dot(cell,vec2(.06711056,.00583715)))+turn);}
`
export function readLens(u,camera){
 const p=camera.projectionMatrix.elements
 u.lens.value.set(1/p[0],1/p[5],p[8],p[9])
 u.clipZ.value.set(camera.near,camera.far)
}
