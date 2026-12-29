// Searchlights, star shell, gun flash and burning ships. lamps.js fills the
// buffer. Each shading hook receives the finished colour of its surface and
// returns it with the lamps applied. With no lamp lit every hook is a
// pass-through, so a daylight watch pays for one comparison.
struct Lamp{
    place:vec4f,    // world position, reach in metres
    beam:vec4f,     // unit direction, cosine of the half angle. -1 shines all round,
                    // and then x is the place in the fleet, from 1, of the ship below and y her deck
    tint:vec4f      // linear colour times strength at 100 m, size of the source in metres
}
struct Lamps{
    count:vec4f,    // number of lamps, visual detail from 0 to 1, searchlights that rest on the camera, spare
    ways:array<vec4f,2>,        // of the smoke's shade, see fx-shade.js
    snow:vec4f,     // where the eye is among the flakes, how much falls
    item:array<Lamp,16>,
    veil:array<vec4u,1600>      // sunlight left under the smoke, 160 by 160 cells of a byte
}
@group(0) @binding(26) var<uniform> lamps:Lamps;
// Scale sample counts, particles and extra octaves by this. 1 is full quality.
fn detailLevel()->f32{return lamps.count.y;}

// Sunlight that comes through the smoke to a point of the sea. For a point above it
// ask at its foot, where the light that passes it would reach the water.
fn sunFoot(p:vec3f)->vec2f{return p.xy-frame.sun.xy*(p.z/max(.05,frame.sun.z));}
fn veilCell(i:u32)->f32{return f32((lamps.veil[i>>4u][(i>>2u)&3u]>>((i&3u)*8u))&255u)*(1./255.);}
fn smokeShade(xy:vec2f)->f32{
    let b=lamps.ways[1];
    if(b.w<.5){return 1.;}
    let q=(vec2f(dot(xy,lamps.ways[0].xy),dot(xy,lamps.ways[0].zw))-b.xy)*b.z-.5;
    if(any(q<vec2f(0.))||any(q>=vec2f(159.))){return 1.;}
    let f=fract(q);
    let i=u32(q.x)+u32(q.y)*160u;
    return mix(mix(veilCell(i),veilCell(i+1u),f.x),mix(veilCell(i+160u),veilCell(i+161u),f.x),f.y);
}

// How far this pixel is lamplit, below one half. The surface shaders add it to the
// alpha they write, after the whole number that names a ship, and finish() reads
// it back to spare the pixel from the moonlit grade. A half float keeps 1024 steps
// beside the 1 of sea and land, and at least 64 beside most ships.
var<private> lampTag:f32=0.;
const LAMP_FULL=.46875;

// Direction to a lamp and its strength here. The beam of an arc lamp is brightest
// at the middle and falls off over a narrow rim.
// The eye closes down in strong light, so steel and paint keep their contrast in it.
fn dazzled(k:f32,tint:vec3f,most:f32)->f32{return k/(1.+k*max(tint.r,max(tint.g,tint.b))/most);}
fn lampAt(lamp:Lamp,world:vec3f)->vec4f{
    let away=lamp.place.xyz-world;
    let d2=dot(away,away);
    if(d2>=lamp.place.w*lamp.place.w){return vec4f(0.);}
    let d=sqrt(d2);
    let l=away/max(d,.01);
    let edge=1.-d/lamp.place.w;
    var k=1e4*edge*edge/(d2+lamp.tint.w*lamp.tint.w);
    if(lamp.beam.w>-1.){
        let off=(1.-dot(-l,lamp.beam.xyz))/(1.-lamp.beam.w);
        k*=exp(-1.15*off*off)*smoothstep(1.7,.75,off);
    }
    return vec4f(l,dazzled(k,lamp.tint.rgb,2.4));
}
// By day a lamp adds to the sun. By night it adds to the moonlit surface: finish()
// mixes in a share of what is returned here, so the light is divided by that share.
fn lampBlend(color:vec3f,light:vec3f,world:vec3f,steps:f32)->vec3f{
    let l=dot(light,vec3f(.21,.72,.07));
    let night=frame.daylight.w;
    // The brightest channel sets the limit, so steel beside a fire keeps the colour of the flame.
    // In full sun a fire hardly shows on what it lights.
    let lit=light/(1.+select(.3,.85,steps<100.)*max(light.r,max(light.g,light.b)))*mix(1.,.16,(1.-night)*smoothstep(.02,.24,frame.sun.z));
    if(night<.01){return color+lit;}
    let grain=seaRnd(world.xy*61.7+vec2f(world.z*17.3,fract(frame.air.x)*97.)).x;
    let tag=floor(l/(l+.022)*LAMP_FULL*steps+grain)/steps;
    if(tag<=0.||frame.camera.z<0.){return color+lit*(1.-night);}
    lampTag=tag*step(.05,night);
    return mix(color+lit,nightGrade(color)+lit*(LAMP_FULL/tag),night);
}
fn lampVeil(range:f32)->f32{return exp(-range*(.00002+.00009*min(1.7,frame.drift.z)));}
// How far a line from the water to a lamp, both in the axes of the hull, runs inside a
// box, and how high it is where it enters. Lengths are shares of the line.
fn crossBox(a:vec2f,b:vec2f,size:vec2f)->vec2f{
    let way=b-a;
    let slope=1./select(way,vec2f(1e-3),abs(way)<vec2f(1e-3));
    let p=(-size-a)*slope;
    let q=(size-a)*slope;
    let enter=max(max(min(p.x,q.x),min(p.y,q.y)),0.);
    return vec2f(enter,min(min(max(p.x,q.x),max(p.y,q.y)),1.)-enter);
}
// A gun or a fire lights the water on its own side. The hull keeps the light off the other,
// and the bridge and funnels, which stand on the middle of her, keep it off farther out.
fn pastHull(lamp:Lamp,world:vec3f)->f32{
    if(lamp.beam.w>-1.||lamp.beam.x<.5){return 1.;}
    let ship=fleet[i32(lamp.beam.x)-1];
    let axes=mat2x2f(ship.axis.x,-ship.axis.y,ship.axis.y,ship.axis.x);
    let a=axes*(world.xy-ship.location.xy);
    let b=axes*(lamp.place.xy-ship.location.xy);
    let far=distance(a,b);
    let hull=crossBox(a,b,ship.shape.xy*vec2f(.46,.44));
    let house=crossBox(a,b,ship.shape.xy*vec2f(.2,.24));
    let deck=max(1.,lamp.beam.y);
    let low=clamp(hull.y*far*.3,0.,1.)*(1.-smoothstep(.7,1.25,lamp.place.z*hull.x/deck));
    let high=clamp(house.y*far*.2,0.,1.)*(1.-smoothstep(.7,1.3,lamp.place.z*house.x/(deck+ship.shape.y*.6)));
    return (1.-low)*(1.-high);
}

