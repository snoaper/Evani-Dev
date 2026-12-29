// Water thrown up by a hull. 256 waterline intersections on either side of the
// player's exterior remember how far the water climbed, so wet steel, foam on
// deck and the sheet falling back are independent of the instantaneously
// visible sea level. The sheet at the bow, the spray torn from its edge and
// the mist blown out of that all start from one description of the jet.
struct Rail {
    water:vec4f,       // intersection XYZ, vertical impact
    force:vec4f,       // horizontal discharge XY, speed, active spray
    film:vec4f,        // relative waterline, wet limit, deck depth, drainage
}
struct Parcel {
    centre:vec4f,      // XYZ, age (negative while inactive)
    velocity:vec4f,    // XYZ, lifetime
    shape:vec4f,       // width, opacity, wind drag, seed (above 1: mist)
}
@group(0) @binding(14) var wakeField:texture_2d_array<f32>;
@group(0) @binding(17) var pressureSea:texture_2d<f32>;
@group(0) @binding(18) var<storage,read_write> rail:array<Rail>;
@group(0) @binding(19) var<storage,read_write> drops:array<Parcel>;
@group(0) @binding(20) var<uniform> travel:array<vec4f,3>;
@group(0) @binding(21) var<storage,read> visibleDrops:array<Parcel>;
@group(0) @binding(22) var<storage,read> breakers:array<Rail>;
@group(0) @binding(23) var<storage,read> plot:array<vec4f>;      // from 256 on: the nearest ships
@group(0) @binding(24) var<storage,read> rates:array<vec4f>;     // two per ship, the second is heave, pitch and roll rate
const G0=9.80665;

fn sprayWater(p:vec2f)->vec2f{
    let wave=waveAt(p);
    let st=(p-frame.vessel.xy)/512.+.5;
    let nearHull=textureSampleLevel(pressureSea,waveSample,st,0.).xy;
    return wave.zw+nearHull;
}
// Height and vertical speed of the sea with the waves of every ship on it.
fn seaLevel(p:vec2f)->vec2f{
    var sea=waveAt(p).zw;
    let st=(p-frame.vessel.xy)/512.;
    let own=max(abs(st.x),abs(st.y));
    if(own<.49){sea+=textureSampleLevel(pressureSea,waveSample,st+.5,0.).xy;}
    let uv=(p-frame.wash.xy)/frame.wash.z;
    if(max(abs(uv.x),abs(uv.y))<.49){sea.x+=textureSampleLevel(wakeField,waveSample,uv+.5,0,0.).x;}
    return sea;
}
fn sectionWidth(x:f32,z:f32)->f32{
    let outWidth=frame.hull.y*.72;
    return max(0.,outWidth-contact(vec3f(x,outWidth,z)).x);
}
@compute @workgroup_size(64)
fn sampleRail(@builtin(global_invocation_id) id:vec3u){
    let n=id.x;
    let old=rail[n];
    let dt=max(.001,travel[0].z);
    let reset=travel[0].w>.5;
    let beam=frame.hull.y;
    let L=frame.hull.x;
    let u=(f32(n%256u)+.5)/256.-.5;
    let x=u*L;
    let signSide=select(-1.,1.,n>=256u);
    let rot=keelFrame();
    if(rot[2].z<.22){
        rail[n]=Rail(vec4f(0.),vec4f(0.),vec4f(-32.,-32.,0.,-32.));
        return;
    }
    let centre=bodyCentre();
    let out=rot[1].xy*signSide;
    let axis=rot[0].xy;
    let longitudinal=centre+rot[0]*x;
    let side=rot[1]*signSide;
    let shipSpeed=travel[1].z;
    var width=sectionWidth(x,0.);
    var z=0.;
    let deck=contact(vec3f(x,0.,0.)).y;
    var water=vec2f(0.);
    var column=longitudinal.xy+out*width;
    for(var k=0;k<3;k++){
        water=sprayWater(column);
        z=(water.x-longitudinal.z-side.z*width)/max(.26,rot[2].z);
        width=sectionWidth(x,z);
        column=longitudinal.xy+out*width+rot[2].xy*z;
    }
    let entry=sign(shipSpeed);
    let bow=smoothstep(.19,.482,u*entry);
    let dx=max(.35,L*.008);
    let slope=(sectionWidth(x-dx,z)-sectionWidth(x+dx,z))/(2.*dx);
    let cover=smoothstep(.045,.67,width)*(1.-smoothstep(.2,2.4,z-deck));
    let wet=cover*(1.-smoothstep(6.5,13.,frame.diving.x))*(1.-fleet[0].damage.z);
    let running=abs(shipSpeed);
    let drift=-(travel[1].y+x*travel[1].x)*signSide;
    let vNormal=max(0.,shipSpeed*slope+drift)*inverseSqrt(1.+slope*slope);
    let relative=select((z-old.film.x)/dt,water.y,reset);
    let slam=max(0.,min(8.,relative))*(.46+.54*bow);
    let impact=clamp(.65+.37*water.y+.44*slam+.26*waterGrain(column*.53),.38,1.43);
    let boatExchange=(abs(frame.trimFlow.z)*11.+abs(frame.trimFlow.x))*exp(-abs(z-deck)*.94);
    let punch=(.5*vNormal+slam*1.33+bow*running*.124+abs(drift)*.15+1.6*boatExchange)*wet;
    let immediate=(.22+.78*bow)*smoothstep(.8,3.48,punch)*min(1.03,impact);
    let lingering=select(old.force.w*exp(-6.*dt),0.,reset);
    let burst=max(lingering*wet,immediate);
    let spraySpeed=max(0.,min(11.6,(punch*.86+bow*running*.13)*(.69+.32*impact)));
    let over=max(0.,z-deck);
    let wetMark=min(deck+.22,z+min(4.5,burst*spraySpeed*spraySpeed*.032));
    let stained=select(max(wetMark,old.film.y-.078*dt),wetMark,reset);
    let green=select(max(over,min(2.3,old.film.z)*exp(-1.22*dt)),over,reset);
    let run=select(max(wetMark,old.film.w-dt*(1.12+.31*max(0.,old.film.w-z))),wetMark,reset);
    // Keep a little forward momentum in ejected water. Relative to the
    // ship a sheet falls behind as it travels outboard.
    let flow=out*(.64*spraySpeed+.079*running)+axis*(.33*shipSpeed);
    rail[n]=Rail(vec4f(column,water.x,slam),vec4f(flow,spraySpeed,burst),vec4f(z,stained,green,run));
}

