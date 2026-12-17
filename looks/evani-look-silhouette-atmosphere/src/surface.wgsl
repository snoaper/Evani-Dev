// Only world coordinates are used here, including in the shadow pass.
fn mist_hash(p: vec2<f32>) -> f32 {
    let a = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let b = a + dot(a, a.yzx + vec3<f32>(33.33));
    return fract((b.x + b.y) * b.z);
}

fn mist_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let r = fract(p);
    let u = r * r * (vec2<f32>(3.0) - 2.0 * r);
    let low = mix(mist_hash(i), mist_hash(i + vec2<f32>(1.0, 0.0)), u.x);
    let high = mix(mist_hash(i + vec2<f32>(0.0, 1.0)), mist_hash(i + vec2<f32>(1.0)), u.x);
    return mix(low, high, u.y);
}

fn mist_sky(d: vec3<f32>) -> vec3<f32> {
    let sun = max(0.0, dot(d, normalize(vec3<f32>(-0.21, 0.108, 1.0))));
    let clouds = mist_noise(d.xy * vec2<f32>(6.2, 15.0) + d.z * 3.0);
    let bank = 0.145 + (0.50 + 0.15 * clouds) * exp(-abs(d.y) * 4.7);
    let haze = bank + 0.45 * pow(sun, 14.0) + 0.80 * pow(sun, 100.0);
    return vec3<f32>(haze) + vec3<f32>(0.05, 0.022, 0.0) * sun;
}

// A long broken streak and a short diffuse pool at a light's foot.
// Records pack source x,z and the direction of falloff, both in world space.
fn mist_streak(p: vec2<f32>, source: vec4<f32>, width: f32, reach: f32) -> f32 {
    let q = p - source.xy;
    let along = dot(q, source.zw);
    let side = dot(q, vec2<f32>(source.w, -source.z));
    let spread = width * (1.0 + 0.8 * clamp(along / reach, 0.0, 1.0));
    let stripe = exp(-side * side / (spread * spread));
    let falloff = smoothstep(-0.45, 0.15, along) * (1.0 - smoothstep(0.15, reach, along));
    return stripe * falloff + 0.18 * exp(-dot(q,q) / (width * width * 8.0));
}

fn mist_wet(p: vec3<f32>, plaza: bool) -> vec3<f32> {
    let q = p.xz;
    let tide = mist_noise(q * vec2<f32>(0.6, 0.39));
    let grain = mist_noise(q * vec2<f32>(5.7, 11.6) + tide);
    let wavering = 0.12 * (grain - 0.5) + 0.21 * (tide - 0.5);
    let broken = smoothstep(0.18, 0.88, 0.65 * grain + 0.35 * tide);
    let offset = q + vec2<f32>(wavering, 0.0);
    var amber = 0.0;
    var sky = 0.0;
    if (plaza) {
        let lamp = kit_data[4];
        amber = 10.0 * mist_streak(offset, vec4<f32>(lamp.xy, 0.0, -1.0), 0.18, 5.2);
        // Doorways are supplied by the actual world's building list.
        for (var i = 0u; i < u32(lamp.w); i++) {
            amber += 7.4 * mist_streak(offset, kit_data[5u + i], 0.43, 6.4);
        }
        let cobble = mist_hash(floor(q * vec2<f32>(2.0, 3.1)));
        sky = (0.21 + 0.66 * broken + 0.43 * tide) * (0.68 + 0.48 * cobble);
        amber *= 0.24 + 1.16 * broken;
    } else {
        // Long, gently meandering patches of sky on the asphalt. No
        // repeated cross-track bands, even where the car turns around.
        let u = q.x + 0.069 * q.y + 0.67 * sin(0.33 * q.y) + wavering;
        let ribbons = mist_noise(vec2<f32>(u * 1.54, q.y * 0.34));
        let scratches = mist_noise(vec2<f32>(u * 8.3, q.y * 0.85));
        sky = 0.18 + 0.64 * scratches + 4.4 * pow(ribbons, 3.0) * (0.40 + 0.94 * broken);
        if (kit_data[4].z > 0.5) {
            for (var i = 0u; i < 4u; i++) {
                amber += 4.2 * mist_streak(offset, kit_data[i], 0.088, 2.66);
            }
            amber *= 0.23 + broken;
        }
    }
    return vec3<f32>(sky) + vec3<f32>(1.12, 0.76, 0.45) * amber;
}

