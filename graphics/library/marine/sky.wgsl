// Air, clouds and the light that comes out of them. Distances in kilometres,
// north, east and up. Clear air is worked out once in a while into a small
// map of the whole sky. Clouds are marched for the picture itself, a quarter
// of its points a frame, and more coarsely into a dome that lights the ships
// and is mirrored in the sea.
const PI=3.14159265;
const EARTH=6371.;
const TOP=90.;
struct Sky{
    sun:vec4f,      // towards the Sun, strength on film
    moon:vec4f,     // towards the Moon, strength on film
    light:vec4f,    // towards the stronger of the two, lightning
    air:vec4f,      // time, haze per km at the sea, its scale height, glow of the night sky
    drift:vec4f,    // travel of the low and of the high clouds
    cloud:vec4f,    // share of the sky, base, depth, 0 for sheets to 1 for towers
    upper:vec4f,    // ice cloud, fleece, water in the low cloud, rain
    eye:vec4f,      // where the eye is, step of the pattern or -1 for all at once
    ahead:vec4f,right:vec4f,above:vec4f,
    ahead0:vec4f,right0:vec4f,above0:vec4f,
    bolt:vec4f,
    cells:array<vec4f,4>    // squalls: north, east, radius, strength
}
struct Light{
    beam:vec4f,     // sunlight or moonlight at the sea, the strength of the film
    dome:vec4f,     // mean light of the sky, height of the clouds in metres
    rimSun:vec4f,   // horizon on the side of the light and away from it
    rimAway:vec4f,
    clear:vec4f     // mean light of the sky above the clouds
}
@group(0) @binding(0) var<uniform> sky:Sky;
@group(0) @binding(1) var volume:texture_3d<f32>;
@group(0) @binding(2) var wrap:sampler;
@group(0) @binding(3) var edge:sampler;
@group(0) @binding(4) var echoes:texture_2d<f32>;
@group(0) @binding(5) var clearSky:texture_2d<f32>;
@group(0) @binding(6) var seaNoise:texture_2d<f32>;
@group(0) @binding(7) var<storage,read_write> light:Light;
@group(0) @binding(8) var dome:texture_2d<f32>;
@group(0) @binding(9) var target2:texture_storage_2d<rgba16float,write>;
@group(0) @binding(10) var target3:texture_storage_3d<rgba8unorm,write>;
@group(0) @binding(11) var source3:texture_3d<f32>;
@group(0) @binding(12) var fresh:texture_2d<f32>;
@group(0) @binding(13) var older:texture_2d<f32>;

// ---- Noise ----
fn pcg(q:vec3u)->vec3u{
    var v=q*1664525u+1013904223u;
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    v^=v>>vec3u(16u);
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    return v;
}
fn knot(i:vec3i,period:i32,salt:u32)->vec3f{
    let w=vec3u((i+vec3i(4*period))%vec3i(period));
    return vec3f(pcg(w+vec3u(salt*131u,salt*57u,salt*211u))>>vec3u(8u))/16777216.;
}
fn grain(uv:vec3f,period:i32,salt:u32)->f32{
    let p=uv*f32(period);
    let o=vec3i(floor(p));
    let d=fract(p);
    let s=d*d*d*(d*(d*6.-15.)+10.);
    var sum=0.;
    for(var n=0;n<8;n++){
        let q=vec3i(n&1,(n>>1u)&1,n>>2u);
        let g=normalize(knot(o+q,period,salt)-.5+vec3f(1e-4));
        let w=mix(1.-s,s,vec3f(q));
        sum+=dot(g,d-vec3f(q))*w.x*w.y*w.z;
    }
    return sum;
}
fn cells(uv:vec3f,period:i32,salt:u32)->f32{
    let p=uv*f32(period);
    let o=vec3i(floor(p));
    let d=fract(p);
    var near=1.;
    for(var z=-1;z<=1;z++){for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){
        let c=vec3i(x,y,z);
        let r=knot(o+c,period,salt)+vec3f(c)-d;
        near=min(near,dot(r,r));
    }}}
    return 1.-sqrt(near);
}
// R billows with soft joints, G rounded heads, B smaller heads, A wisps.
@compute @workgroup_size(4,4,4)
fn bake(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target3);
    if(any(id>=size)){return;}
    let p=(vec3f(id)+.5)/vec3f(size);
    let soft=.5+.72*(grain(p,4,1u)+.5*grain(p,8,2u)+.25*grain(p,16,3u));
    let heads=.625*cells(p,4,4u)+.25*cells(p,8,5u)+.125*cells(p,16,6u);
    let small=.625*cells(p,11,7u)+.25*cells(p,22,8u)+.125*cells(p,44,9u);
    let wisp=.5+.72*(grain(p,5,10u)+.5*grain(p,11,11u)+.25*grain(p,23,12u)+.12*grain(p,47,13u));
    let billow=clamp((soft-(1.-heads)*.46)/(1.-.23),0.,1.);
    textureStore(target3,id,vec4f(billow,heads,small,wisp));
}
@compute @workgroup_size(4,4,4)
fn halve(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target3);
    if(any(id>=size)){return;}
    textureStore(target3,id,textureSampleLevel(source3,wrap,(vec3f(id)+.5)/vec3f(size),0.));
}

