// Waves of the open sea in deep water: wind sea and swell from the weather of
// the day, on four square tiles of 256 by 256 points. Energy, heading and
// speed of every wave follow from its length, so a sea that is built up by the
// recorded wind also moves and breaks like one.
const TAU=6.2831853072;
const G0=9.80665;
struct Weather{
    clock:vec4f,     // time, step, reset, seed
    wind:vec4f,      // heading north and east, speed m/s, drift of foam m/s
    windSea:vec4f,   // density at the peak m2 s, peak rad/s, ln of the peak enhancement, sharpness of crests
    swell:vec4f,     // heading north and east, variance m2, peak rad/s
    white:vec4f,     // strain at which each tile breaks
    rough:vec4f      // usual departure of the strain from one on each tile
}
@group(0) @binding(0) var<uniform> sea:Weather;
@group(0) @binding(1) var<storage,read_write> scratch:array<vec4f>;
@group(0) @binding(2) var moved:texture_storage_2d_array<rgba16float,write>;
@group(0) @binding(3) var shifts:texture_2d_array<f32>;
@group(0) @binding(4) var before:texture_2d_array<f32>;
@group(0) @binding(5) var surfaceOut:texture_storage_2d_array<rgba16float,write>;
@group(0) @binding(6) var finer:texture_2d_array<f32>;
@group(0) @binding(7) var coarser:texture_storage_2d_array<rgba16float,write>;

fn turned(a:f32)->vec2f{return vec2f(cos(a),sin(a));}
fn product(a:vec2f,b:vec2f)->vec2f{return vec2f(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
// Every wave keeps its own random amplitude and phase, so a change of wind
// feeds or starves the waves that are there and never shuffles them.
fn scramble(key:u32)->u32{
    let s=key*747796405u+2891336453u;
    let v=((s>>((s>>28u)+4u))^s)*277803737u;
    return (v>>22u)^v;
}
fn chance(key:u32)->f32{return (f32(scramble(key)>>9u)+.5)/8388608.;}
fn gaussian(key:u32)->vec2f{
    return turned(TAU*chance(key^0x5bd1e995u))*sqrt(-2.*log(chance(key)));
}
// Share of the energy that runs at an angle to the wind and straight against
// that, after Donelan, Hamilton and Hui with Banner's tail: narrow at the
// peak, wide for the short waves.
fn fan(x:f32,cosine:f32)->vec2f{
    var b=2.61*pow(max(x,.56),1.3);
    if(x>.95){b=2.28*pow(x,-1.3);}
    if(x>1.6){b=pow(10.,.8393*exp(-1.134*log(x))-.4);}
    let a=acos(clamp(cosine,-1.,1.));
    let s=1./cosh(min(vec2f(20.),b*vec2f(a,.5*TAU-a)));
    return .5*b*s*s/tanh(.5*TAU*b);
}
// Peaked wind sea with the ω⁻⁴ range of open water and a steeper tail.
fn windEnergy(omega:f32)->f32{
    let peak=sea.windSea.y;
    let x=omega/peak;
    let i4=1./(x*x*x*x);
    let hump=(x-1.)/select(.09,.07,x<1.);
    return sea.windSea.x*i4*exp(-i4+sea.windSea.z*exp(-.5*hump*hump))*min(1.,3.2/x);
}
fn spectrum(p:vec2u,layer:u32)->vec4f{
    let mode=vec2f(vec2i((p+vec2u(128u))&vec2u(255u))-vec2i(128));
    let radius=length(mode);
    // Neighbouring tiles share the waves between them.
    let tile=seaTile(i32(layer));
    let above=seaTile(max(0,i32(layer)-1)).x/tile.x;
    let low=select(smoothstep(44.,80.,radius*above),1.,layer==0u);
    let high=1.-select(smoothstep(44.,80.,radius),smoothstep(84.,118.,radius),layer==3u);
    let share=low*high;
    if(radius<.5||share<=0.){return vec4f(0.);}
    let dir=vec2f(tile.y*mode.x-tile.z*mode.y,tile.z*mode.x+tile.y*mode.y)/radius;
    let k=radius*TAU/tile.x;
    let omega=sqrt(G0*k);
    // From energy per frequency and angle to the size of one wave of the sum.
    let cell=.125*share*omega/(radius*radius);
    let there=(vec2u(256u)-p)&vec2u(255u);
    let salt=(layer+1u)<<20u;
    let a=(salt|p.x|(p.y<<8u))^bitcast<u32>(sea.clock.w);
    let b=(salt|there.x|(there.y<<8u))^bitcast<u32>(sea.clock.w);
    let wind=sqrt(windEnergy(omega)*cell*fan(omega/sea.windSea.y,dot(dir,sea.wind.xy)));
    var ahead=wind.x*gaussian(a);
    var back=wind.y*gaussian(b);
    if(layer==0u&&sea.swell.z>0.){
        // Swell from far away is long, regular and comes from one quarter.
        let width=.11*sea.swell.w;
        let off=(omega-sea.swell.w)/width;
        let power=sea.swell.z*.39894228/width*exp(-.5*off*off);
        let c=dot(dir,sea.swell.xy);
        let s=1./cosh(min(20.,3.1*acos(clamp(abs(c),0.,1.))));
        let size=sqrt(power*cell*1.55)*s;
        ahead+=select(0.,size,c>0.)*gaussian(a^0x2f6e2b1u);
        back+=select(size,0.,c>0.)*gaussian(b^0x2f6e2b1u);
    }
    let phase=turned(-omega*sea.clock.x);
    ahead=product(ahead,phase);
    back=product(back,phase)*vec2f(1.,-1.);
    let h=ahead+back;
    // Water under a crest moves forward, under a trough back: crests sharpen.
    let q=sea.windSea.w*mix(1.3,1.05,smoothstep(.3,3.,k))*dir;
    return vec4f(h*(1.-q.x),q.y*vec2f(-h.y,h.x)+omega*(ahead-back));
}

var<workgroup> line:array<vec4f,256>;
fn transform(lane:u32){
    workgroupBarrier();
    for(var span=1u;span<256u;span<<=1u){
        let j=lane&(span-1u);
        let lo=2u*lane-j;
        let even=line[lo];
        let odd=line[lo+span];
        let w=turned(.5*TAU*f32(j)/f32(span));
        let t=vec4f(product(odd.xy,w),product(odd.zw,w));
        line[lo]=even+t;
        line[lo+span]=even-t;
        workgroupBarrier();
    }
}
@compute @workgroup_size(128)
fn rows(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) lane:u32){
    let to=reverseBits(lane)>>24u;
    line[to]=spectrum(vec2u(lane,group.x),group.y);
    line[to+1u]=spectrum(vec2u(lane+128u,group.x),group.y);
    transform(lane);
    let base=group.y*65536u+group.x+lane*256u;
    scratch[base]=line[lane];
    scratch[base+32768u]=line[lane+128u];
}
@compute @workgroup_size(128)
fn columns(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) lane:u32){
    let to=reverseBits(lane)>>24u;
    let base=group.y*65536u+group.x*256u+lane;
    line[to]=scratch[base];
    line[to+1u]=scratch[base+128u];
    transform(lane);
    textureStore(moved,vec2u(group.x,lane),group.y,line[lane].yzxw);
    textureStore(moved,vec2u(group.x,lane+128u),group.y,line[lane+128u].yzxw);
}

