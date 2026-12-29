// Wakes in two layers around the observer. The near one remembers foam and
// bubbles texel by texel. The far one, four times as wide, is redrawn from
// the track of every ship, so a wake is still there minutes and miles later
// and shows each turn she made.
// R height, G foam, B bubbles, A shade under a hull.
override FAR:bool=false;
const POINTS=96u;
const G0=9.80665;
@group(0) @binding(15) var oldWake:texture_2d<f32>;
@group(0) @binding(16) var<uniform> prevAnchor:vec4f;
@group(0) @binding(18) var<storage,read> tracks:array<vec4f>;
@group(0) @binding(19) var<storage,read> plot:array<vec4f>;
@group(0) @binding(20) var bowField:texture_2d<f32>;

fn sheet(xy:vec2f)->vec4f{
    let span=frame.wash.z*select(1.,4.,FAR);
    return vec4f((xy-frame.wash.xy)*vec2f(2.,-2.)/span,0.,1.);
}
struct Fix{stern:vec2f,ahead:vec2f,age:f32,speed:f32,share:f32,run:f32}
// Position j steps back along a track. Step 0 is where the ship is now.
fn fixAt(ship:u32,j:u32)->Fix{
    let log=plot[2u*ship];
    if(j==0u){
        let hull=fleet[ship];
        let way=select(1.,-1.,hull.damage.y<0.);
        let last=tracks[2u*(ship*POINTS+u32(log.x))];
        let stern=hull.location.xy-hull.axis.xy*(.47*hull.shape.x*way);
        let data=tracks[2u*(ship*POINTS+u32(log.x))+1u];
        return Fix(stern,hull.axis.xy*way,0.,abs(hull.damage.y),data.z,data.w+distance(stern,last.xy));
    }
    let k=min(j-1u,u32(log.y)-1u);
    let slot=2u*(ship*POINTS+(u32(log.x)+POINTS-k)%POINTS);
    let data=tracks[slot+1u];
    return Fix(tracks[slot].xy,tracks[slot].zw,log.z-data.x,data.y,data.z,data.w);
}

@vertex fn historyVS(@builtin(vertex_index) n:u32)->@builtin(position) vec4f{
    return vec4f(vec2f(f32((n<<1u)&2u),f32(n&2u))*2.-1.,0.,1.);
}
@fragment fn historyPS(@builtin(position) pixel:vec4f)->@location(0) vec4f{
    let size=vec2f(textureDimensions(oldWake));
    let ij=vec2i(pixel.xy)+vec2i(round((frame.wash.xy-prevAnchor.xy)/frame.wash.w));
    var kept=vec2f(0.);
    if(frame.view.z<.5&&all(ij>=vec2i(1))&&all(ij<vec2i(size)-1)){
        let dt=min(2.,frame.optics.z);
        let drift=frame.flow.xy+frame.wind.xy*(.012*frame.view.w);
        let uv=(vec2f(ij)+.5-drift*(dt/frame.wash.w))/size;
        let step=vec2f(1.,0.)/size.x;
        let around=textureSampleLevel(oldWake,waveSample,uv+step,0.).yz+textureSampleLevel(oldWake,waveSample,uv-step,0.).yz
            +textureSampleLevel(oldWake,waveSample,uv+step.yx,0.).yz+textureSampleLevel(oldWake,waveSample,uv-step.yx,0.).yz;
        kept=mix(textureSampleLevel(oldWake,waveSample,uv,0.).yz,.25*around,clamp(dt*vec2f(.08,.15),vec2f(0.),vec2f(.6)));
        kept=min(kept,vec2f(1.08,1.4));
        // Dense foam collapses in seconds. Its last threads and the small
        // bubbles under it take minutes.
        kept*=exp(-dt*(vec2f(.015,.008)+.0006*frame.view.w*vec2f(1.6,1.)+vec2f(.12,.004)*kept));
    }
    // The observer's hull has a finer field of its own. Take over its foam.
    let at=((pixel.xy/size-.5)*frame.wash.z+frame.wash.xy-frame.vessel.xy)/512.;
    if(max(abs(at.x),abs(at.y))<.45){
        kept=max(kept,textureSampleLevel(bowField,waveSample,at+.5,0.).zw*vec2f(.92,.85));
    }
    return vec4f(0.,kept,0.);
}