// ---- Clear air ----
fn shell(sine:f32,height:f32)->f32{
    let up=max(0.,height);
    let r=EARTH*sine;
    let e=up*(2.*EARTH+up);
    return e/max(1e-5,sqrt(max(0.,r*r+e))+r);
}
// Air above a point along a slanted line, after Chapman, for a scale height H.
fn slant(H:f32,h:f32,c:f32)->f32{
    let x=(EARTH+h)/H;
    let k=sqrt(.5*PI*x);
    if(c>=0.){return H*exp(-h/H)*k/((k-1.)*c+1.);}
    let low=x*sqrt(max(0.,1.-c*c));
    return H*(2.*sqrt(.5*PI*low)*exp(min(40.,EARTH/H-low))-exp(-h/H)*k/(1.-(k-1.)*c));
}
const RAYLEIGH=vec3f(.0058,.01356,.0331);
const OZONE=vec3f(.00975,.0282,.0013);
const SPACE=vec3f(2.95,2.89,2.8);
fn passage(h:f32,c:f32)->vec3f{
    let s2=1.-c*c;
    let dip=(EARTH+h)*sqrt(max(0.,s2))-EARTH;
    let ground=select(smoothstep(-.6,.9,dip),1.,c>=0.);
    let shade=OZONE/sqrt(max(.004,1.-s2*pow((EARTH+h)/(EARTH+max(25.,h)),2.)));
    return ground*exp(-RAYLEIGH*slant(8.,h,c)-vec3f(1.1,1.06,1.02)*sky.air.y*slant(sky.air.z,h,c)-shade);
}
fn hg(g:f32,mu:f32)->f32{
    let d=1.+g*g-2.*g*mu;
    return (1.-g*g)/(d*sqrt(d));
}
// Light that has been scattered more than once, by height and Sun.
fn echo(h:f32,c:f32)->vec3f{
    return textureSampleLevel(echoes,edge,vec2f(.5+.5*sign(c)*sqrt(abs(c)),sqrt(clamp(h/TOP,0.,1.))),0.).rgb;
}
struct Air{light:vec3f,left:vec3f}
fn through(origin:f32,ray:vec3f,to:vec3f,far:f32,steps:i32,echoing:bool)->Air{
    var L=vec3f(0.);
    var T=vec3f(1.);
    let mu=dot(ray,to);
    let gas=.75*(1.+mu*mu);
    let dust=.93*hg(.76,mu)+.07*hg(-.3,mu);
    var before=0.;
    for(var i=0;i<steps;i++){
        let f=(f32(i)+1.)/f32(steps);
        let end=far*f*f;
        let dt=end-before;
        let t=before+.5*dt;
        before=end;
        let p=vec3f(ray.xy*t,EARTH+origin+ray.z*t);
        let r=length(p);
        let h=max(0.,r-EARTH);
        let a=RAYLEIGH*exp(-h/8.);
        let m=sky.air.y*exp(-h/sky.air.z);
        let loss=a+vec3f(1.1*m)+OZONE*max(0.,1.-abs(h-25.)/15.)/15.;
        let c=dot(p,to)/r;
        var S=.25*passage(h,c)*(a*gas+vec3f(m)*dust);
        if(echoing){S+=echo(h,c)*(a+vec3f(m));}
        let part=exp(-loss*dt);
        L+=T*S*(1.-part)/loss;
        T*=part;
    }
    return Air(L,T);
}
@compute @workgroup_size(8,8)
fn scatterMore(@builtin(global_invocation_id) id:vec3u){
    let size=vec2f(textureDimensions(target2));
    let uv=(vec2f(id.xy)+.5)/size;
    let c=(2.*uv.x-1.)*abs(2.*uv.x-1.);
    let h=TOP*uv.y*uv.y;
    let to=vec3f(sqrt(max(0.,1.-c*c)),0.,c);
    var second=vec3f(0.);
    var kept=vec3f(0.);
    for(var i=0;i<8;i++){for(var j=0;j<4;j++){
        let z=1.-2.*(f32(i)+.5)/8.;
        let a=PI*(f32(j)+.5)/4.;
        let ray=vec3f(sqrt(1.-z*z)*vec2f(cos(a),sin(a)),z);
        let b=(EARTH+h)*z;
        let down=b*b-h*(2.*EARTH+h);
        let hits=z<0.&&down>0.;
        let far=select(shell2(h,z),-b-sqrt(max(0.,down)),hits);
        let air=through(h,ray,to,far,14,false);
        // What comes back from a white sky lit from all sides.
        kept+=vec3f(1.)-air.left;
        second+=air.light+select(vec3f(0.),air.left*passage(0.,max(0.,c))*max(0.,c)*.06,hits);
    }}
    second/=32.;kept/=32.;
    textureStore(target2,id.xy,vec4f(second/(1.-min(vec3f(.92),kept*vec3f(.9,.93,.95))),1.));
}
fn shell2(h:f32,z:f32)->f32{
    let b=(EARTH+h)*z;
    let e=(TOP-h)*(2.*EARTH+TOP+h);
    return -b+sqrt(max(0.,b*b+e));
}
// All azimuths by all elevations. Rows crowd towards the horizon.
fn skyUV(ray:vec3f)->vec2f{
    return vec2f(atan2(ray.y,ray.x+1e-8)*.15915494+.5,sqrt(asin(clamp(ray.z,0.,1.))*.63661977));
}
fn skyRay(uv:vec2f)->vec3f{
    let a=(uv.x-.5)*2.*PI;
    let e=uv.y*uv.y*.5*PI;
    return vec3f(cos(a)*cos(e),sin(a)*cos(e),sin(e));
}
@compute @workgroup_size(8,8)
fn clearAir(@builtin(global_invocation_id) id:vec3u){
    let size=vec2f(textureDimensions(target2));
    let ray=skyRay((vec2f(id.xy)+.5)/size);
    let far=shell(ray.z,TOP);
    var L=vec3f(0.);
    if(sky.sun.w>0.){L+=PI*SPACE*sky.sun.w*through(.02,ray,sky.sun.xyz,far,28,true).light;}
    if(sky.moon.w>0.){L+=PI*SPACE*sky.moon.w*through(.02,ray,sky.moon.xyz,far,28,true).light;}
    // Starlight and the glow of the high air.
    L+=sky.air.w*vec3f(.66,.86,1.)*(1.+.8*exp(-6.*ray.z));
    textureStore(target2,id.xy,vec4f(L,1.));
}
fn clearAt(ray:vec3f)->vec3f{return textureSampleLevel(clearSky,edge,skyUV(ray),0.).rgb;}
fn beamAt(h:f32)->vec3f{
    return SPACE*(passage(h,sky.sun.z)*sky.sun.w*step(dot(sky.sun.xyz-sky.light.xyz,sky.sun.xyz-sky.light.xyz),.01)
        +passage(h,sky.moon.z)*sky.moon.w*step(dot(sky.moon.xyz-sky.light.xyz,sky.moon.xyz-sky.light.xyz),.01));
}

