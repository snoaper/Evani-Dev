// Smoke, flame, steam and spray, drawn at half size after the opaque pass and
// laid over the finished picture by softOver(). Colours leave here already
// adapted to the night, so lamps and fires keep their own strength.
struct Puff{
    place:vec4f,    // world centre, radius in metres
    form:vec4f,     // turn in radians, height over width, optical depth, wear from 0 to 1
    look:vec4f,     // picture, palette row, heat, seed
    lean:vec4f      // direction out of the parent cloud, or axis of a streak. Age from 0 to 1
}
@group(1) @binding(0) var<storage,read> puffs:array<Puff>;
@group(1) @binding(1) var lightMap:texture_2d_array<f32>;   // light from right, top, left, below
@group(1) @binding(2) var bodyMap:texture_2d_array<f32>;    // light from front, behind. Cover, relief
@group(1) @binding(3) var mapSample:sampler;
@group(1) @binding(4) var turbulence:texture_3d<f32>;
@group(1) @binding(5) var tile:sampler;
@group(1) @binding(6) var sceneDepth:texture_depth_2d;

// Fresh and spent colour of each material. fx-puffs.js names the rows.
struct Dye{fresh:vec3f,spent:vec3f}
const PALETTE=array<Dye,16>(
    Dye(vec3f(.052,.046,.041),vec3f(.17,.16,.15)),      // furnace oil
    Dye(vec3f(.030,.027,.025),vec3f(.105,.097,.09)),    // coal
    Dye(vec3f(.21,.19,.17),vec3f(.33,.32,.31)),         // clean funnel
    Dye(vec3f(.30,.32,.35),vec3f(.44,.46,.48)),         // diesel
    Dye(vec3f(.33,.25,.165),vec3f(.50,.46,.41)),        // cordite
    Dye(vec3f(.021,.018,.016),vec3f(.082,.075,.07)),    // burning oil
    Dye(vec3f(.90,.93,.95),vec3f(.88,.92,.95)),         // steam
    Dye(vec3f(.84,.86,.86),vec3f(.77,.80,.82)),         // chemical screen
    Dye(vec3f(.80,.89,.92),vec3f(.90,.94,.96)),         // thrown water
    Dye(vec3f(.27,.225,.17),vec3f(.40,.365,.32)),       // earth
    Dye(vec3f(.10,.07,.05),vec3f(.06,.05,.045)),        // flame
    Dye(vec3f(.018,.018,.02),vec3f(.12,.12,.125)),      // flak
    Dye(vec3f(.74,.10,.11),vec3f(.86,.52,.52)),         // dye, red
    Dye(vec3f(.13,.50,.22),vec3f(.52,.80,.60)),         // dye, green
    Dye(vec3f(.10,.24,.66),vec3f(.52,.65,.88)),         // dye, blue
    Dye(vec3f(.80,.66,.09),vec3f(.90,.85,.55))          // dye, yellow
);

struct PuffVertex{
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) rise:f32,                              // height over the sea on this line of sight
    @location(2) @interpolate(flat) right:vec4f,        // colour, optical depth
    @location(3) @interpolate(flat) top:vec4f,          // colour, wear
    @location(4) @interpolate(flat) left:vec4f,         // colour, picture
    @location(5) @interpolate(flat) under:vec4f,        // colour, view depth
    @location(6) @interpolate(flat) front:vec4f,        // colour, radius
    @location(7) @interpolate(flat) behind:vec4f,       // colour, heat
    @location(8) @interpolate(flat) veil:vec4f,         // haze in front, seed
    @location(9) @interpolate(flat) mood:vec4f          // cover, glow, visible share, turn over time
}