// Eye follows the active RenderWorld. Its record follows the existing list
// of buildings. The road strip, when present, is a loop of paired shoulders.
fn mist_eye() -> vec4<f32> {
    return kit_data[5u + u32(kit_data[4].w)];
}
fn mist_crossfall(q: vec2<f32>) -> f32 {
    let count = u32(mist_eye().w);
    if (count < 2u) { return 0.0; }
    let base_index = 6u + u32(kit_data[4].w);
    var closest = 1e6;
    var signed_distance = 0.0;
    var a = kit_data[base_index + count - 1u];
    for (var k = 0u; k < count; k++) {
        let b = kit_data[base_index + k];
        let axis = b.xy - a.xy;
        let t = clamp(dot(q - a.xy, axis) / max(dot(axis, axis), 0.00001), 0.0, 1.0);
        let delta = q - mix(a.xy,b.xy,t);
        let d = dot(delta,delta);
        if (d < closest) {
            closest = d;
            signed_distance = dot(delta, mix(a.zw,b.zw,t));
        }
        a = b;
    }
    return signed_distance;
}
fn mist_bend(p: vec3<f32>, eye: vec3<f32>) -> vec3<f32> {
    let q = p.xz;
    let incident = normalize(p - eye);
    let sideways = mist_crossfall(q);
    let track = q.y + q.x * 0.25;
    let grain = mist_noise(q * vec2<f32>(51.3,36.4));
    let water = mist_noise(vec2<f32>(sideways * 3.17, track * 1.83));
    let pebbles = mist_noise(q * 22.6 + 0.47 * water);
    let s = sideways + 0.075 * (water-0.5) + 0.033 * (pebbles-0.5);
    let wash = mist_noise(vec2<f32>(s * 1.45,track * 0.61));
    let grooves = mist_noise(vec2<f32>(s * 14.8,track * 1.13));
    let narrow = mist_noise(vec2<f32>(s * 36.0,track * 2.85));
    let wet = 0.09 + 0.54 * wash + 0.18 * grooves + 0.14 * narrow + 0.11 * grain;
    let ripple = (grooves - 0.5) * 0.038 + (water - 0.5) * 0.068 + 0.027 * (pebbles - 0.5);
    let normal = normalize(vec3<f32>(ripple,1.0,0.041 * (narrow - 0.5)));
    let bounced = reflect(incident, normal);
    let sky_arc = max(dot(bounced, normalize(vec3<f32>(0.034,0.074,1.0))),0.0);
    let fresnel = pow(1.0 - clamp(abs(incident.y),0.0,1.0),5.0);
    let pool = exp(-1.28 * (s + 1.67) * (s + 1.67));
    let tire = abs(s) - 0.584;
    let rut = exp(-22.0 * tire * tire);
    let glint = pow(sky_arc, 94.0) * (0.32 + 0.68 * smoothstep(0.26,0.84,wet));
    let shadow = 1.0 - 0.72 * smoothstep(1.93,2.77,abs(s));
    let glimmer = 0.17 + wet * wet * (0.51 + 0.54 * grooves + 0.31 * rut);
    let sheen = (1.81 * wet + 31.0 * glint + 4.7 * pool * wet) * fresnel;
    var sky = (glimmer + sheen) * shadow;
    var amber = 0.0;
    if (kit_data[4].z > 0.5) {
        var rear = vec2<f32>(0.0);
        let direction = kit_data[0].zw;
        for (var i = 0u; i < 4u; i++) {
            let lens = kit_data[i];
            rear += 0.25 * lens.xy;
            let ray = eye.xz - lens.xy;
            let towards = ray / max(length(ray),0.001);
            let backlight = smoothstep(0.1,0.91,dot(towards,lens.zw));
            let source = vec4<f32>(lens.xy,towards);
            let sample_at = q + vec2<f32>(ripple,0.017*(water - 0.5));
            let core = mist_streak(sample_at,source,0.023,2.41);
            let halo = mist_streak(sample_at,source,0.091,2.75);
            amber += backlight * (2.31 * core + 0.52 * halo) * wet * (0.37 + pebbles);
        }
        let from_rear = q - rear;
        let along = dot(from_rear,direction);
        let across = dot(from_rear,vec2<f32>(direction.y,-direction.x));
        let footprint = vec2<f32>(across/0.85,(along+1.05)/1.58);
        sky *= 0.14 + 0.86 * smoothstep(0.36,1.47,dot(footprint,footprint));
    }
    return vec3<f32>(0.955,0.988,1.02)*sky + vec3<f32>(1.16,0.82,0.58)*amber;
}

fn mist_overcast(d:vec3<f32>) -> vec3<f32> {
    let head = normalize(vec3<f32>(0.034,0.071,1.0));
    let sun = max(0.0,dot(d,head));
    let high = mist_noise(d.xy*vec2<f32>(6.14,9.3)+d.z*3.1);
    let low = mist_noise(d.xy*vec2<f32>(17.9,27.8)+d.z*4.8);
    let clouds = 0.73*high + 0.27*low;
    let gap = exp(-4.7*abs(d.y));
    let radiance = 0.052 + gap*(0.21+0.29*clouds) + 0.41*pow(sun,15.0) + 0.98*pow(sun,76.0);
    return vec3<f32>(1.013,1.001,1.012)*radiance;
}