// ---- Clouds ----
fn field(p:vec3f,lod:f32)->vec4f{return textureSampleLevel(volume,wrap,p,lod);}
struct Cover{share:f32,top:f32,dark:f32}
// Where clouds stand: fields of them, open lanes, and squalls that tower.
fn coverAt(p:vec2f)->Cover{
    let q=p-sky.drift.xy;
    let wide=field(vec3f(q*.0113,.31),0.).a;
    let near=field(vec3f(q*.0307+vec2f(.37,.11),.77),0.).g;
    var share=sky.cloud.x+(wide-.5)*mix(1.5,1.1,sky.cloud.x)*(1.-.75*smoothstep(.75,1.,sky.cloud.x));
    var top=mix(.75+.25*wide,clamp(.25+1.5*(near-.35)+.8*(wide-.5),.18,1.),sky.cloud.w);
    var dark=0.;
    for(var i=0;i<4;i++){
        let c=sky.cells[i];
        if(c.w<=0.){continue;}
        let d=length(p-c.xy)/max(.1,c.z);
        let s=c.w*(1.-smoothstep(.55,1.7,d+.35*(near-.5)));
        share=mix(share,1.08,s);
        top=mix(top,1.,s);
        dark=max(dark,s);
    }
    return Cover(share,top,dark);
}
// Water in a cloud from 0 to 1. h runs from its base to its highest top.
fn waterIn(p:vec3f,h:f32,c:Cover,lod:f32,fine:bool)->f32{
    if(h<=0.||h>=1.||c.share<=0.){return 0.;}
    let q=vec3f(p.xy-sky.drift.xy+vec2f(.5,-.2)*h*h,p.z);
    let scale=mix(vec3f(.078,.078,.17),vec3f(.137,.137,.16),sky.cloud.w);
    let n=field(q*scale,lod);
    let round=smoothstep(0.,mix(.2,.07,sky.cloud.w),h)*(1.-smoothstep(.35*c.top,c.top,h));
    let billow=n.r*.72+n.g*.28;
    let limit=mix(.79,.18,clamp(c.share,0.,1.1));
    var d=(billow-limit)*2.4-1.15*(1.-round);
    if(d<=-.3){return 0.;}
    if(fine){
        let small=field(q*scale*5.3+vec3f(0.,0.,.013*sky.air.x*.02),max(0.,lod+.7));
        let least=field(q*scale*17.+.13*small.rga,max(0.,lod+2.2));
        let heads=.7*small.b+.3*least.g;
        let wisps=.65*small.a+.35*least.a;
        d-=mix(.62*(1.-heads),.62*wisps,1.-smoothstep(.0,.35,h))*(1.-.45*smoothstep(.3,1.2,d))-.1;
    }else{d-=.17;}
    return smoothstep(0.,.34,d);
}
struct March{light:vec3f,left:f32,far:f32}
fn march(ray:vec3f,jitter:f32,count:i32,fine:bool)->March{
    let base=sky.cloud.y;
    let deep=sky.cloud.z;
    let eye=sky.eye.xyz;
    var none=March(vec3f(0.),1.,60.);
    if(ray.z<-.004){return none;}
    let entry=shell(ray.z,base-eye.z);
    let leave=min(shell(ray.z,base+deep-eye.z),entry+26.);
    if(entry>75.||sky.cloud.x<=.01){return none;}
    let to=sky.light.xyz;
    let mu=dot(ray,to);
    // Forward glare for lit edges, a little light thrown back, and the soft
    // even light that has been round inside the cloud many times.
    let sharp=.25*(.62*hg(.82,mu)+.3*hg(.25,mu)+.12*hg(-.35,mu));
    let sun=beamAt(base+.6*deep);
    let above=light.clear.rgb;
    let below=mix(light.rimAway.rgb,light.rimSun.rgb,.5)*.34+.05*sun*max(0.,to.z);
    let haze=RAYLEIGH*.86+vec3f(sky.air.y*sky.air.z/base*(1.-exp(-base/sky.air.z)));
    let backdrop=clearAt(ray);
    let density=sky.upper.z;
    let loss=vec3f(1.)-exp(-haze*shell(ray.z,9.));
    var L=vec3f(0.);
    var T=1.;
    var seen=0.;
    var depth=0.;
    let span=leave-entry;
    let step=max(deep/f32(count)*1.6,span/f32(count));
    var t=entry+step*jitter;
    for(var i=0;i<count;i++){
        if(t>leave||T<.012){break;}
        let p=eye+ray*t;
        let z=p.z+t*t/(2.*EARTH);
        let h=(z-base)/deep;
        let c=coverAt(p.xy);
        let lod=clamp(log2(max(.012,t*sky.ahead.w*.0016)*8.),0.,4.);
        let d=waterIn(vec3f(p.xy,z),h,c,lod,fine);
        if(d>.001){
            // Water between this point and the Sun, sampled ever more widely.
            var tau=0.;
            var s=.07;
            var last=0.;
            for(var k=0;k<4;k++){
                let q=vec3f(p.xy,z)+to*(last+.5*s);
                let g=(q.z-base)/deep;
                if(g>1.){break;}
                tau+=waterIn(q,g,c,min(4.,lod+1.+.5*f32(k)),false)*s;
                last+=s;s*=2.6;
            }
            tau*=density;
            let up=waterIn(vec3f(p.xy,z+.22*deep),h+.22,c,3.,false);
            let round=1./(1.+.13*tau+.05*density*deep*(1.-h)*up);
            let direct=sun*(sharp*3.1*exp(-tau)+sharp*.9*exp(-.32*tau)+.62*round);
            let shade=above*(.32+.68*h)*(1.-.62*up)+below*(1.-.6*h);
            let a=1.-exp(-d*density*step*(1.+.8*c.dark));
            var S=direct*(1.-.55*c.dark)+shade*(1.-.45*c.dark);
            S+=vec3f(.52,.72,1.13)*sky.light.w*(.4+1.5*round);
            let fade=exp(-haze*t);
            S=S*fade+backdrop*(vec3f(1.)-fade)/max(loss,1.-fade+vec3f(1e-3));
            L+=T*a*S;
            depth+=T*a*t;seen+=T*a;
            T*=1.-a;
            t+=step;
        }else{t+=step*(1.+.35*f32(c.share<.05));}
    }
    if(T<.02){T=0.;}
    return March(L,T,select(60.,depth/max(seen,1e-4),seen>.01));
}
// Ice cloud drawn out by the wind of great height, and fields of fleece.
fn highClouds(ray:vec3f)->vec4f{
    if(ray.z<.015){return vec4f(0.,0.,0.,1.);}
    let to=sky.light.xyz;
    let mu=dot(ray,to);
    let sun=beamAt(7.);
    let air=light.clear.rgb;
    var L=vec3f(0.);
    var T=1.;
    let grey=smoothstep(.012,.12,ray.z);
    if(sky.upper.y>.01){
        let p=sky.eye.xy+ray.xy*shell(ray.z,4.6)-sky.drift.zw*.6;
        let lod=clamp(log2(.004/max(.02,ray.z)*40.),0.,5.);
        let where=field(vec3f(p*.0121,.13),0.).a;
        let puff=field(vec3f(p*vec2f(.21,.27)+.13*where,.52),lod);
        let share=smoothstep(.62-.3*sky.upper.y,.86-.3*sky.upper.y,where);
        let d=share*smoothstep(.34,.86,puff.b*.7+puff.g*.5);
        let a=.8*d*grey;
        let edge=field(vec3f((p+to.xy*.35)*vec2f(.21,.27)+.13*where,.52),lod+1.).g;
        let S=sun*(.42+.5*(1.-d)+.04*hg(.7,mu))*(1.15-.6*edge)+air*.75;
        L+=a*S;T*=1.-a;
    }
    if(sky.upper.x>.01){
        let p=sky.eye.xy+ray.xy*shell(ray.z,8.8)-sky.drift.zw;
        let along=normalize(sky.drift.zw+vec2f(.001,0.));
        let q=vec2f(dot(p,along),dot(p,vec2f(-along.y,along.x)));
        let bend=textureSampleLevel(seaNoise,wrap,q/170.,1.).r-.5;
        let veil=textureSampleLevel(seaNoise,wrap,q/vec2f(260.,190.)+.3,1.).r;
        let u=q+vec2f(0.,34.*bend);
        let combs=textureSampleLevel(seaNoise,wrap,u/vec2f(121.,41.),.5).a*.62
            +textureSampleLevel(seaNoise,wrap,u/vec2f(47.,13.)+.2,.5).a*.38;
        let ice=smoothstep(.55-.35*sky.upper.x,1.15-.35*sky.upper.x,.62*combs+.66*veil);
        let a=.62*ice*ice*grey;
        L+=T*a*(sun*(.2+.055*hg(.8,mu))+air*.5);
        T*=1.-a;
    }
    return vec4f(L,T);
}
// Rain hangs under a squall as a curtain that leans with the wind.
fn curtains(ray:vec3f,behind:vec4f)->vec4f{
    var out=behind;
    for(var i=0;i<4;i++){
        let c=sky.cells[i];
        if(c.w<=0.){continue;}
        let flat=max(1e-3,length(ray.xy));
        let d=ray.xy/flat;
        let q=sky.eye.xy-c.xy;
        let b=dot(q,d);
        let r=c.z*.82;
        let e=b*b-dot(q,q)+r*r;
        if(e<=0.){continue;}
        let near=max(0.,-b-sqrt(e));
        let far=-b+sqrt(e);
        if(far<=0.){continue;}
        let mid=.5*(near+far)/flat;
        let z=sky.eye.z+ray.z*mid;
        let side=dot(q,vec2f(-d.y,d.x))/r;
        let strands=textureSampleLevel(seaNoise,wrap,vec2f(z*.11+.02*sky.air.x*.05,side*.9+.21*f32(i)+z*.16),1.5).a;
        let hang=1.-smoothstep(sky.cloud.y*.75,sky.cloud.y*1.25,z);
        let thick=(far-near)*c.w*hang*(.25+.9*strands)*.62;
        let a=1.-exp(-thick);
        let glow=mix(light.rimAway.rgb,light.rimSun.rgb,.5+.5*dot(d,normalize(sky.light.xy+1e-4)))*vec3f(.4,.43,.46);
        let fade=exp(-(RAYLEIGH+vec3f(sky.air.y))*near/flat);
        out=vec4f(out.rgb*(1.-a)+a*mix(clearAt(ray),glow,fade),out.a*(1.-a));
    }
    return out;
}
fn cloudsAt(ray:vec3f,jitter:f32,count:i32,fine:bool)->vec4f{
    let m=march(ray,jitter,count,fine);
    var c=vec4f(m.light,m.left);
    if(c.a>0.){
        let high=highClouds(ray);
        c=vec4f(c.rgb+c.a*high.rgb,c.a*high.a);
    }
    // The last clouds before the horizon sink into the haze.
    let low=smoothstep(-.003,.02,ray.z);
    c=vec4f(c.rgb*low,mix(1.,c.a,low));
    return curtains(ray,c);
}
const ORDER=array<vec2u,4>(vec2u(0u,0u),vec2u(1u,1u),vec2u(1u,0u),vec2u(0u,1u));
fn dither(p:vec2f)->f32{return fract(52.9829189*fract(dot(p,vec2f(.06711056,.00583715))));}