// The same curve as the night block of finish(), for surfaces lit by the Moon.
fn moonlit(c:vec3f)->vec3f{
    let l=dot(c,vec3f(.21,.72,.07));
    let cold=mix(c,vec3f(l),.71)*vec3f(.124,.252,.397);
    let moon=max(0.,frame.lunar.z)*frame.lunar.w;
    return mix(c,cold/(1.+l*.96)*(.95+.22*moon)*1.12*frame.climate.z,frame.daylight.w);
}
fn incandescent(heat:f32)->vec3f{
    let x=clamp(heat,0.,1.7);
    let red=mix(vec3f(.62,.045,.004),vec3f(4.7,1.12,.085),smoothstep(.08,.62,x));
    return mix(red,vec3f(9.4,5.5,2.1),smoothstep(.6,1.4,x))*smoothstep(.0,.22,x);
}
var<private> six:array<vec3f,6>;
fn shine(l:vec3f,c:vec3f){
    let w=l*l;
    six[select(2,0,l.x>0.)]+=w.x*c;
    six[select(3,1,l.y>0.)]+=w.y*c;
    six[select(5,4,l.z>0.)]+=w.z*c;
}
fn everywhere(c:vec3f){for(var i=0;i<6;i++){six[i]+=c;}}

@vertex fn puffVS(@builtin(vertex_index) n:u32,@builtin(instance_index) index:u32)->PuffVertex{
    let v=puffs[index];
    let corner=vec2f(f32(n&1u),f32(n>>1u))*2.-1.;
    let row=i32(v.look.y);
    let glow=v.form.z<0.;
    let radius=v.place.w;
    let drop=curvature(v.place.xy);
    let centre=vec3f(v.place.xy,v.place.z-drop);
    let delta=centre-frame.camera.xyz;
    let dist=max(.01,length(delta));
    let ray=delta/dist;
    var a=frame.right.xyz;
    var b=frame.up.xyz;
    let streak=v.form.x<-50.;
    if(streak){
        // Tongues and jets keep their own axis and turn only around it.
        let axis=normalize(v.lean.xyz+vec3f(0.,0.,1e-5));
        let across=cross(ray,axis);
        let open=length(across);
        a=select(frame.right.xyz,across/max(open,1e-4),open>.02);
        b=normalize(mix(cross(a,ray),axis,smoothstep(.1,.42,open)));
    }else{
        let c=cos(v.form.x);
        let s=sin(v.form.x);
        a=c*frame.right.xyz+s*frame.up.xyz;
        b=c*frame.up.xyz-s*frame.right.xyz;
    }
    let mirrored=select(1.,-1.,fract(v.look.w*17.)>.5);
    let pos=centre+corner.x*radius*a+corner.y*radius*v.form.y*b;
    let clip=projectOcean(pos);

    // A sphere of smoke right on the lens is a full-screen bill for a blur.
    let clear=smoothstep(.45,1.7,dist/radius);
    let fog=1.-exp(-dist*(.000023+.000119*min(1.7,frame.drift.z)));
    let haze=moonlit(horizon(ray)*.76);
    let far=dist-sqrt(12742000.*max(1.,frame.camera.z));
    let hidden=select(0.,far*far/12742000.,far>0.);
    let rise=pos.z+drop-hidden;

    six=array<vec3f,6>();
    let dye=PALETTE[row];
    let albedo=mix(dye.fresh,dye.spent,smoothstep(.0,.75,v.lean.w));
    let lean=select(v.lean.xyz,vec3f(0.),streak);
    let bent=length(lean);
    let basis=mat3x3f(a*mirrored,b,-frame.forward.xyz);
    if(!glow){
        let sun=frame.sun.xyz;
        let towards=max(0.,dot(ray,sun));
        let face=clamp(1.-.62*bent+.62*dot(lean,sun),.05,1.);
        shine(sun*basis,moonlit(albedo*sunLight()*cloudShadow(v.place.xy)*face*(.82+.95*towards*towards*towards*towards)*1.18));
        let sky=skyAmbient()+vec3f(.034,.041,.05);
        shine(vec3f(0.,0.,1.)*basis,moonlit(albedo*sky*.78*(.84+.24*lean.z)));
        shine(vec3f(0.,0.,-1.)*basis,moonlit(albedo*sky*vec3f(.2,.27,.29)));
        everywhere(moonlit(albedo*sky*(.33+.05*lean.z)));
        for(var i=0;i<i32(lamps.count.x);i++){
            let lamp=lamps.item[i];
            let away=lamp.place.xyz-centre;
            let d=length(away);
            if(d>lamp.place.w){continue;}
            let l=away/max(d,.01);
            var hit=1.;
            if(lamp.beam.w>-1.){
                let wide=(1.-lamp.beam.w)*lamp.tint.w+radius/max(d,1.)*.02;
                hit=smoothstep(lamp.beam.w-wide,lamp.beam.w+wide*.3,dot(-l,lamp.beam.xyz));
            }
            let soft=radius*.8+4.;
            let edge=1.-d/lamp.place.w;
            let e=albedo*lamp.tint.rgb*(1e4*hit*edge*edge/(d*d+soft*soft));
            // Inside the source every side is lit.
            let inside=clamp(1.-d/(radius*1.6),0.,1.);
            shine(l*basis,e*(1.-inside));
            everywhere(e*inside*.5);
        }
        for(var i=0;i<6;i++){six[i]*=1.-fog;}
    }
    let night=frame.daylight.w*vec3f(.010,.018,.029)*frame.climate.z;
    let veil=haze*fog+select(night*(1.-fog),vec3f(0.),glow);
    let warm=select(v.look.z*(1.-.7*fog),v.look.z*(1.-fog),glow);
    return PuffVertex(clip,corner*vec2f(mirrored,1.),rise,vec4f(six[0],abs(v.form.z)),vec4f(six[1],v.form.w),
        vec4f(six[2],v.look.x),vec4f(six[3],clip.w),vec4f(six[4],radius),vec4f(six[5],warm),
        vec4f(veil,v.look.w),vec4f(select(1.,.3,row==10),select(0.,1.,glow),clear,v.lean.w));
}

