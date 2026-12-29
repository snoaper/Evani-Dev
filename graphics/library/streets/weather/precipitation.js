import * as T from 'three'
import {airGLSL,hazeUniforms as haze} from './haze.js'

// Rain, snow and sunlit dust. One draw each. The particles live in boxes
// that wrap around the camera, three nested ones for rain and snow: a few
// large drops close by, most in the street, and a fine veil far off.
// A drop is a small lens. It shows the bright air behind and above it, so it
// takes its colour from there: light against a dark wall, lost against the
// sky, glittering toward the sun.

// Motion as the camera sees it, so streaks lean in when the tank drives off.
const cruise={value:new T.Vector3()},beam={value:new T.Vector3()}
const was=new T.Vector3(),step=new T.Vector3()
let known=false
/** Once a frame: how fast the camera travels, and the light of the sun. */
export function weatherView(camera,dt,sun){
  if(dt>0){
    step.copy(camera.position).sub(was).divideScalar(dt)
    // A cut to another place is not a movement.
    if(!known||step.length()>55)cruise.value.set(0,0,0)
    else cruise.value.lerp(step,1-Math.exp(-10*dt))
  }
  known=true;was.copy(camera.position)
  beam.value.set(sun.color.r,sun.color.g,sun.color.b).multiplyScalar(sun.intensity)
}

const vertex=`
  uniform float clock,pixelScale,amount,alien;
  uniform vec3 cruise,beam,hazeColor,hazeLight;
  uniform vec4 hazeGlow;
  varying float alpha;
  varying vec3 tone;
  ${airGLSL}
  #ifdef WX_RAIN
    attribute vec4 wxSeed;
    varying vec3 streak;
  #else
    attribute float sizeSeed;
    varying vec4 smear;
    varying float spin;
  #endif
  void main(){
    #ifdef WX_RAIN
      vec4 seed=wxSeed;
    #else
      vec4 seed=vec4(position,sizeSeed);
    #endif
    float phase=seed.x*36.+seed.z*124.,layer=fract(seed.w*61.7);
    vec3 box=vec3(42.,24.,42.),motion,wind;
    #ifdef WX_RAIN
      box=layer<.2?vec3(18.,12.,18.):layer<.66?box:vec3(96.,40.,96.);
      float speed=16.+6.*seed.w;
      float gust=sin(clock*1.41+seed.y*1.22);
      motion=vec3(-4.2,-speed,1.42)*clock;
      motion.x+=.69*gust;
      motion.z+=sin(clock*.89+phase)*.24;
      wind=vec3(-4.2+.97*cos(clock*1.41+seed.y*1.22),-speed,1.42);
    #elif defined(WX_DUST)
      box=vec3(29.,12.,29.);
      motion=vec3(-.72,.085,.18)*clock;
      motion+=vec3(cos(clock+phase),sin(.8*clock+phase),sin(.74*clock+phase))*.24;
      wind=vec3(-.72,.085,.18);
    #else
      box=layer<.3?vec3(13.,9.,13.):layer<.64?box:vec3(104.,44.,104.);
      motion=vec3(-1.32,-1.23-.91*seed.w,.43)*clock;
      motion.x+=sin(clock*1.13+phase)*.59+.47*sin(clock*1.81+seed.y*3.);
      motion.z+=cos(clock*.84+phase)*.46;
      motion.y+=sin(clock*.95+phase)*.29;
      wind=vec3(-1.32+cos(clock*1.13+phase)*.67+.85*cos(clock*1.81+seed.y*3.),-1.23-.91*seed.w,.43-sin(clock*.84+phase)*.39);
    #endif
    vec3 offset=mod(seed.xyz*box+motion-cameraPosition+.5*box,box)-box*.5;
    vec4 eye=vec4(mat3(viewMatrix)*offset,1.);
    float d=length(offset),depth=max(.1,-eye.z);
    vec3 dir=offset/max(.01,d);
    float mu=max(0.,dot(dir,hazeLight));
    alpha=amount*(.47+.53*seed.w)*smoothstep(.72,2.1,d)*(1.-smoothstep(.28*box.x,.49*box.x,d));
    alpha*=1.-smoothstep(.38,.49,abs(offset.y)/box.y);
    // Speed across the picture, in metres a second at this depth.
    vec3 fall=mat3(viewMatrix)*(wind-cruise);
    vec2 vel=fall.xy+eye.xy*(fall.z/depth);
    float projected=length(vel);
    vec2 tangent=vel/max(.001,projected);
    #ifdef WX_RAIN
      // Screen-aligned, tapered ribbons, as long as a drop travels during
      // one exposure. Close to the lens they stop short of giant streaks.
      vec2 normal2=vec2(tangent.y,-tangent.x);
      float extent=min(projected*(.0088+.0038*seed.w),.05*depth);
      float real=.0017*(.7+.6*seed.w)*pixelScale/depth,width=clamp(real,.6,2.3);
      eye.xy+=tangent*position.y*extent+normal2*position.x*width*depth/pixelScale;
      streak=vec3(position.xy,phase);
      alpha*=(.84+.16*gust)*pow(min(1.,real/width),.6);
      // The longer the streak, the thinner the light of the drop is spread.
      alpha*=mix(1.,.62,smoothstep(.1,.5,extent));
      tone=airToward(dir)*(1.14+.1*seed.x)+beam*(.012+.3*pow(mu,9.));
      tone=mix(tone,vec3(.537,.354,.796),alien);
    #elif defined(WX_DUST)
      float size=clamp(pixelScale*(.0052+seed.w*.013)/depth,1.25,9.5);
      gl_PointSize=size;spin=phase+clock*(.74+.61*seed.w);smear=vec4(0.,0.,1.,0.);
      alpha*=.85+.15*cos(spin);
      // Dust hardly shows until one looks toward the light.
      tone=beam*vec3(.98,.9,.78)*(.035+.2*mu*mu*mu*mu);
    #else
      float real=pixelScale*(.011+.017*seed.w*seed.w)/depth,size=clamp(real,1.4,24.);
      float trail=min(projected*pixelScale/depth*.0125,28.);
      gl_PointSize=size+trail;
      spin=phase+clock*(.74+.61*seed.w);
      smear=vec4(tangent.x,-tangent.y,size/(size+trail),size);
      alpha*=min(1.,real*real/(size*size)*1.6+.05)*mix(1.,size/(size+trail),.75);
      tone=airToward(dir)*.86+beam*(.09+.16*pow(mu,3.));
    #endif
    gl_Position=projectionMatrix*eye;
  }`
