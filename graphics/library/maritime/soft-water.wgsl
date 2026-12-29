// The soft parts of the water: propeller wash, entries, silt, sunbeams and
// explosions. They take most of the time below the surface and none of them has
// a hard edge, so they are drawn at half the size. Every pixel has its own turn
// in four frames, and the temporal filter gathers all of them.
struct SoftWater {
    @location(0) wake:vec4f,  // aeration, silt, streaks, shimmer
    @location(1) haze:vec4f,  // foam and strain of an entry, suspended matter, sediment
    @location(2) beams:vec4f, // light of the shafts, distance reached, negative at the surface or the bottom
    @location(3) blast:vec4f  // light of explosions and escaping air, share of what is behind them
}
// The small hull camera has no half-size pictures of its own.
override HALF_WATER:bool=true;
@group(1) @binding(12) var halfWater:texture_2d_array<f32>;

fn softParts(path:WaterPath,ray:vec3f,light:vec3f,water:WaterMass)->SoftWater{
    let lens=path.lens;
    let reach=path.reach;
    var blast=vec4f(0.,0.,0.,1.);
    for(var k=0u;k<4u;k++){
        let b=waterBlasts[k];
        if(b.origin.w<=0.){break;}
        let hit=uwDetonation(lens,ray,reach,water,b);
        blast=vec4f(blast.rgb*hit.a+hit.rgb,blast.a*hit.a);
    }
    var failure=vec4f(0.);var wash=vec4f(0.);var air=vec2f(0.);var silt=vec2f(0.);var shafts=vec4f(0.,0.,0.,reach);
    failure=uwFailure(lens,ray,reach,water);
    blast=vec4f(mix(blast.rgb,failure.rgb,failure.a),blast.a*(1.-failure.a));
    wash=uwWake(lens,ray,reach);
    air=uwEntry(lens,ray,reach);
    silt=uwTurbidity(lens,ray,reach,path.bed);
    shafts=vec4f(uwShafts(lens,ray,reach,light,water),reach);
    return SoftWater(wash,vec4f(air,silt),shafts,blast);
}
fn halfTurn()->vec2i{
    let n=i32(frame.display.y)&3;
    return vec2i(n&1,(n>>1)^(n&1));
}
@fragment fn softWater(i:ScreenVertex)->SoftWater{
    let pixel=min(2*vec2i(i.clip.xy)+halfTurn(),vec2i(frame.view.xy)-1);
    let ray=screenRay((vec2f(pixel)+.5)/frame.view.xy);
    var path=waterStart(pixel,ray);
    if(path.coverage<=0.){return SoftWater(vec4f(0.),vec4f(0.),vec4f(0.),vec4f(0.,0.,0.,1.));}
    path=waterEnd(path,ray);
    var soft=softParts(path,ray,uwToLight(),uwWater(max(0.,-path.lens.z),path.bed));
    if(path.reach<path.limit){soft.beams.a=-path.reach;}
    return soft;
}
// The rays of the half-size picture have already found where the water ends.
// Where the four around this pixel agree, a few steps from there are enough.
fn waterNear(start:WaterPath,pixel:vec2i,ray:vec3f)->WaterPath{
    var path=start;
    let corner=vec2i(floor(vec2f(pixel-halfTurn())*.5));
    let last=vec2i(ceil(frame.view.xy*.5))-1;
    var least=1e5;var most=-1e5;
    for(var k=0;k<4;k++){
        let reach=textureLoad(halfWater,clamp(corner+vec2i(k&1,k>>1),vec2i(0),last),2,0).a;
        least=min(least,reach);most=max(most,reach);
    }
    // All of them met something solid, or nothing, as far away as this one.
    if(least>0.&&path.limit>least*.93-.1&&path.limit<most*1.07+.1){return path;}
    if(most<0.&&path.bed>7.){
        var a=max(0.,-most*.985-.04);var b=min(path.limit,-least*1.015+.04);
        let end=path.lens.z-ray.z*most;
        let up=end>-.5*path.bed;
        if(b-a<.09*b+.5&&b>a){
            var fa=waterGap(path.lens+ray*a,up);var fb=waterGap(path.lens+ray*b,up);
            if(fa>0.&&fb<=0.){
                var t=b;
                for(var k=0;k<4;k++){
                    t=mix(a,b,clamp(fa/(fa-fb),.04,.96));
                    let gap=waterGap(path.lens+ray*t,up);
                    if(abs(gap)<.004){break;}
                    if(gap>0.){a=t;fa=gap;fb*=.6;}else{b=t;fb=gap;fa*=.6;}
                }
                if(up){path.crossing=t;}else{path.floor=max(.01,t);}
                path.reach=min(t,path.limit);
                return path;
            }
        }
    }
    return waterEnd(path,ray);
}
// Metres of water left before the surface above or the bottom below.
fn waterGap(p:vec3f,up:bool)->f32{
    if(up){return uwHeight(p.xy)-p.z;}
    return p.z-uwBottomHeight(p.xy);
}
fn softAt(pixel:vec2i,reach:f32)->SoftWater{
    let at=vec2f(pixel-halfTurn())*.5;
    let corner=floor(at);
    let part=at-corner;
    let last=vec2i(ceil(frame.view.xy*.5))-1;
    var sum=SoftWater(vec4f(0.),vec4f(0.),vec4f(0.),vec4f(0.));
    var total=0.;
    for(var k=0;k<4;k++){
        let side=vec2f(f32(k&1),f32(k>>1));
        let near=mix(1.-part,part,side);
        if(near.x*near.y<=0.){continue;}
        let q=clamp(vec2i(corner+side),vec2i(0),last);
        let beams=textureLoad(halfWater,q,2,0);
        // A neighbour that ends at another distance belongs to something else.
        let gap=(abs(beams.a)-reach)/(.04*reach+.25);
        let w=near.x*near.y*(.0005+1./(1.+gap*gap*gap*gap));
        sum.wake+=w*textureLoad(halfWater,q,0,0);
        sum.haze+=w*textureLoad(halfWater,q,1,0);
        sum.beams+=w*beams;
        sum.blast+=w*textureLoad(halfWater,q,3,0);
        total+=w;
    }
    return SoftWater(sum.wake/total,sum.haze/total,sum.beams/total,sum.blast/total);
}