fn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> {
    let eye = mist_eye();
    let terrain_uv=p.xz-kit_data[4].xy+vec2<f32>(10.95,29.0);
    if material==0u {
        let shade=mist_noise(terrain_uv*0.52)+0.4*mist_noise(terrain_uv*3.4);
        return vec4<f32>(vec3<f32>(0.6+0.6*shade+0.8*max(n.y,0.0)),1.0);
    }
    if ((material==3u || material==12u) && n.y>0.81) {
        // A broken pool of sky light tracks the viewer on wet setts.
        let ground=terrain_uv;
        let uv=ground*vec2<f32>(1.75,3.0);
        let cell=vec2<f32>(uv.x+0.5*(floor(uv.y)%2.0),uv.y);
        let f=abs(fract(cell)-0.5);
        let joint=1.0-smoothstep(0.438,0.495,max(f.x,f.y));
        let wet=mist_noise(ground*0.43)+mist_noise(ground*vec2<f32>(2.0,8.0))*0.31;
        let spec=pow(1.0-clamp(abs(normalize(p-eye.xyz).y),0.0,1.0),3.0);
        return vec4<f32>(vec3<f32>(0.94+joint*(1.05+1.57*wet+spec*wet*wet*6.0)),1.0);
    }
    if (eye.w > 0.5) {
        if (material == 13u && length(p) > 180.0) {
            return vec4<f32>(mist_overcast(normalize(p-eye.xyz)),1.0);
        }
        if (material==6u && n.y>0.72 && (terrain_uv.x>43.0 || terrain_uv.x< -40.0 || abs(terrain_uv.y)>38.0)){
            // On the streamed highway there is no circuit spline. Project
            // the sky and the car's live light sources in the road plane.
            let v=normalize(p-eye.xyz);
            let across=mist_noise(terrain_uv*vec2<f32>(0.65,4.0));
            let pool=mist_noise(terrain_uv*0.54+across*0.24);
            let wet=smoothstep(0.26,0.71,pool+0.12*across);
            let fresnel=pow(1.0-clamp(abs(dot(v,n)),0.0,1.0),4.0);
            let sky=mist_overcast(reflect(v,n));
            var film=vec3<f32>(0.53+0.39*across)+sky*wet*fresnel*7.6;
            if kit_data[4].z>0.5 {
                for(var i=0u;i<4u;i++){
                    let lens=kit_data[i];
                    let dv=eye.xz-lens.xy;
                    let towards=dv/max(length(dv),0.001);
                    let source=vec4<f32>(lens.xy,towards);
                    let bounce=mist_streak(p.xz+(across-0.5)*0.075,source,0.055,3.8);
                    film+=vec3<f32>(3.2,2.4,1.6)*bounce*max(0.0,dot(towards,lens.zw));
                }
            }
            return vec4<f32>(film,1.0);
        }
        if (material == 6u && n.y > 0.78 && terrain_uv.y <= 21.0) {
            return vec4<f32>(mist_bend(p,eye.xyz),1.0);
        }
        // Light scattered along the sunward sightline softens distant
        // tree crowns and ridge crests without washing out nearby trunks.
        if (material == 1u || material == 2u || material == 12u) {
            let path = p - eye.xyz;
            let sunwards = max(0.0, dot(normalize(path), normalize(vec3<f32>(0.034,0.071,1.0))));
            let veil = smoothstep(13.0,46.0,length(path))*pow(sunwards,47.0);
            let mass = select(185.0,82.0,material == 12u);
            return vec4<f32>(vec3<f32>(1.0 + mass * veil),1.0);
        }
        if (material == 8u) {
            let ray = reflect(normalize(p-eye.xyz),n);
            let sheen = mist_overcast(ray);
            return vec4<f32>(0.6 + 2.67 * sheen,1.0);
        }
        if (material == 7u) {
            let ray = reflect(normalize(p-eye.xyz),n);
            let gloss = pow(max(0.0,dot(ray,normalize(vec3<f32>(0.034,0.071,1.0)))),22.0);
            return vec4<f32>(vec3<f32>(0.89 + 3.74 * gloss),1.0);
        }
    }
    if (material == 13u && length(p) > 180.0) {
        return vec4<f32>(mist_sky(normalize(n)), 1.0);
    }
    if (material == 6u && n.y > 0.78) {
        return vec4<f32>(mist_wet(p, p.z > 21.0), 1.0);
    }
    if (material == 11u && n.y > 0.78) {
        let bank = mist_noise(p.xz * vec2<f32>(0.32, 0.18));
        let ripple = mist_noise(p.xz * vec2<f32>(1.41, 5.9) + bank * 2.1);
        let flash = smoothstep(0.50, 0.88, ripple + 0.20 * (bank - 0.5));
        return vec4<f32>(vec3<f32>(0.17 + 0.37 * bank + 1.09 * flash * bank), 1.0);
    }
    // The wet hill path shares its stone with vertical masonry.
    if (material == 3u && n.y > 0.72 && p.z < 0.0) {
        let sheen = mist_noise(p.xz * vec2<f32>(4.5, 1.68));
        return vec4<f32>(vec3<f32>(0.93 + 4.73 * sheen * sheen), 1.0);
    }
    return vec4<f32>(1.0);
}