struct Patch{
    @builtin(position) clip:vec4f,
    @location(0) local:vec2f,
    @location(1) @interpolate(flat) index:u32
}
@vertex fn washVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->Patch{
    let hull=fleet[index];
    let uv=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.))[n];
    let L=hull.shape.x;
    let B=hull.shape.y;
    let local=vec2f(uv.x*(.54*L+.75*B+16.),uv.y*(.62*B+11.));
    let axis=hull.axis.xy;
    var clip=sheet(hull.location.xy+axis*local.x+vec2f(-axis.y,axis.x)*local.y);
    if(hull.damage.w>1.5||hull.location.w>17.||hull.damage.z>.5||
       (abs(hull.damage.y)<.22&&(index>0u||abs(frame.propulsion.y)<10.))){clip=vec4f(3.,3.,0.,1.);}
    return Patch(clip,local,index);
}
// Waterline of a generic ship: fine forward, fuller aft.
fn waterline(u:f32)->f32{
    let fore=clamp((u-.03)/.47,0.,1.);
    let aft=clamp((-u-.18)/.32,0.,1.);
    return .5*(1.-pow(fore,1.75))*(1.-.62*pow(aft,2.4));
}
@fragment fn washPS(v:Patch)->@location(0) vec4f{
    let boat=fleet[v.index];
    let L=max(1.,boat.shape.x);
    let B=max(.35,boat.shape.y);
    let dt=min(2.,frame.optics.z);
    let own=v.index==0u;
    let speed=abs(boat.damage.y);
    let form=plot[2u*v.index+1u];
    let x=v.local.x*select(1.,-1.,boat.damage.y<0.);
    let y=abs(v.local.y);
    let submarine=boat.damage.w==1.;
    let awash=exp(-boat.location.w*.42)*(1.-boat.damage.z);
    var lift=0.;
    var foam=0.;
    // The observer's hull has a wave solve of its own. The others get the
    // same bow wave, wash along the plating and closing water at the stern.
    if(!own){
        let aft=.5*L-x;
        let bow=bowWave(speed,boat.shape.w,form.y);
        let rel=y-B*waterline(x/L);
        let along=smoothstep(-3.,1.,aft);
        let lane=1.6+1.7*bow.x*smoothstep(0.,1.6*bow.y+1.,aft);
        let crest=along*exp(-max(0.,aft-bow.y)/(3.+1.8*bow.y));
        lift=bow.x*.85*crest*exp(-max(0.,rel)/(2.+bow.x))*smoothstep(-6.,0.,rel);
        foam=4.4*smoothstep(.3,2.4,bow.x)*crest*(1.-smoothstep(.5*lane,1.2*lane,rel))*smoothstep(-2.5,0.,rel);
        foam+=(.05+.034*speed)*smoothstep(1.5,6.,speed)*along*smoothstep(-.53*L,-.45*L,x)*exp(-max(0.,rel)/(1.1+.016*max(0.,aft)))*smoothstep(-3.,-.5,rel);
        foam*=(.45+1.1*textureSampleLevel(seaNoise,waveSample,(fleet[v.index].location.xy+v.local)/47.,2.).r)*awash;
        foam=1.-exp(-foam*dt);
    }
    // Each screw throws a jet of air and water aft. Uneven loading and boils
    // along the way leave streaks that follow the track.
    let turning=select(sign(boat.damage.y),sign(frame.propulsion.y),own);
    let jet=turning*(-v.local.x-.445*L);
    let shafts=select(2u,u32(clamp(frame.propulsion.x,1.,4.)),own);
    let spread=max(1.6,.17*B+.075*max(0.,jet));
    var ridges=0.;
    for(var n=0u;n<shafts;n++){
        let health=select(1.,f32((u32(frame.propulsion.w)>>(6u*n))&63u)/63.,own);
        let off=select((f32(n)-.5*f32(shafts-1u))*.53*B/f32(shafts),-screwMount(n).y,own);
        let revs=select(1.,smoothstep(2.,40.,abs(frame.driveRPM[n])),own);
        ridges=max(ridges,revs*health*exp(-pow(abs(v.local.y-off)/spread,2.)));
    }
    let reach=.65*B+9.;
    let pace=select(speed,max(speed,min(7.,abs(frame.propulsion.y)*.027)),own);
    let screwDepth=-boat.location.z+.435*L*boat.axis.z+.552*boat.shape.w;
    let share=select(awash,exp(-max(0.,screwDepth-1.6)*.58)*smoothstep(-1.4,1.51,screwDepth),submarine);
    let clock=frame.theatre.w+17.3*f32(v.index);
    let streak=textureSampleLevel(seaNoise,waveSample,vec2f(clock*.045,v.local.y/118.+.31*f32(v.index)),1.6).a;
    let boils=textureSampleLevel(seaNoise,waveSample,vec2f(clock*.19,v.local.y/71.+.17*f32(v.index)),2.).r;
    let dose=smoothstep(1.2,11.,pace)*(.34+.95*streak)*(.45+1.1*boils);
    let rate=dt*pace/reach*smoothstep(-5.,1.,jet)*(1.-smoothstep(.7*reach,reach,jet))*ridges*share;
    let shadow=exp(-max(0.,y-.41*B)*.31)*(1.-smoothstep(.38*L,.52*L,abs(x)));
    return vec4f(lift*awash,foam+1.5*dose*rate,.45*foam+1.9*dose*rate,shadow*exp(-boat.location.w*.35));
}