// The jet that leaves the plating at one place along the bow. It feeds on the
// pressure of the bow wave and on the bow coming down into a sea.
struct Jet{
    foot:vec3f,     // where it leaves
    push:vec3f,     // velocity over the ground
    slide:vec2f,    // horizontal velocity past the ship
    hang:f32,       // seconds until it falls back
    body:f32,       // how solid the sheet is
    place:vec2f     // where it belongs in the moving water
}
// The sea never feeds the jet evenly: it surges as each lump of water arrives.
fn moving(aft:f32,U:f32,born:f32,side:f32,ship:u32)->vec2f{
    return vec2f(aft-.76*U*born,3.4*born+37.*side+91.*f32(ship));
}
fn surge(q:vec2f)->f32{
    let slow=textureSampleLevel(seaNoise,waveSample,q/33.,2.).r;
    let quick=textureSampleLevel(seaNoise,waveSample,q.yx/9.7,1.).r;
    return clamp(1.+2.3*(slow-.5)+1.3*(quick-.5),.3,1.7);
}
fn throwWater(ship:u32,side:f32,s:f32,t:f32,touch:vec4f)->Jet{
    let hull=fleet[ship];
    let ends=hullLines[8u*ship];
    let U=max(0.,hull.damage.y);
    let L=ends.x-ends.y;
    let wave=bowWave(U,hull.shape.w,ends.z);
    let aft=min(.42*L,4.*wave.y+5.)*pow(s,1.4);
    let x=ends.x-aft;
    let ahead=hull.axis.xy;
    let out=vec2f(ahead.y,-ahead.x)*side;
    var foot=vec3f(hull.location.xy+ahead*x+out*(halfBreadth(ship,x)-.1),0.);
    let sea=seaLevel(foot.xy);
    foot.z=sea.x;
    var plunge=sea.y-rates[2u*ship+1u].x-rates[2u*ship+1u].y*x;
    // The observer's hull knows exactly where the water touches her.
    if(ship==0u&&touch.w>-90.){foot=vec3f(touch.xy-out*.1,touch.z);plunge=touch.w;}
    let slope=max(0.,halfBreadth(ship,x-1.5)-halfBreadth(ship,x+1.5))/3.;
    let build=.4+.6*smoothstep(0.,.65,aft/max(1.,wave.y));
    let head=.34*wave.x*build*exp(-max(0.,aft-.8*wave.y)/(1.2*wave.y+1.));
    let smash=1.75*clamp(plunge-.9,0.,6.5)*exp(-aft/(.13*L+3.))*smoothstep(3.,9.,U);
    let mean=min(14.,sqrt(2.*G0*head+smash*smash));
    let q=moving(aft,U,frame.theatre.w-t*2.08*mean/G0,side,ship);
    let up=mean*surge(q);
    let afloat=(1.-smoothstep(.0,.3,hull.damage.z))*exp(-.9*hull.location.w)*select(0.,1.,hull.damage.w<1.5);
    let away=out*(.8*U*slope+.34*up+.3);
    let push=vec3f(ahead*(.24*U)+away,up);
    return Jet(foot,push,push.xy-ahead*U,2.08*up/G0,smoothstep(1.,3.3,mean)*afloat,q);
}
fn arc(jet:Jet,t:f32)->vec3f{
    let age=t*jet.hang;
    let wind=frame.wind.xy*min(28.,frame.view.w)-jet.push.xy;
    let xy=jet.foot.xy+jet.slide*age+wind*(.09*age*age);
    let sea=seaLevel(xy).x;
    return vec3f(xy,mix(jet.foot.z,sea,t)+age*(jet.push.z-.5*G0*age)+.05*(1.-t));
}
// Places along the bow, as the 512 stations count them.
fn station(ship:u32,side:f32,s:f32)->f32{
    let ends=hullLines[8u*ship];
    let wave=bowWave(max(0.,fleet[ship].damage.y),fleet[ship].shape.w,ends.z);
    let x=ends.x-min(.42*(ends.x-ends.y),4.*wave.y+5.)*pow(s,1.4);
    return clamp((x/frame.hull.x+.5)*256.-.5,0.,254.999)+select(0.,256.,side>0.);
}

