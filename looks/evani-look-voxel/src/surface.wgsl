// Both forward and shadow passes use this module. Distances come from the
// eye supplied by the look, so far detail needs no derivatives or frame data.
fn ember_hash(q: vec2<f32>) -> f32 {
    let v = fract(vec3<f32>(q.xyx) * vec3<f32>(0.1031,0.1030,0.0973));
    let b = v + dot(v, v.yzx + 33.33);
    return fract((b.x+b.y)*b.z);
}

fn ember_cloud(q:vec2<f32>) -> f32 {
    let i = floor(q);
    let f = smoothstep(vec2<f32>(0.0),vec2<f32>(1.0),fract(q));
    let a = mix(ember_hash(i),ember_hash(i+vec2<f32>(1.0,0.0)),f.x);
    let b = mix(ember_hash(i+vec2<f32>(0.0,1.0)),ember_hash(i+1.0),f.x);
    return mix(a,b,f.y);
}

fn ember_sky(dir:vec3<f32>) -> vec3<f32> {
    let sun = normalize(vec3<f32>(-0.52,0.13,0.84));
    let ray = length(dir-sun);
    let h = max(0.0,dir.y);
    let apricot = vec3<f32>(0.97,0.51,0.32);
    let violet = vec3<f32>(0.205,0.172,0.387);
    var sky = mix(apricot,violet,smoothstep(0.025,0.38,h));
    sky = mix(sky,vec3<f32>(0.055,0.096,0.246),smoothstep(0.32,0.9,h));
    // Terraced cloud banks. Quantise direction before sampling so both the
    // copper underside and the sun-facing edge break into little steps.
    let cell = floor(dir*170.0)/170.0;
    let q = vec2<f32>(cell.x-cell.z*0.84,cell.y)*vec2<f32>(5.6,22.0);
    let mass = ember_cloud(q)+0.4*ember_cloud(q*2.3)+0.15*ember_cloud(q*5.0);
    let cloud = mix(vec3<f32>(0.83,0.325,0.234),vec3<f32>(1.0,0.684,0.477),step(0.975,mass));
    sky = mix(sky,cloud,step(0.85,mass)*0.74*smoothstep(0.015,0.1,h));
    sky += vec3<f32>(0.56,0.30,0.083) * exp(-ray*5.3);
    sky += vec3<f32>(0.8,0.50,0.16) * exp(-ray*21.0);
    sky = mix(sky,vec3<f32>(1.48,1.32,0.88),1.0-step(0.033,length(cell-sun)));
    // Mist uses the catalogue quartz ramp, not white.
    return sky / vec3<f32>(0.571,0.509,0.584);
}

// In the shared mesh path the material hook multiplies albedo. Project
// nearest-source falloff onto the lit face, including its facing normal.
fn ember_lamps(p:vec3<f32>, n:vec3<f32>) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    for(var i=1u; i<8u; i+=1u) {
        let lamp = kit_data[i];
        let delta = lamp.xyz-p;
        let d2 = dot(delta,delta);
        if d2 < lamp.w*lamp.w {
            let d = sqrt(d2);
            let u = 1.0-d/abs(lamp.w);
            let facing = 0.19+0.81*max(0.0,dot(n,delta)/max(d,0.01));
            let hue = select(vec3<f32>(2.6,1.08,0.22),vec3<f32>(0.1,1.25,1.83),lamp.w<0.0);
            light += hue*facing*u*(0.1+0.9*u);
        }
    }
    return min(light,vec3<f32>(2.72,1.7,1.9));
}

fn kit_material(local_position:vec3<f32>,n:vec3<f32>,material:u32)->vec4<f32> {
    var p=local_position;
    if arrayLength(&kit_data)>8u && material!=13u {
        let shift=kit_data[8].xy;
        p+=vec3<f32>(shift.x,0.0,shift.y);
    }

    let ray = local_position-kit_data[0].xyz;
    let dist = max(0.1,length(ray));
    if material==13u {
        if length(p)>180.0 { return vec4<f32>(ember_sky(ray/dist),1.0); }
        return vec4<f32>(1.0);
    }
    if material==14u {
        return vec4<f32>(1.52,1.47,1.04,1.0);
    }

    let a=abs(n);
    var uv=select(p.xy,p.xz,a.y>a.z);
    if a.x>max(a.z,a.y) { uv=p.zy; }
    let fine = material==5u || material==9u || material==15u || material==7u;
    let large = material==0u || material==12u || material==6u || material==11u;
    let size = select(select(0.25,1.0,large),0.0625,fine);
    let cell = uv/size;
    let f = fract(cell);
    let px = 685.0 / dist;
    let fade = smoothstep(1.0,2.5,size*px);
    let micro = smoothstep(1.0,2.5,px/16.0);
    let offset = vec2<f32>(f.x,1.0-f.y);
    let line = select(0.125,0.0625,large);
    let upper = 1.0-step(line,min(offset.x,offset.y));
    let lower = step(1.0-line,max(offset.x,offset.y));
    let grain = ember_hash(floor(cell))-0.5;
    var tone = grain*select(0.40,0.5,large)*fade;
    if !fine {
        let edge = select(0.30,0.60,large)*upper-select(0.90,1.20,large)*lower;
        tone += edge*smoothstep(1.0,2.5,px*size*line);
    }
    if large {
        let pix = floor(uv*16.0);
        let fleck = ember_hash(pix);
        let mottle = ember_hash(floor(pix/4.0));
        if material==0u {
            // Olive turf with clustered tips and a band of earth at the riser.
            tone += (0.50*(mottle-0.5)+0.48*(fleck-0.5))*micro;
            if a.y<0.1 { tone-=0.46; }
        } else if material==11u {
            let ripple = ember_hash(floor(pix/vec2<f32>(7.0,1.0)));
            tone += (step(0.83,ripple)*0.65-0.17+0.21*(fleck-0.5))*micro;
        } else {
            // Staggered mauve setts, with a warmer exposed top edge.
            let paver = pix+vec2<f32>(4.0*(floor(pix.y/4.0)%2.0),0.0);
            let brick = paver/vec2<f32>(8.0,4.0);
            let joint = select(0.0,1.0,fract(brick.y)<0.2 || fract(brick.x)<0.1);
            tone += ((ember_hash(floor(brick))-0.5)*0.55+0.4*(fleck-0.5)-0.44*joint)*micro;
        }
    }
    // Warm highlights and plum shadows follow the block's four-step ramp.
    var rgb = mix(vec3<f32>(0.55,0.63,0.78),vec3<f32>(1.0),clamp(tone+1.0,0.0,1.0));
    rgb += vec3<f32>(0.54,0.39,0.23)*max(tone,0.0);
    if a.y>0.96 && (material==6u || material==3u || material==12u) {
        let blocks=p.xz*vec2<f32>(2.0,4.0);
        let row=vec2<f32>(blocks.x+0.5*(floor(blocks.y)%2.0),blocks.y);
        let w=fract(row);
        let rock=ember_hash(floor(row));
        let face=smoothstep(0.0,0.072,min(w.x,w.y));
        let lip=1.0-smoothstep(0.91,1.0,max(w.x,w.y));
        let palette=mix(vec3<f32>(0.52,0.57,0.77),vec3<f32>(1.38,1.08,0.92),rock);
        rgb *= mix(vec3<f32>(1.0),palette*(0.62+0.48*face+0.12*(1.0-lip)),smoothstep(2.0,16.0,px));
    }
    rgb *= vec3<f32>(1.0)+ember_lamps(local_position,n);
    return vec4<f32>(rgb,1.0);
}