@compute @workgroup_size(8,8)
fn domeSky(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target2);
    let all=sky.eye.w<0.;
    let slot=u32(max(0.,sky.eye.w));
    let point=select(id.xy*4u+ORDER[slot&3u]*2u+ORDER[(slot>>2u)&3u],id.xy,all);
    if(any(point>=size)){return;}
    let ray=skyRay((vec2f(point)+.5)/vec2f(size));
    let c=cloudsAt(ray,.5*dither(vec2f(point))+.25,26,false);
    textureStore(target2,point,vec4f(clearAt(ray)*c.a+c.rgb,c.a));
}
@compute @workgroup_size(8,8)
fn halveSky(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target2);
    if(any(id.xy>=size)){return;}
    textureStore(target2,id.xy,textureSampleLevel(dome,edge,(vec2f(id.xy)+.5)/vec2f(size),0.));
}
fn viewRay(uv:vec2f)->vec3f{
    let n=(uv-.5)*vec2f(2.,-2.);
    return normalize(sky.ahead.xyz+sky.right.xyz*(n.x*sky.right.w)+sky.above.xyz*(n.y*sky.ahead.w));
}
// A quarter of the picture at half its size, moved on by one point a frame.
@compute @workgroup_size(8,8)
fn viewSky(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target2);
    if(any(id.xy>=size)){return;}
    let slot=u32(max(0.,sky.eye.w));
    let point=id.xy*2u+ORDER[slot&3u];
    let ray=viewRay((vec2f(point)+.5)/vec2f(size*2u));
    var c=vec4f(0.,0.,0.,1.);
    if(ray.z>-.02){c=cloudsAt(ray,fract(dither(vec2f(id.xy))+.618034*f32(slot)),44,true);}
    textureStore(target2,id.xy,c);
}
@compute @workgroup_size(8,8)
fn settle(@builtin(global_invocation_id) id:vec3u){
    let size=textureDimensions(target2);
    if(any(id.xy>=size)){return;}
    let uv=(vec2f(id.xy)+.5)/vec2f(size);
    let ray=viewRay(uv);
    let slot=u32(max(0.,sky.eye.w));
    let mine=ORDER[slot&3u];
    let quarter=vec2i(id.xy>>vec2u(1u));
    let texel=vec2f(textureDimensions(fresh));
    // Where this point of the sky was in the last picture.
    let f=dot(ray,sky.ahead0.xyz);
    let old=vec2f(.5)+vec2f(.5,-.5)*vec2f(dot(ray,sky.right0.xyz)/(f*sky.right0.w),dot(ray,sky.above0.xyz)/(f*sky.ahead0.w));
    let known=sky.eye.w>=0.&&f>0.&&all(abs(old-.5)<vec2f(.5));
    let near=textureSampleLevel(fresh,edge,uv+(.5-vec2f(mine)-.0)*vec2f(.25)/texel*0.+(vec2f(.5)-(vec2f(mine)+.5)*.5)/texel,0.);
    if(!known){textureStore(target2,id.xy,near);return;}
    var past=textureSampleLevel(older,edge,old,0.);
    if(all((id.xy&vec2u(1u))==mine)){
        past=mix(past,textureLoad(fresh,quarter,0),.35);
    }
    // Do not let the past stray from what is there now.
    var low=vec4f(1e6);var high=vec4f(-1e6);
    for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){
        let q=textureLoad(fresh,clamp(quarter+vec2i(x,y),vec2i(0),vec2i(texel)-1),0);
        low=min(low,q);high=max(high,q);
    }}
    let room=.12*(high-low)+vec4f(.004);
    textureStore(target2,id.xy,clamp(past,low-room,high+room));
}

