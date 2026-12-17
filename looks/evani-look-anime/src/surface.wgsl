// Smooth, non-periodic patches for broad cel shapes and the edges of clouds.
fn anime_hash(p: vec2<f32>) -> f32 {
    let v = fract(p.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let q = v + dot(v, v.yzx + vec3<f32>(33.33));
    return fract((q.x + q.y) * q.z);
}
fn anime_patch(uv: vec2<f32>) -> f32 {
    let p = floor(uv);
    let t = fract(uv);
    let f = t * t * (3.0 - 2.0 * t);
    let low = mix(anime_hash(p), anime_hash(p + vec2<f32>(1.0,0.0)), f.x);
    let high = mix(anime_hash(p + vec2<f32>(0.0,1.0)), anime_hash(p + vec2<f32>(1.0,1.0)), f.x);
    return mix(low, high, f.y);
}
fn anime_sky(d: vec3<f32>) -> vec3<f32> {
    let blue = mix(vec3<f32>(0.51,0.75,1.04), vec3<f32>(0.059,0.228,0.772),
                   smoothstep(-0.04,0.425,d.y));
    // Project the whole dome onto a horizontal cloud layer. Keep a second
    // bank of cooler, flatter clouds below the sunlit, scalloped edges.
    let p = d.xz * (1.72 / max(0.11, d.y + 0.137)) + vec2<f32>(16.3,25.9);
    let drift = vec2<f32>(anime_patch(p*0.68),anime_patch(p*0.68+9.4));
    let uv = p + drift * 0.793;
    let a = anime_patch(uv) + 0.41 * anime_patch(uv*2.7+6.1);
    let b = a + 0.161 * anime_patch(uv*7.26) + 0.071 * anime_patch(uv*18.77);
    let amount = smoothstep(0.908,0.942,b);
    let shade = smoothstep(0.92,1.02,b + 0.159*(drift.x-0.44));
    let cool = mix(vec3<f32>(0.62,0.722,0.997),vec3<f32>(1.216,1.157,1.113),shade);
    let rim = 1.0 - smoothstep(0.931,0.971,b);
    let cloud = mix(cool, vec3<f32>(1.24,1.222,1.261), rim*0.83);
    return mix(blue,cloud,amount*smoothstep(-0.08,0.13,d.y));
}
fn kit_material(local_position:vec3<f32>,n:vec3<f32>,material:u32)->vec4<f32>{
    var p=local_position;
    if arrayLength(&kit_data)>0u && material!=13u {
        let shift=kit_data[0].xy;
        p+=vec3<f32>(shift.x,0.0,shift.y);
    }

    if(material==13u && length(p)>180.0){
        return vec4<f32>(anime_sky(normalize(n)),1.0);
    }
    var color=vec3<f32>(1.0);
    if(material==0u || material==1u){
        let uv = p.xz * vec2<f32>(0.43,0.57);
        let sun = anime_patch(uv) + 0.32*anime_patch(uv*3.23);
        color = mix(vec3<f32>(0.725,0.865,1.075),vec3<f32>(1.14,1.11,0.875),
                    smoothstep(0.61,0.69,sun));
    }
    if(material==0u){
        // Irregular flats with a sharp sun edge and cool small brush marks.
        let bed = anime_patch(p.xz*0.1875)+0.26*anime_patch(p.xz*1.5);
        let tuft = anime_patch(p.xz*vec2<f32>(11.5,4.0)+bed);
        let light = smoothstep(0.57,0.67,bed+tuft*0.13);
        color *= mix(vec3<f32>(0.53,0.73,1.09),vec3<f32>(1.31,1.12,0.75),light);
        color += vec3<f32>(0.48,0.37,0.22)*smoothstep(0.735,0.925,tuft);
    }
    if(material==12u && n.y>0.86){
        // Pearl paving, with rotated lozenges and a mauve mortar bed.
        let lattice=vec2<f32>(p.x+p.z,p.z-p.x)*1.5;
        let f=abs(fract(lattice)-0.5);
        let face=1.0-smoothstep(0.451,0.496,max(f.x,f.y));
        let hue=anime_hash(floor(lattice));
        color=mix(vec3<f32>(0.55,0.47,0.76),vec3<f32>(1.72,1.56,1.38)+hue*0.42,face);
    }
    if(material==3u){
        let grain = anime_patch((p.xz+vec2<f32>(0.36,0.73)*p.y)*1.25);
        let tint = mix(vec3<f32>(0.85,0.844,0.93),vec3<f32>(1.01,0.988,0.986),grain);
        color = tint * (1.0-0.094*smoothstep(0.7,0.98,n.y));
        if n.y>0.87 {
            let tile=p.xz*2.0;
            let f=abs(fract(tile)-0.5);
            let d=max(f.x,f.y)+0.32*max(0.0,f.x+f.y-0.71);
            color *= mix(vec3<f32>(1.07,0.99,1.02),vec3<f32>(0.51,0.41,0.59),smoothstep(0.45,0.51,d));
        }
    }
    if(material==5u){
        color = mix(vec3<f32>(0.893,0.809,0.826),vec3<f32>(1.308,1.382,1.735),
                    smoothstep(0.704,0.799,n.y));
    }
    if(material==6u){
        let variation = anime_patch(p.xz*1.52) + 0.29*anime_patch(p.xz*8.331);
        color = vec3<f32>(0.806,0.797,0.894) + 0.113*variation;
    }
    if(material==9u){
        color = mix(vec3<f32>(0.88,0.864,1.0),vec3<f32>(1.034,1.012,0.98),
                    smoothstep(-0.219,0.427,n.y));
    }
    if(material==10u){
        let uv = p.xz + p.y*vec2<f32>(0.817,1.44);
        let petal = anime_patch(uv*5.44) + 0.32*anime_patch(uv*11.37) + 0.22*n.y;
        color = mix(vec3<f32>(0.704,0.632,0.849),vec3<f32>(1.091,1.026,1.051),
                    smoothstep(0.51,0.591,petal));
        color += vec3<f32>(0.743,0.846,0.189) * smoothstep(1.021,1.119,petal);
    }
    if(material==11u){
        let uv=p.xz*vec2<f32>(0.633,3.713);
        let glint=anime_patch(uv) + 0.29*anime_patch(uv*3.257);
        color=mix(vec3<f32>(0.676,0.942,1.025),vec3<f32>(1.644,1.337,1.178),
                  smoothstep(0.967,1.01,glint));
    }
    return vec4<f32>(color,1.0);
}