// Kelvin's ship waves for any track. A packet that left the bow at an angle t
// to the course travels with half its phase speed, so after a while it lies at
// U*age/2*cos(t) from where it began. The fold of this sheet, at 35.3 degrees,
// is the 19.5 degree arm of the wake, and it bends with the ship.
struct Arms{
    @builtin(position) clip:vec4f,
    @location(0) packet:vec4f,      // age, cos t, ship speed, share at the surface
    @location(1) place:vec3f,       // distance aft of the bow, offset from the observer
    @location(2) @interpolate(flat) hull:vec4f    // length, draught, entry, own ship
}
const COLUMNS=12u;
@vertex fn armsVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->Arms{
    let ship=u32(plot[256u+index/4u][index%4u]);
    let corner=array<vec2u,6>(vec2u(0,0),vec2u(1,0),vec2u(1,1),vec2u(0,0),vec2u(1,1),vec2u(0,1))[n%6u];
    let quad=n/6u;
    let side=select(-1.,1.,(quad&1u)==1u);
    let cell=quad>>1u;
    let column=cell%COLUMNS+corner.x;
    let row=(cell/COLUMNS+corner.y)*select(1u,4u,FAR);
    let theta=select(.6155+f32(column-min(column,5u))*.1083,f32(column)*.1231,column<=5u);
    let fix=fixAt(ship,row);
    let hull=fleet[ship];
    let form=plot[2u*ship+1u];
    let c=cos(theta);
    let left=vec2f(-fix.ahead.y,fix.ahead.x)*side;
    let bow=fix.stern+fix.ahead*(.96*hull.shape.x);
    let xy=bow+.5*fix.speed*fix.age*c*(fix.ahead*c+left*sin(theta));
    var clip=sheet(xy);
    if(row>u32(plot[2u*ship].y)){clip=vec4f(3.,3.,0.,1.);}
    let aft=fix.speed*fix.age*(1.-.5*c*c);
    return Arms(clip,vec4f(fix.age,c,fix.speed,fix.share),vec3f(aft,xy-frame.vessel.xy),
        vec4f(hull.shape.x,form.x,form.y,select(0.,1.,ship==0u)));
}
@fragment fn armsPS(i:Arms)->@location(0) vec4f{
    let c=clamp(i.packet.y,.15,1.);
    let speed=max(1.,i.packet.z);
    let age=max(.4,i.packet.x);
    let k=G0/(speed*speed*c*c);
    let texel=frame.wash.w*select(1.,4.,FAR);
    let L=i.hull.x;
    let D=max(.5,i.hull.y);
    let phase=.5*G0*age/(speed*c);
    let share=(1.-exp(-k*D))/(k*D);
    let fan=max(abs(1.5*c*c-1.),.13);
    let bow=bowWave(speed,D,i.hull.z);
    // Bow and stern each send out a wave train. They are a ship apart, so
    // they add or cancel as the speed changes.
    let behind=smoothstep(.75*L,1.15*L,i.place.x);
    let turn=select(-.785,.785,c*c>.6667);
    let sum=cos(phase+turn)-.72*behind*cos(phase+turn+k*L*c);
    let decay=inverseSqrt(1.+i.place.x/(.22*L));
    let height=bow.x*1.15*share*decay*inverseSqrt(fan)*.42*sum*i.packet.w*(1.-smoothstep(.8,1.5,k*texel));
    // The observer's own solve covers the first 200 m around her.
    let own=mix(1.,smoothstep(180.,245.,max(abs(i.place.y),abs(i.place.z))),i.hull.w);
    let breaking=smoothstep(.2,.42,k*height)*(1.-smoothstep(2.,14.,age));
    let foam=select(1.-exp(-2.2*breaking*min(2.,frame.optics.z)),0.,FAR);
    return vec4f(height,foam,.4*foam,0.)*own;
}

