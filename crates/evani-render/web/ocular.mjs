// Evani.dev • transparent cornea over an opaque iris. The host provides
// the eyelid, sclera and radiance sources. Coordinates are in iris radii,
// centred on the gaze axis. No textures or additional bindings are needed.
export const ocularWGSL = /* wgsl */ `
struct EvaniCornea {
    iris: vec2f,
    reflectance: f32,
    transmission: f32,
}

// Unpolarized air to wet epithelial surface. The camera direction is
// expressed in the local tangent frame (tangent, bitangent, normal).
// k is the ratio of iris radius to corneal radius. depth is the distance
// from the anterior pole to the iris plane in the same units as uv.
fn evaniCornea(uv:vec2f, view:vec3f, k:f32, depth:f32) -> EvaniCornea {
    let air = 1.;
    let wet = 1.376;
    let c = clamp(view.z, 0., 1.);
    let t = sqrt(max(.00001, 1. - (air / wet) * (air / wet) * (1. - c*c)));
    let rs = (air*c - wet*t) / (air*c + wet*t);
    let rp = (wet*c - air*t) / (wet*c + air*t);
    let fresnel = .5 * (rs*rs + rp*rp);

    // Resolve the ray in the fixed iris plane. Its normal and the surface
    // normal agree only at the anterior pole. Sag reduces the air-to-iris
    // distance near the limbus, where the two layers meet.
    let ratio = clamp(k, .05, .92);
    let scale = min(ratio, .955 * inverseSqrt(max(1.e-7, dot(uv,uv))));
    let xy = uv * scale;
    let n = vec3f(xy, sqrt(max(.001, 1. - dot(xy,xy))));
    let u = normalize(vec3f(n.z, 0., -n.x));
    let v = cross(n,u);
    let ray = -t*n - (u*view.x + v*view.y)*(air/wet);
    let sag = (1. - n.z)/ratio;
    let axial = max(0., depth - sag);
    let distance = axial / max(.27, -ray.z);
    let inside = 1. - smoothstep(1., 1.265, length(uv));
    let point = uv + ray.xy * distance * inside;
    return EvaniCornea(point, fresnel, (1. - fresnel) * exp(-.012*distance));
}

fn evaniEyeNoise(p:vec2f) -> f32 {
    let i = floor(p);
    let g = fract(p);
    let f = g*g*(3. - 2.*g);
    let a = fract((i.x+vec4f(0.,1.,0.,1.))*.1031);
    let b = fract((i.y+vec4f(0.,0.,1.,1.))*.11369);
    let m = (a + b + .32)*(a*18.21+b*25.63+1.44);
    let h = fract(m*(a+.327*b+.81));
    return mix(mix(h.x,h.y,f.x),mix(h.z,h.w,f.x),f.y);
}

// Return unpremultiplied linear pigment and iris coverage. Width is
// the approximate pixel diameter in the refracted plane. The radial
// coordinate follows the pupil as it dilates. A circular embedding of
// the angle keeps the collarette and crypts continuous at the seam.
fn evaniIris(uv:vec2f, tint:vec3f, seed:f32, dilation:f32, width:f32) -> vec4f {
    let r = length(uv);
    let d = uv / max(.0001,r);
    let pupil = clamp(dilation,.19,.74);
    let aa = clamp(.542 * width, .008,.61);
    let u = clamp((r-pupil)/(1.-pupil),0.,1.);
    let offset = vec2f(seed*37.23,seed*19.53);
    let crypt = evaniEyeNoise(6.1*d + u*1.91 + offset);
    let fold = evaniEyeNoise(17.7*d + vec2f(u*1.54,-u*2.02) + offset.yx);
    let fibre = evaniEyeNoise(41.2*d + vec2f(crypt*4.,u*2.83) + offset);
    let collarette = .277 + .227*(crypt-.5) + .11*(fold-.5);
    let ridge = exp(-106.*(u-collarette)*(u-collarette));
    let near = 1. - smoothstep(.014,.066,width);
    let detail = 1. - smoothstep(.048,.211,width);
    let contraction = .5 + .5*cos(u*88. + crypt*4.);
    let irisLight = .874 - .284*uv.y
        + detail*(.271*(fold-.5)+.322*(crypt-.5))
        + near*(.43*(fibre-.5)-.094*contraction*smoothstep(.57,.88,u));
    let limbus = 1. - .787*smoothstep(.759,.987,r);
    let col = tint*max(.185,irisLight) + vec3f(.042,.023,.007)*ridge*(.55+.915*detail);
    let border = 1. - .52*exp(-304.*u*u);
    let pupilEdge = smoothstep(pupil-aa,pupil+.019+aa,r);
    let albedo = mix(vec3f(.0021,.00151,.00172),col*limbus*border,pupilEdge);
    return vec4f(albedo,1.-smoothstep(.957-aa,1.012+aa,r));
}

// A reflected area light convolved with the pixel footprint. The
// normalization holds integrated energy stable as the eye recedes.
fn evaniEyeHighlight(alignment:f32, solidAngle:f32, width:f32) -> f32 {
    let cone = max(.00001,solidAngle);
    let variance = cone + max(0.,width*width)*.041667;
    return (cone/variance)*exp((min(1.,alignment)-1.)/variance);
}
`
