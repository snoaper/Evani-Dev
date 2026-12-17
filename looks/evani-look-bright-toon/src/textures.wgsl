// Lit banks of overlapping lobes. Compare the nearest ray intersections
// within a sector so there are no internal outlines where two lobes meet.
fn bt_cumulus(ray:vec3<f32>, input_sky:vec3<f32>, seed:f32)->vec3<f32>{
    if ray.y < 0.016 || ray.y>0.57 {return input_sky;}
    var sky=input_sky;
    let az=atan2(ray.z,ray.x);
    for(var band=0i;band<2i;band++){
        let step_angle=6.2831853/select(19.0,11.0,band==1);
        let shift=0.41*seed+0.28*f32(band);
        let a=round((az-shift)/step_angle)*step_angle+shift;
        let amplitude=0.69+0.22*sin(a*7.0+seed*3.0);
        let scale=select(0.048,0.101,band==1)*amplitude;
        let height=select(0.071,0.217,band==1)+0.43*scale*cos(5.0*a);
        let axis=vec3<f32>(cos(a),0.0,sin(a));
        let along=vec3<f32>(-axis.z,0.0,axis.x);
        var closest=2.0;
        var light=0.0;
        var fade=0.0;
        for(var i=-3i;i<=3i;i++){
            let x=f32(i);
            let r=scale*(0.953-0.186*abs(x)+0.116*cos(x*2.7+a*3.0));
            let centre=axis+along*scale*(x*0.661)+vec3<f32>(0.0,height+r*0.39,0.0);
            let t=dot(ray,centre);
            let residual=centre-t*ray;
            let chord=r*r-dot(residual,residual);
            let hit=t-sqrt(max(0.0,chord));
            if chord>0.0 && hit<closest {
                let normal=(ray*hit-centre)/r;
                closest=hit;
                light=dot(normal,vec3<f32>(-0.68,0.69,0.25));
                fade=smoothstep(0.0,0.002*r,chord);
            }
        }
        let base=smoothstep(height-scale*0.26,height-scale*0.18,ray.y);
        let shade=mix(vec3<f32>(0.33,0.53,0.95),vec3<f32>(1.45,1.56,1.69),smoothstep(-0.39,0.44,light)*smoothstep(height-0.28*scale,height+0.48*scale,ray.y));
        sky=mix(sky,shade,base*fade*(0.76+0.24*f32(band)));
    }
    return sky;
}