fn rnd(n:u32)->f32{
    var a=n;
    a=(a^(a>>16u))*0x7feb352du;
    a=(a^(a>>15u))*0x846ca68bu;
    return f32((a^(a>>16u))&0x00ffffffu)*(1./16777216.);
}
const OWN=13312u;
@compute @workgroup_size(128)
fn flyDrops(@builtin(global_invocation_id) id:vec3u){
    let index=id.x;
    let dt=travel[0].z;
    let state=drops[index];
    let reset=travel[0].w>.5;
    if(!reset&&state.centre.w>=0.&&state.centre.w+dt<state.velocity.w){
        // Fine spray hangs in the air and goes where the wind goes.
        let mist=state.shape.w>=1.;
        let wind=vec3f(frame.wind.xy*frame.view.w*.86,0.);
        let drag=1.-exp(-dt*state.shape.z);
        let speed=mix(state.velocity.xyz,wind,drag)-vec3f(0.,0.,G0*dt*select(1.,.34,mist));
        let pos=state.centre.xyz+(speed+state.velocity.xyz)*(.5*dt);
        let age=state.centre.w+dt;
        let h=seaLevel(pos.xy).x;
        if(pos.z>h-.07){
            drops[index].centre=vec4f(pos,age);
            drops[index].velocity=vec4f(speed,state.velocity.w);
            return;
        }
        if(speed.z<-.4){
            drops[index].centre=vec4f(pos.xy,h,-2.);
            drops[index].velocity=vec4f(speed,state.velocity.w);
            return;
        }
    }
    drops[index].centre.w=-1.;
    if(frame.diving.x>12.||frame.optics.z>.47){return;}
    let seq=index*3167u+u32(fract(frame.air.x*.0001)*1600000.)*72941u;
    if(rnd(seq+17u)>min(1.,dt*7.)){return;}
    let a=rnd(seq+223u);let b=rnd(seq+909u);let c=rnd(seq+28363u);let d=rnd(seq+37u);let e=rnd(seq+5501u);
    let side=select(-1.,1.,(index&1u)==1u);
    let own=index<OWN;
    let kind=(index>>1u)%16u;
    if(own&&kind==15u){
        // Water runs back down a bow that has lifted out of a sea, and pours
        // over the side from a deck that has shipped one.
        let at=u32(254.-e*118.)+select(0u,256u,side>0.);
        let r=rail[at];
        let fall=r.film.y-r.film.x;
        let shipped=smoothstep(.06,.5,r.film.z);
        let wet=max(smoothstep(.7,2.6,fall)*smoothstep(0.,1.,r.film.w-r.film.x),shipped);
        if(b>wet){return;}
        let out=vec2f(frame.vessel.w,-frame.vessel.z)*side;
        let up=mix(fall*c,fall+.3,shipped);
        let vel=vec3f(frame.vessel.zw*travel[1].z*.8+out*(.5+1.6*shipped*d+.4*d),-.6-1.4*c);
        drops[index]=Parcel(vec4f(r.water.xyz+vec3f(out*(.2+.22*up),up),0.),vec4f(vel,.5+.4*up),
            vec4f(.04+.11*d*d,.55+.25*shipped,.35,.999*fract(d*7.+c)));
        return;
    }
    var ship=0u;
    if(!own){
        let near=plot[256u+(1u+index%7u)/4u][(1u+index%7u)%4u];
        if(near<.5){return;}
        ship=u32(near);
    }
    let s=pow(a,.8);
    var touch=vec4f(0.,0.,0.,-99.);
    if(own){
        let at=station(0u,side,s);
        let r=rail[u32(at)];
        touch=vec4f(r.water.xyz,r.water.w);
    }
    let mist=kind<5u;
    let bead=kind>9u;
    let t=select(.15+.75*c,.35+.6*c,mist);
    let jet=throwWater(ship,side,s,t,touch);
    if(b>jet.body*jet.body||jet.hang<.12){return;}
    let up=jet.push.z;
    let rough=(vec3f(d,e,fract(d*17.+e*5.))-.5)*(.5+.42*up);
    var speed=vec3f(jet.push.xy,up-G0*t*jet.hang)+rough*vec3f(1.,1.,1.2);
    speed=vec3f(speed.xy,speed.z+.25*up*d);
    let grow=clamp(.35+.13*up,.4,1.9);
    let size=select(select(.07+.24*d*d*d,.025+.04*d,bead)*min(1.15,grow),(.45+.8*d)*grow,mist);
    let opacity=select(select(.62,.8,bead),.05+.011*up,mist)*(.55+.45*jet.body);
    let drag=select(.22+.5*e,1.1+1.7*e,mist);
    let life=select(jet.hang*(1.35-t)+.35,1.1+1.9*d,mist);
    drops[index]=Parcel(vec4f(arc(jet,t),0.),vec4f(speed,life),vec4f(size,opacity,drag,select(.999*e,1.+e,mist)));
}