// ---- What the light adds up to ----
@compute @workgroup_size(1)
fn weigh(){
    var up=vec3f(0.);var all=0.;
    for(var j=0;j<8;j++){for(var i=0;i<16;i++){
        let v=(f32(j)+.5)/8.;
        let e=v*v*.5*PI;
        let w=sin(e)*cos(e)*v;
        up+=w*textureSampleLevel(clearSky,edge,vec2f((f32(i)+.5)/16.,v),0.).rgb;
        all+=w;
    }}
    light.clear=vec4f(up/all,1.);
    let to=normalize(sky.light.xy+vec2f(1e-5));
    light.rimSun=vec4f(clearAt(normalize(vec3f(to,.045))),0.);
    light.rimAway=vec4f(clearAt(normalize(vec3f(-to,.045))),0.);
}
@compute @workgroup_size(1)
fn gather(){
    var up=vec3f(0.);var all=0.;
    var toward=vec3f(0.);var away=vec3f(0.);
    let to=normalize(sky.light.xy+vec2f(1e-5));
    for(var j=0;j<8;j++){for(var i=0;i<16;i++){
        let v=(f32(j)+.5)/8.;
        let e=v*v*.5*PI;
        let w=sin(e)*cos(e)*v;
        up+=w*textureSampleLevel(dome,edge,vec2f((f32(i)+.5)/16.,v),0.).rgb;
        all+=w;
    }}
    for(var i=-2;i<=2;i++){
        let a=.22*f32(i);
        let d=vec2f(to.x*cos(a)-to.y*sin(a),to.x*sin(a)+to.y*cos(a));
        toward+=.2*textureSampleLevel(dome,edge,skyUV(normalize(vec3f(d,.03))),0.).rgb;
        away+=.2*textureSampleLevel(dome,edge,skyUV(normalize(vec3f(-d,.03))),0.).rgb;
    }
    let ease=select(.06,1.,sky.eye.w<0.);
    light.dome=vec4f(mix(light.dome.rgb,up/all,ease),1000.*(sky.cloud.y+.3*sky.cloud.z));
    light.rimSun=vec4f(mix(light.rimSun.rgb,toward,ease),0.);
    light.rimAway=vec4f(mix(light.rimAway.rgb,away,ease),0.);
    light.beam=vec4f(beamAt(.02),1.);
}