fn bt_pattern(local_position: vec3<f32>, n: vec3<f32>, material: u32, tune: vec4<f32>) -> vec3<f32> {
    if material == 15u && kit_data[4].w > 0.0 {
        let ray = local_position - kit_data[4].xyz;
        if abs(length(ray) - kit_data[4].w) < 0.02 * kit_data[4].w {
            let h = smoothstep(-0.02,0.172,normalize(ray).y);
            let sky=mix(kit_data[5].rgb, kit_data[6].rgb, h);
            return bt_cumulus(normalize(ray),sky,fract(tune.w*0.618034)) / vec3<f32>(1.72,1.22,0.63);
        }
    }
    let p=local_position+vec3<f32>(kit_data[5].w,0.0,kit_data[6].w);
    let phase = fract(tune.w * 0.618034);
    let q = p * tune.x + vec3<f32>(phase);
    let cw = tune.y;
    if (material == 13u && n.y < 0.9997) {
        let strand = dot(p.xz,vec2<f32>(0.59,0.81));
        let flow = sin(9.4 * strand + 1.8 * sin(4.6*strand+0.78*p.y) + 0.36*p.y);
        let fine = sin(43.0 * strand - 0.67 * sin(p.y * 2.2 - flow));
        let foam = 1.0-smoothstep(-0.15,1.55,p.y+0.43*flow);
        let crest = smoothstep(0.39,0.96,n.y) * 0.20;
        let white = max(max(foam,0.62*crest), smoothstep(0.81, 0.98, flow) * (0.66 + 0.22 * fine));
        let veil = mix(vec3<f32>(0.55,0.81,1.33),vec3<f32>(7.1,2.1,2.8),smoothstep(-0.55,0.84,flow));
        return mix(veil, vec3<f32>(62.0, 4.7, 2.68), white + 0.11*smoothstep(0.93,1.0,fine));
    }
    if (material == 13u) {
        let depth = 0.90 + 0.10 * sin(q.z * 0.35 + q.x * 0.12 + phase * 6.28);
        let current = sin(q.x * 0.85 + sin(1.33 * q.z + q.x * 0.13) * 0.81);
        let base = mix(vec3<f32>(0.06,0.30,0.77),vec3<f32>(0.14,0.71,1.21),
                       0.62*smoothstep(0.08,0.97,current)) * depth;
        let w1 = sin(q.z * 1.8 + q.x * 0.45 + phase * 6.28);
        let w2 = sin(q.z * 2.6 - q.x * 0.30 + phase * 3.14);
        let w3 = sin(q.z * 1.3 + q.x * 0.60 + phase * 4.71);
        let r1 = smoothstep(0.78, 0.96, w1 * 0.5 + 0.5) * 0.50;
        let r2 = smoothstep(0.80, 0.97, w2 * 0.5 + 0.5) * 0.35;
        let r3 = smoothstep(0.82, 0.98, w3 * 0.5 + 0.5) * 0.25;
        let ripple = r1 + r2 + r3;
        let gx = fract(q.x * 0.73 + q.z * 0.31 + w2 * 0.18 + w3 * 0.12 + phase * 2.0);
        let gz = fract(q.z * 0.51 - q.x * 0.19 + w3 * 0.15 + w2 * 0.10 + phase * 4.0);
        let gate = smoothstep(0.30, 0.55, gx) * smoothstep(0.25, 0.50, gz);
        let glint = smoothstep(0.37,0.54,ripple * gate * tune.z * 1.54);
        let highlight = vec3<f32>(45.0, 2.8, 1.88);
        return mix(base, highlight, glint);
    }
    if (material == 4u) {
        let broad = sin(p.x * 0.64 + sin(p.z * 0.42)) * cos(p.z * 0.39 - p.x * 0.24);
        let fine = sin(p.x*3.86+sin(2.84*p.z)+broad*2.7)*cos(3.21*p.z-1.6*p.x+1.15*broad);
        let val = 1.0 + tune.z * (0.29 * broad + 0.067 * fine);
        let crest = 0.32*smoothstep(0.14,0.41,n.z) + 0.14*smoothstep(0.32,0.58,-n.x);
        let beds = sin(p.x*0.490874+sin(p.z*0.589049))*cos(p.z*0.490874-0.196350*p.x);
        let halo = smoothstep(-0.26,0.84,beds+0.10*fine);
        let meadow=mix(vec3<f32>(0.35,0.65,0.79),vec3<f32>(1.03,1.01,0.43),halo)
                  * mix(1.0,0.84,smoothstep(1.0,7.0,p.y));
        return meadow * (1.0+crest*0.87) * vec3<f32>(val * (1.0 + 0.19 * broad), val, val * (1.0 - 0.10 * broad));
    }
    if (material == 3u) {
        let lit = smoothstep(-0.56,0.75,n.y+0.12*sin(2.4*p.x+1.23*p.z));
        return mix(vec3<f32>(0.50,0.52,0.82), vec3<f32>(1.98,1.23,0.51),lit);
    }
    if (material == 0u && n.y > 0.72) {
        let row = floor(p.z*2.95);
        let stone = vec2<f32>(p.x*1.85+fract(row*0.473),p.z*2.95);
        let f = abs(fract(stone)-vec2<f32>(0.5));
        let boundary = smoothstep(0.44,0.498,max(f.x,f.y));
        let tint = fract(sin(dot(floor(stone),vec2<f32>(78.3,25.1)))*32768.4);
        return vec3<f32>(1.0-0.13*tint, 0.88+0.09*tint, 0.86+0.07*tint)*(1.0-0.24*boundary);
    }
    if material==6u && n.y<0.92 {
        // Tilted sandstone beds with offset vertical joints and a softer
        // narrow lip of turf on the upper edge of each bank.
        let u=select(p.x,p.z,abs(n.x)>abs(n.z));
        let bed=p.y*0.45+0.17*sin(0.8*u)+0.06*cos(p.x+p.z);
        let slab=vec2<f32>(u*0.31+sin(2.14*floor(bed))+0.054*sin(p.y*1.6),bed);
        let rock=fract(sin(dot(floor(slab),vec2<f32>(52.3,143.6)))*3382.0);
        let f=abs(fract(slab)-0.5);
        let edge=length(max(f-vec2<f32>(0.31,0.27),vec2<f32>(0.0)));
        let joint=smoothstep(0.175,0.276,edge);
        let crest=smoothstep(0.83,0.98,fract(bed))*(1.0-joint);
        let warm=mix(vec3<f32>(0.52,0.39,0.49),vec3<f32>(0.95,0.82,0.72),rock);
        let wall=warm*(0.95-0.32*joint+0.15*crest+0.16*n.y);
        return mix(wall,vec3<f32>(0.47,1.14,0.24),smoothstep(0.81,0.97,n.y));
    }
    if (material == 6u || material == 5u) {
        let seam = sin(p.x * 4.2 + p.z * 4.1 + sin(p.y * 1.3) * 0.55);
        let chisel = smoothstep(0.82, 0.99, abs(seam)) * (1.0 - max(n.y, 0.0));
        let variation = sin(p.x * 1.52 - p.z * 1.36 + p.y * 0.51);
        return vec3<f32>(1.0 + tune.z * (variation * 0.12 - chisel * 0.14));
    }
    if (material == 2u) {
        let skew = select(-0.42, 0.42, n.x < 0.0);
        let band = q.y + q.x * skew;
        let row = floor(band);
        let z = fract(q.z + 0.5 * fract(row * 0.5));
        let e = min(min(z, 1.0 - z), fract(band) * 1.6);
        let face = smoothstep(cw * 0.25, cw * 0.9, e);
        let dome = 0.97 + 0.03 * sin(z * 3.14159) * sin(fract(band) * 3.14159);
        let glaze = 0.98 + 0.02 * sin(row * 2.37 + q.z * 1.1);
        return vec3<f32>(mix(1.0 - tune.z * 0.64, 1.0, face) * dome * glaze);
    }
    if (material == 9u && n.y > 0.45) {
        let row = floor(q.z);
        let off = 0.5 * fract(row * 0.5 + 0.13);
        let xz = vec2<f32>(q.x + off, q.z);
        let cell = floor(xz);
        let rounded = abs(fract(xz) - vec2<f32>(0.5)) - vec2<f32>(0.34, 0.33);
        let edge = 0.13 - length(max(rounded, vec2<f32>(0.0))) - min(max(rounded.x, rounded.y), 0.0);
        let face = smoothstep(0.0, cw * 0.43, edge);
        let h1 = fract(sin(dot(cell, vec2<f32>(127.1, 311.7))) * 43758.5453);
        let h2 = fract(sin(dot(cell, vec2<f32>(269.5, 183.3))) * 43758.5453);
        let val = 0.92 + 0.08 * h1;
        let warm = 0.89 + 0.19 * h2;
        let joint = vec3<f32>(0.52, 0.50, 0.48);
        let stone = vec3<f32>(val * warm, val * (0.94 + 0.07 * h2), val * (0.88 + 0.13 * h1));
        return mix(joint, stone, face);
    }
    if (material == 10u) {
        let stripe = smoothstep(0.46, 0.54, fract(q.x));
        let weave = 0.97 + 0.03 * cos(q.z * 62.0) * cos(q.x * 78.0);
        let red = vec3<f32>(0.92, 0.031, 0.023) * weave;
        let cream = vec3<f32>(0.96, 0.93, 0.84) * weave;
        return mix(red, cream, stripe);
    }
    if (material == 7u) {
        let chev = fract(q.z * 3.4 + abs(fract(q.x * 1.6) - 0.5) * 0.8);
        let tread = smoothstep(0.35, 0.65, chev);
        let base = mix(1.0 - tune.z * 0.18, 1.0, tread);
        return vec3<f32>(base);
    }
    if (material == 8u) {
        let h = fract(sin(dot(floor(q.xz * 2.0), vec2<f32>(127.1, 311.7))) * 43758.5453);
        let quartz = fract(sin(dot(floor(p.xz*89.0),vec2<f32>(71.31,13.07)))*418.12);
        let grain = 0.80 + 0.11*h + 0.16*quartz;
        return vec3<f32>(grain * 0.92, grain * 0.91, grain * 0.90);
    }
    return vec3<f32>(1.0);
}