// Light on white water: the whole sky, the Sun on the side it faces and what
// leaks through from behind.
fn whiteWater(n:vec3f,view:vec3f,xy:vec2f)->vec3f{
    let sun=sunLight()*cloudShadow(xy);
    let ahead=max(0.,dot(-view,frame.sun.xyz));
    return skyAmbient()*vec3f(1.05,.99,.92)*(.56+.36*n.z+1.6*frame.air.y)+sun*(.17+.5*max(0.,dot(n,frame.sun.xyz))+.38*ahead*ahead*ahead);
}
fn throughAir(color:vec3f,view:vec3f,range:f32)->vec3f{
    return mix(color,horizon(-view),1.-exp(-range*min(1.2,frame.drift.z)*.000325));
}

struct SprayVertex{
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) value:vec4f,     // opacity, seed, share of its life, metres across
    @location(2) world:vec3f
}
@vertex fn sprayVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->SprayVertex{
    let parcel=visibleDrops[index];
    let age=parcel.centre.w;
    if(age<0.){return SprayVertex(vec4f(3.,3.,1.,1.),vec2f(0.),vec4f(0.),vec3f(0.));}
    let quad=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.));
    let uv=quad[n];
    let phase=clamp(age/max(.01,parcel.velocity.w),0.,1.);
    let mist=parcel.shape.w>=1.;
    let size=parcel.shape.x*select(1.+.5*phase,.7+2.3*sqrt(phase),mist);
    let pos=parcel.centre.xyz;
    let depth=dot(pos-frame.camera.xyz,frame.forward.xyz);
    let pixelSize=max(0.,2.*depth*frame.forward.w/frame.view.y);
    let width=max(.6*pixelSize,size);
    // Clots lie along their path as the eye sees it. Mist turns at random.
    let relative=parcel.velocity.xyz-vec3f(frame.vessel.zw*frame.diving.y,0.);
    var along=vec2f(dot(relative,frame.right.xyz),dot(relative,frame.up.xyz));
    let pace=length(along);
    if(mist||pace<.1){let turn=parcel.shape.w*61.;along=vec2f(cos(turn),sin(turn));}else{along/=pace;}
    let long=select(1.+min(.5,.05*pace),1.,mist);
    let q=vec2f(uv.x*long,uv.y);
    let plane=vec2f(q.x*along.x-q.y*along.y,q.x*along.y+q.y*along.x)*width;
    let v=pos+frame.right.xyz*plane.x+frame.up.xyz*plane.y;
    let fade=select(1.-smoothstep(.55,1.,phase),smoothstep(0.,.12,phase)*(1.-phase)*(1.-phase)*1.5,mist);
    let alpha=parcel.shape.y*fade*clamp(size/max(.001,width),0.,1.)*smoothstep(.6,3.,depth);
    return SprayVertex(projectOcean(v),uv,vec4f(alpha,parcel.shape.w,phase,2.*width),v);
}
@fragment fn sprayPS(i:SprayVertex)->@location(0) vec4f{
    let radius=dot(i.uv,i.uv);
    if(radius>=1.){discard;}
    let mist=i.value.y>=1.;
    let seed=vec2f(i.value.y*7.31,i.value.y*3.77);
    let grain=textureSample(seaNoise,waveSample,i.uv*select(.07,.17,mist)+seed);
    let soft=(1.-radius)*(1.-radius);
    let clot=laceMask(clamp(soft*(1.-.7*i.value.z),0.,1.),.5*grain.g+.5*grain.b,.12);
    let puff=soft*smoothstep(.18,.8,grain.r);
    let opacity=clamp(select(clot,puff,mist)*i.value.x,0.,.9);
    let to=frame.camera.xyz-i.world;
    let range=length(to);
    let view=to/range;
    let n=normalize(vec3f(frame.up.xy*i.uv.y+frame.right.xy*i.uv.x,.8+.5*i.uv.y));
    let light=throughAir(whiteWater(n,view,i.world.xy),view,range);
    return vec4f(lunarSpray(light)*opacity,opacity);
}
fn lunarSpray(rgb:vec3f)->vec3f{
    let energy=dot(rgb,vec3f(.21,.72,.07));
    return mix(rgb,mix(rgb,vec3f(energy),.925)*vec3f(.81,.95,1.05),frame.daylight.w);
}
// A returning parcel entrains air where it lands, in the same moving
// water domain that advects the disturbed surface the following frame.
struct Plop{
   @builtin(position) p:vec4f,
   @location(0) uv:vec2f,
   @location(1) force:f32
}
@vertex fn splashVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->Plop{
   let drop=visibleDrops[index];
   if(drop.centre.w> -1.5||drop.shape.w>=1.){return Plop(vec4f(3.,3.,1.,1.),vec2f(0.),0.);}
   let uv=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.))[n];
   let v=clamp(-drop.velocity.z,.1,9.);
   let rel=drop.centre.xy-frame.vessel.xy+uv*(1.3+.12*v);
   return Plop(vec4f(rel*vec2f(1.,-1.)/256.,.5,1.),uv,.014*v*drop.shape.y);
}
@fragment fn splashPS(i:Plop)->@location(0) vec4f{
   let force=i.force*exp(-dot(i.uv,i.uv)*2.7);
   return vec4f(0.,0.,force,force*.59);
}