const fragment=`
  varying float alpha;
  varying vec3 tone;
  #ifdef WX_RAIN
    varying vec3 streak;
  #else
    varying vec4 smear;
    varying float spin;
  #endif
  void main(){
    float a=alpha;
    #ifdef WX_RAIN
      a*=1.-smoothstep(.02,1.,abs(streak.x));
      a*=smoothstep(-1.,.04,streak.y)*(1.-smoothstep(.55,1.,streak.y));
      // Falling drops wobble, and the highlight comes and goes with it.
      a*=.86+.14*sin(streak.y*17.+streak.z);
    #else
      vec2 p=gl_PointCoord*2.-1.;
      p-=smear.xy*clamp(dot(p,smear.xy),smear.z-1.,1.-smear.z);
      p/=smear.z;
      float r=length(p);
      // Up close a flake is a clump, not a disc.
      r*=1.+.2*smoothstep(3.,9.,smear.w)*cos(3.*atan(p.y,p.x+.0001)+spin);
      a*=1.-smoothstep(.12,1.,r);
    #endif
    gl_FragColor=vec4(tone,a);
  }`

export function precipitation(kind,count,random,clock){
  const rain=kind==='rain',dust=kind==='dust',more=kind==='snow'?2*count:0
  const seeds=new Float32Array((count+more)*4)
  for(let i=0;i<count*4;i++)seeds[i]=random()
  // The shared sequence places other things too, so extra flakes bring their own.
  for(let i=count*4,s=77;i<seeds.length;i++){s=Math.imul(s,1664525)+1013904223>>>0;seeds[i]=s/4294967296}
  const geometry=rain?new T.InstancedBufferGeometry():new T.BufferGeometry()
  if(rain){
    geometry.setAttribute('position',new T.Float32BufferAttribute([-1,-1,0,1,-1,0,-1,1,0,1,1,0],3))
    geometry.setIndex([0,1,2,2,1,3])
    geometry.setAttribute('wxSeed',new T.InstancedBufferAttribute(seeds,4))
    geometry.instanceCount=count
  }else{
    // One point per seed. The position and size share a single attributes buffer.
    const data=new T.InterleavedBuffer(seeds,4)
    geometry.setAttribute('position',new T.InterleavedBufferAttribute(data,3,0))
    geometry.setAttribute('sizeSeed',new T.InterleavedBufferAttribute(data,1,3))
  }
  const material=new T.ShaderMaterial({
    name:'Weather · '+kind,depthWrite:false,transparent:true,vertexShader:vertex,fragmentShader:fragment,
    defines:rain?{WX_RAIN:1}:dust?{WX_DUST:1}:{},
    uniforms:{clock,cruise,beam,alien:{value:0},amount:{value:0},pixelScale:{value:1},
      hazeColor:haze.hazeColor,hazeLight:haze.hazeLight,hazeGlow:haze.hazeGlow}
  })
  const particles=rain?new T.Mesh(geometry,material):new T.Points(geometry,material)
  particles.frustumCulled=false
  particles.renderOrder=3
  // Phones keep the original number of flakes.
  particles.userData.few=full=>{if(more)geometry.setDrawRange(0,full?count+more:count)}
  return particles
}