// The track itself: foam in two rims and streaks between them, over a cloud
// of bubbles that keeps the water smooth and pale.
struct Band{
    @builtin(position) clip:vec4f,
    @location(0) along:vec4f,       // metres run, -1 to 1 across, age, half width
    @location(1) @interpolate(flat) seed:f32,
    @location(2) dose:f32
}
@vertex fn trackVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->Band{
    let ship=index/POINTS;
    let j=index%POINTS;
    let corner=array<vec2u,6>(vec2u(0,0),vec2u(1,0),vec2u(1,1),vec2u(0,0),vec2u(1,1),vec2u(0,1))[n];
    let fix=fixAt(ship,j+corner.y);
    let hull=fleet[ship];
    let across=f32(corner.x)*2.-1.;
    let B=hull.shape.y;
    let ran=max(0.,fix.age*fix.speed);
    let wide=max(.44*B*(1.+.62*sqrt(ran/max(20.,hull.shape.x))),frame.wash.w*select(1.2,4.6,FAR));
    let drift=(frame.flow.xy+frame.wind.xy*(.012*frame.view.w))*fix.age;
    let xy=fix.stern+drift+vec2f(-fix.ahead.y,fix.ahead.x)*across*wide;
    var clip=sheet(xy);
    if(j>=u32(plot[2u*ship].y)){clip=vec4f(3.,3.,0.,1.);}
    let dose=fix.share*smoothstep(1.2,11.,fix.speed)*min(1.,.8*B/wide);
    return Band(clip,vec4f(fix.run,across,fix.age,wide),.317*f32(ship),dose);
}
@fragment fn trackPS(i:Band)->@location(0) vec4f{
    let n=abs(i.along.y);
    let loss=.015+.001*frame.view.w;
    let start=max(.02,1.05*i.dose);
    let left=loss/((loss/start+.12)*exp(loss*i.along.z)-.12);
    let y=i.along.y*i.along.w;
    let streak=textureSampleLevel(seaNoise,waveSample,vec2f(i.along.x/510.,y/118.+i.seed),select(1.6,3.2,FAR)).a;
    let patches=textureSampleLevel(seaNoise,waveSample,vec2f(i.along.x/190.,y/140.+i.seed),2.).r;
    let inside=1.-smoothstep(.58,1.,n);
    let rim=exp(-pow((n-.72)/.2,2.));
    let foam=left*(inside*(.2+1.1*streak)+rim*(.5+1.3*streak))*(.4+1.2*patches);
    let bubbles=1.25*i.dose*exp(-i.along.z*(.0085+.0006*frame.view.w))*inside*(.65+.7*streak);
    return vec4f(0.,min(1.,foam),bubbles,0.);
}

// A visible splash generates both a travelling gravity wave and a falling
// water footprint. Render into the same field used for shading, reflected
// slopes, the view from below and lingering surface bubbles.
@group(0) @binding(17) var<storage,read> strikes:array<vec4f>;
@vertex fn reboundVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->Patch{
    let q=strikes[index];
    let full=array<vec2f,6>(vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.));
    let local=full[n]*(22.+q.z*12.+q.w*8.);
    return Patch(sheet(q.xy+local),local,index);
}
@fragment fn reboundPS(i:Patch)->@location(0) vec4f{
    let q=strikes[i.index];
    let strength=q.z;
    let t=max(.0,q.w);
    let loosen=1.-smoothstep(8.7,12.97,t);
    let grain=textureSampleLevel(seaNoise,waveSample,i.local/18.4+frame.air.x*.018,1.).r;
    let radius=length(i.local)+grain;
    let swell=mix(3.2,6.6,smoothstep(.0,1.52,strength));
    let d=radius-(swell*t+.52*strength);
    let lip=cos(d*(1.12-.49*strength))*exp(-abs(d)/max(1.2,swell*.73));
    let crest=(.74+.59*grain)*strength*exp(-t*.33)*loosen;
    let lifting=.62*crest*lip;
    let backwash=exp(-radius/max(1.6,strength*7.9))*smoothstep(.0,1.15,t)*(1.-smoothstep(1.35,6.1,t));
    let white=max(.0,lip)*crest*1.12+backwash*(.17+.83*grain)*strength;
    return vec4f(lifting,.55*white*min(.39,frame.optics.z),(.19*white+.17*backwash)*min(.41,frame.optics.z),0.);
}