// The sheet itself, for the observer's ship and for each ship near her: arcs
// of water that leave the plating, lean outward, fall behind as the ship runs
// on, and tear into threads before they land.
override ALONG:u32=88u;
override ACROSS:u32=10u;
struct Sheet{
    @builtin(position) clip:vec4f,
    @location(0) flow:vec4f,     // place in the moving water, share of the flight, solidity
    @location(1) normal:vec3f,
    @location(2) world:vec3f,
    @location(3) up:f32
}
@vertex fn sheetVS(@builtin(vertex_index) n:u32,@builtin(instance_index) slot:u32)->Sheet{
    let near=plot[256u+slot/4u][slot%4u];
    let gone=Sheet(vec4f(3.,3.,0.,1.),vec4f(0.),vec3f(0.,0.,1.),vec3f(0.),0.);
    if(near<0.){return gone;}
    let ship=u32(near);
    let hull=fleet[ship];
    if(distance(hull.location.xy,frame.camera.xy)>2600.){return gone;}
    let quad=array<vec2u,6>(vec2u(0,0),vec2u(1,0),vec2u(1,1),vec2u(0,0),vec2u(1,1),vec2u(0,1))[n%6u];
    let cell=n/6u;
    let half=ALONG*ACROSS;
    let side=select(-1.,1.,cell>=half);
    let s=f32((cell%half)%ALONG+quad.x)/f32(ALONG);
    let t=f32((cell%half)/ALONG+quad.y)/f32(ACROSS);
    var touch=vec4f(0.,0.,0.,-99.);
    if(ship==0u){
        let at=station(0u,side,s);
        let a=breakers[u32(at)];let b=breakers[u32(at)+1u];
        touch=mix(a.water,b.water,fract(at));
    }
    let jet=throwWater(ship,side,s,t,touch);
    if(jet.body<.01){return gone;}
    let p=arc(jet,t);
    let age=t*jet.hang;
    let ahead=vec3f(hull.axis.xy,0.);
    let outward=vec2f(hull.axis.y,-hull.axis.x)*side;
    var normal=cross(vec3f(jet.slide,jet.push.z-G0*age),ahead);
    normal=normalize(normal+vec3f(outward*.001,.0001));
    if(dot(normal.xy,outward)+.2*normal.z<0.){normal=-normal;}
    return Sheet(projectOcean(p-vec3f(0.,0.,curvature(p.xy))),vec4f(jet.place,t,jet.body),normal,p,jet.push.z);
}
@fragment fn sheetPS(i:Sheet)->@location(0) vec4f{
    let t=i.flow.z;
    let wide=textureSample(seaNoise,waveSample,i.flow.xy/19.);
    let mid=textureSample(seaNoise,waveSample,i.flow.yx/6.1+.13*wide.r);
    let fine=textureSample(seaNoise,waveSample,i.flow.xy/1.9+.21*mid.r);
    let pattern=.5+((wide.g-.5)*.75+(mid.g-.5)+(fine.b-.5)*.8)/1.49;
    let fed=i.flow.w*(.62+.75*wide.r);
    let cover=clamp(fed*(1.22-1.06*t),0.,1.);
    let mask=laceMask(cover,pattern,.12+.08*(1.-t));
    let to=frame.camera.xyz-i.world;
    let range=length(to);
    let view=to/range;
    var n=normalize(i.normal);
    // Lumps and threads stand out from the sheet and catch the light.
    let ex=dpdx(i.world);let ey=dpdy(i.world);
    let lump=(.5*wide.r+.26*mid.g+.13*fine.b)*(1.-smoothstep(.1,.6,length(ex)));
    let rx=cross(ey,n);let ry=cross(n,ex);
    let det=dot(ex,rx);
    n=normalize(n-sign(det)*(rx*dpdx(lump)+ry*dpdy(lump))/max(1e-6,abs(det)));
    // Where it is still whole the sheet is glassy and green; it turns white
    // as it takes up air.
    let air=clamp(.35+1.1*t+.12*i.up+.5*(pattern-.5),0.,1.);
    let white=whiteWater(n,view,i.world.xy)*(.42+.62*pattern);
    let glass=(skyAmbient()+.4*sunLight()*cloudShadow(i.world.xy))*vec3f(.16,.42,.43);
    let color=throughAir(mix(glass,white,air),view,range);
    let alpha=mask*mix(.62,.95,air)*(1.-smoothstep(.86,1.,t))*smoothstep(0.,.05,t+.02);
    return vec4f(lunarSpray(color)*alpha,alpha);
}