@fragment fn puffPS(i:PuffVertex)->@location(0) vec4f{
    let seed=i.veil.w;
    let radius=i.front.w;
    let curl=textureSampleLevel(turbulence,tile,vec3f(i.uv*.17+seed*7.31,seed*3.7+frame.air.x*.017+i.mood.w*.2),0.);
    let uv=vec2f(i.uv.x,-i.uv.y)*.5+.5+(vec2f(curl.r-.5,curl.g-.42))*.085;
    let picture=i32(i.left.w);
    let light=textureSample(lightMap,mapSample,uv,picture);
    let body=textureSample(bodyMap,mapSample,uv,picture);
    let z=textureLoad(sceneDepth,vec2i(i.clip.xy)*2,0);
    let wall=select(1e7,frame.camera.w/z,z>0.);
    if(i.mood.y>.5){
        // The bloom around something too bright to look at.
        let r2=dot(i.uv,i.uv);
        let edge=max(0.,1.-r2);
        let halo=edge*edge*(.06+.3*exp(-r2*9.)+1.7*exp(-r2*110.));
        let shown=clamp((wall-i.under.w)/(radius*.25)+1.,0.,1.)*i.mood.z*smoothstep(-radius*.04-.5,radius*.02+.4,i.rise);
        return vec4f(PALETTE_GLOW(i.top.w)*halo*i.behind.w*i.right.w*shown,0.);
    }
    let wear=i.top.w;
    let torn=body.z-wear*(.18+.95*curl.b);
    let cover=clamp(torn/max(.12,1.-.72*wear),0.,1.);
    let thick=-log(1.-.988*cover)*i.right.w;
    var alpha=1.-exp(-thick);
    let bulge=(body.w*2.-1.)*radius;
    let gap=wall-(i.under.w-bulge*.8);
    alpha*=clamp(gap/(radius*.34+.25)+.12,0.,1.)*i.mood.z;
    alpha*=smoothstep(-.06*radius-.2,.2*radius+.25,i.rise+bulge*.12);
    var rgb=light.x*i.right.rgb+light.y*i.top.rgb+light.z*i.left.rgb+light.w*i.under.rgb
        +body.x*i.front.rgb+body.y*i.behind.rgb+i.veil.rgb;
    let heat=i.behind.w;
    if(heat>.004){
        let core=clamp(cover*1.5-.28,0.,1.)*(.42+1.15*curl.g);
        rgb+=incandescent(heat*core)*min(1.6,.5+heat);
    }
    return vec4f(rgb*alpha,alpha*i.mood.x);
}
fn PALETTE_GLOW(row:f32)->vec3f{
    // Gun flash, fire, magnesium flare, arc lamp.
    return array<vec3f,4>(vec3f(1.,.66,.29),vec3f(1.,.40,.10),vec3f(1.,.93,.80),vec3f(.86,.93,1.))[i32(row)];
}
