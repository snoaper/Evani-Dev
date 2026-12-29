// Evani.Dev • layered skin for host-defined surfaces. Scene-linear units,
// world positions in metres. No allocations, additional bindings or textures.
// Curvature is the angular change of the smooth normal per world metre.
// Use unperturbed normals for transport and detailed normals for reflection.
export const skinWGSL = /* wgsl */ `
struct EvaniSkin {
    diffuse: vec3f,
    gloss: f32,
    environment: f32,
}

// Average a clamped cosine with a symmetric triangular kernel. Either
// side of zero the contribution lost to clipping is cubic. Beyond the
// kernel radius this exactly recovers the ordinary cosine law.
fn evaniSkinDiffuse(cosine:f32, curvature:f32) -> vec3f {
    let c = clamp(cosine, -1., 1.);
    let radius = clamp(vec3f(.038) + vec3f(.00425, .00198, .00102)
                     * max(0., curvature), vec3f(.038), vec3f(.74));
    let tail = max(vec3f(0.), 1. - abs(c) / radius);
    return vec3f(max(0., c)) + radius * tail * tail * tail / 6.;
}

// Height-correlated Smith masking, including N.L. Radiance from a unit
// source is expressed relative to a white diffuse surface at normal incidence.
fn evaniDermalLobe(alpha2:f32, nl:f32, nv:f32, nh:f32) -> f32 {
    let d = 1. - nh*nh*(1. - alpha2);
    let a = nl * sqrt(alpha2 + (1. - alpha2)*nv*nv);
    let b = nv * sqrt(alpha2 + (1. - alpha2)*nl*nl);
    return .5 * nl * alpha2 / max(.0000001, d*d*(a+b));
}

// Small saturated patches intersecting the air interface share a second
// lobe. Surface occlusion applies more strongly to specular transport.
fn evaniSkin(n:vec3f, smoothNormal:vec3f, v:vec3f, l:vec3f,
             roughness:f32, oil:f32, curvature:f32, variance:f32, access:f32) -> EvaniSkin {
    let nv = clamp(dot(n,v), .001, 1.);
    let nl = clamp(dot(n,l), 0., 1.);
    let h = (v+l) * inverseSqrt(max(.000001, dot(v+l,v+l)));
    let nh = clamp(dot(n,h), 0., 1.);
    let vh = clamp(dot(v,h), 0., 1.);
    let r = clamp(roughness, .25, .88);
    let weight = mix(.087, .30, clamp(oil,0.,1.));
    let filterWidth = clamp(variance, 0., .25);
    let broad = min(1., pow(min(1., r+.085),4.)+filterWidth);
    let narrow = min(1., pow(max(.23,r*.733),4.)+filterWidth);
    let top = evaniDermalLobe(narrow, nl, nv, nh);
    let base = evaniDermalLobe(broad, nl, nv, nh);
    // Air to stratum corneum at IOR 1.40. At grazing angles the
    // micro-relief masks surface reflections inside deep creases.
    let mask = smoothstep(.34, .965, access);
    let fresnel = .02778 + .97222*pow(1.-vh,5.);
    let flux = mix(base,top,weight)*fresnel;
    let gloss = flux / (1. + .17*flux) * mask * mix(.14,1.,smoothstep(.022,.24,nv));
    let env = .02778 + (.58-.40*r)*pow(1.-nv,5.);
    let ambient = env*(.96-.39*r*r)*mask;
    let tissue = evaniSkinDiffuse(dot(smoothNormal,l), curvature);
    // A wide lobe through tissue plus a small surface contribution
    // preserves the relief of the pores under direct illumination.
    let diffuse = mix(tissue, vec3f(nl), .135) * (1.-min(.24,fresnel));
    return EvaniSkin(diffuse,gloss,ambient);
}
`