fn at(p:vec2i,layer:i32)->vec4f{return textureLoad(shifts,p&vec2i(255),layer,0);}
fn oldFoam(position:vec2f,layer:i32)->f32{
    let p=vec2i(floor(position));
    let f=fract(position);
    let a=mix(textureLoad(before,p&vec2i(255),layer,0).w,textureLoad(before,(p+vec2i(1,0))&vec2i(255),layer,0).w,f.x);
    let b=mix(textureLoad(before,(p+vec2i(0,1))&vec2i(255),layer,0).w,textureLoad(before,(p+vec2i(1))&vec2i(255),layer,0).w,f.x);
    return mix(a,b,f.y);
}
@compute @workgroup_size(8,8)
fn surface(@builtin(global_invocation_id) id:vec3u){
    let p=vec2i(id.xy);
    let layer=i32(id.z);
    let tile=seaTile(layer);
    let step=tile.x/256.;
    let u=vec2i(1,0);
    let v=vec2i(0,1);
    let here=at(p,layer);
    let gu=(8.*(at(p+u,layer).xyz-at(p-u,layer).xyz)-at(p+2*u,layer).xyz+at(p-2*u,layer).xyz)/(12.*step);
    let gv=(8.*(at(p+v,layer).xyz-at(p-v,layer).xyz)-at(p+2*v,layer).xyz+at(p-2*v,layer).xyz)/(12.*step);
    let dx=vec3f(1.,0.,0.)+tile.y*gu-tile.z*gv;
    let dy=vec3f(0.,1.,0.)+tile.z*gu+tile.y*gv;
    let strain=dx.x*dy.y-dx.y*dy.x;
    let slope=vec2f(dx.z*dy.y-dy.z*dx.y,dy.z*dx.x-dx.z*dy.x)/max(.25,strain);
    // A crest that is squeezed too far breaks. White water is made on the
    // front that is still rising and is left behind as threads and bubbles.
    let limit=sea.white[layer];
    let front=smoothstep(-.6,.5,here.w);
    let force=smoothstep(0.,.8*sea.rough[layer],limit-strain)*(.45+.55*front);
    let life=array<f32,4>(6.5,3.2,1.4,.5)[layer];
    let made=array<f32,4>(3.2,5.,8.,12.)[layer]*force;
    let lost=1./life+1.2*max(0.,strain-1.);
    let rate=made+lost;
    let seconds=select(sea.clock.y,.2,sea.clock.z>.5);
    let drift=vec2f(tile.y*sea.wind.x+tile.z*sea.wind.y,tile.y*sea.wind.y-tile.z*sea.wind.x)*(sea.wind.w*sea.clock.y/step);
    let held=select(oldFoam(vec2f(p)-drift,layer),0.,sea.clock.z>.5);
    let foam=mix(made/rate,held,exp(-seconds*rate));
    textureStore(surfaceOut,p,layer,vec4f(slope,strain,clamp(foam,0.,1.)));
}
@compute @workgroup_size(8,8)
fn mip(@builtin(global_invocation_id) id:vec3u){
    if(any(id.xy>=textureDimensions(coarser))){return;}
    let p=id.xy*2u;
    textureStore(coarser,id.xy,id.z,.25*(textureLoad(finer,p,id.z,0)+textureLoad(finer,p+vec2u(1u,0u),id.z,0)
        +textureLoad(finer,p+vec2u(0u,1u),id.z,0)+textureLoad(finer,p+vec2u(1u),id.z,0)));
}