fn lampShip(color:vec3f,base:vec3f,world:vec3f,n:vec3f,eye:vec3f,rough:f32,metal:f32,range:f32)->vec3f{
    if(lamps.count.x<.5){return color;}
    var light=vec3f(0.);
    let shine=mix(190.,14.,clamp(rough,0.,1.));
    for(var i=0;i<i32(lamps.count.x);i++){
        let lamp=lamps.item[i];
        let h=lampAt(lamp,world);
        if(h.w<1e-5){continue;}
        // A fire is as wide as a house, so its light wraps round the edges.
        let wrap=clamp(lamp.tint.w*inverseSqrt(dot(lamp.place.xyz-world,lamp.place.xyz-world)+1.),0.,.45);
        let facing=max(0.,(dot(n,h.xyz)+wrap)/(1.+wrap));
        let gloss=pow(max(0.,dot(n,normalize(h.xyz+eye))),shine)*(shine+8.)*.0052*mix(1.,2.6,metal)*step(0.,dot(n,h.xyz));
        light+=lamp.tint.rgb*h.w*(base*facing+gloss*facing);
    }
    return lampBlend(color,light*lampVeil(range),world,64.);
}
fn lampSea(color:vec3f,world:vec3f,n:vec3f,eye:vec3f,froth:f32,range:f32)->vec3f{
    if(lamps.count.x<.5){return color;}
    var light=vec3f(0.);
    // Far water shows many waves in one pixel, so the glitter broadens.
    let shine=mix(620.,70.,smoothstep(40.,2600.,range));
    let foam=clamp(froth,0.,1.);
    for(var i=0;i<i32(lamps.count.x);i++){
        let lamp=lamps.item[i];
        let h=lampAt(lamp,world);
        if(h.w<1e-5){continue;}
        let half=normalize(h.xyz+eye);
        let f=.02+.98*power5(1.-clamp(dot(eye,half),0.,1.));
        let glint=pow(max(0.,dot(n,half)),shine)*(shine+8.)*.04*f;
        let facing=max(0.,dot(n,h.xyz));
        // Clear water sends back little of a lamp and hardly colours it.
        light+=lamp.tint.rgb*h.w*pastHull(lamp,world)*(glint*(1.-.8*foam)+facing*(foam*.82+vec3f(.008,.010,.010)));
    }
    return lampBlend(color,light*lampVeil(range),world,1024.);
}
fn lampLand(color:vec3f,base:vec3f,world:vec3f,n:vec3f,range:f32)->vec3f{
    if(lamps.count.x<.5){return color;}
    var light=vec3f(0.);
    for(var i=0;i<i32(lamps.count.x);i++){
        let h=lampAt(lamps.item[i],world);
        light+=lamps.item[i].tint.rgb*h.w*max(0.,dot(n,h.xyz))*base;
    }
    return lampBlend(color,light*lampVeil(range),world,1024.);
}
// How far a pixel escapes the dark-adapted grade in finish(). 0 keeps it.
fn lampReveal(tag:f32)->f32{return clamp(fract(tag)/LAMP_FULL,0.,1.);}
