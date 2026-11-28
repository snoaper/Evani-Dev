// evani.shader.rc.stone.broken
// The stone recipe's broken piece (variant 12: the medium rocks' broken
// rock; Asset Studio column 23, Evani.commons column 90). Its stand-in is
// rc_stone_broken_stub.wgsl. It is a part of its own (`stone-broken`,
// feature `recipe-stone-broken`), so a game that doesn't list it never
// downloads it. Moved out of rc_stone.wgsl unchanged from Evani.commons
// column 90 round 1 (46f05a72), where variant 12 shared one function with
// the pebbles' water-worn variant 11 (the `v12` terms below are that
// sharing, kept so the arithmetic is the round's own). The water-worn paint
// here is the one the medium rocks were scored with; the pebbles' own has
// moved on since, in rc_stone_worn.wgsl.

// The grains' dark (B) and pale (C) masks at a grain's id u and the local
// share d.
fn rc_stone_bc(b: RecBlock, u: f32, d: f32) -> vec2f {
    return vec2f(step(u, b.nb.x * .5 * d), step(1. - b.nb.y * .4 * d, u));
}

// The relief's height (0..1) at grain scale s (100-1000 per m): a soft sand
// grain at two scales, each turned off the noise's grid (no maze), over
// broad dimples about 2 cm across.
fn rc_stone_bh(b: RecBlock, w: vec3f, s: f32) -> f32 {
    let q = w * s;
    return rc_stone_wn(b, vec3f(q.x + q.z, q.y - q.x, q.z + q.y) * .45, 99u) * .5 + rc_stone_wn(b, vec3f(q.y - q.z, q.x + q.y, q.z - q.x) * 1.1, 95u) * .38 + rc_stone_wn(b, w * 45., 80u) * .12 - .5 * smoothstep(.8, .88, rc_stone_wn(b, w * 420., 74u));
}

// Hash a's low three bytes as a random tilt, -.5 .. .5 an axis.
fn rc_stone_b3(a: u32) -> vec3f {
    return vec3f(vec3u(a, a >> 8u, a >> 16u) & vec3u(255u)) / 255. - .5;
}

// The water-worn stone as variant 12 draws it, in 3D over the world
// position: a two-scale cloud (pale towards C by number 6, darker towards B),
// a tone variation (number 8), a fine foliation stretched three times as far
// as the pebbles' (number 9) with pale ribbons and dark layers at the cloud's
// two extremes, grains at number 3's scale (dark B share number 4, pale C
// number 5) in their own shades, a mid-scale tone, pale mineral traces and
// sparse pores, and a wandering, fading seam (C, number 1 its width, number 2
// per m). k fades the fine detail; s is the grain scale. t: each grain's
// face tilt.
fn rc_stone_bw(b:RecBlock,w:vec3f,k:f32,s:f32)->RcWorn{
    let q=w*s;
    let dv=rc_stone_wd(b);
    let v12=f32(b.variant/12u);
    let wm=w+dv*dot(w,dv)*(4.+8.*v12)*b.nc.y;
    let m=rc_stone_wn(b,wm*7.,90u)*.6+rc_stone_wn(b,wm*19.,91u)*.4;
    var c=mix(b.col_a,b.col_c,smoothstep(.45,.75,m)*b.nb.z);
    c=mix(c,b.col_b,smoothstep(.6,.85,1.-m)*b.nb.z*.4);
    c*=1.+(rc_stone_wn(b,w*22.+m,89u)-.5)*.8*b.nc.x;
    c*=1.+(rc_stone_wn(b,w*9.+dv*dot(w,dv)*260.,84u)-.5)*.4*b.nc.y*k;
    // Its foliation's pale ribbons and dark layers.
    c=mix(c,select(b.col_b,b.col_c,m>.5),smoothstep(.18,.25,abs(m-.5))*b.nc.y*v12*.45);
    let g=rc_stone_wn(b,q*3.1,96u);
    let p=q*.6;
    let qw=q+(vec3f(rc_stone_wn(b,p,86u),rc_stone_wn(b,p,87u),rc_stone_wn(b,p,88u))-.5)*.7;
    let x=rc_stone_x3(qw,b.seed+92u,.35);
    let ua=rc_u01(rc_pcg(x.a^45u));
    // The grains gather: their shares swell and thin over a few centimetres.
    let d=.35+1.3*rc_stone_wn(b,w*23.,94u);
    let mk=mix(rc_stone_bc(b,rc_u01(rc_pcg(x.b^45u)),d),rc_stone_bc(b,ua,d),.5+.5*smoothstep(0.,.15,x.gap));
    let sh=.8+.4*fract(ua*13.);
    c=mix(c,b.col_b*sh,mix(b.nb.x*.5,mk.x,k)*.7);
    c=mix(c,b.col_c*sh,mix(b.nb.y*.4,mk.y,k)*.7);
    c*=1.-(.1-.2*fract(ua*7.)+.2*b.nb.w*(1.-smoothstep(0.,.08,x.gap)))*k;
    // Mid-scale tone (3-8 mm), pale mineral traces and sparse pores.
    let n2=rc_stone_wn(b,w*170.,79u);
    let wp=smoothstep(.52,.6,rc_stone_wn(b,w*32.+n2*.4,78u)*.7+rc_stone_wn(b,w*95.,77u)*.3);
    let tr=smoothstep(.76,.84,rc_stone_wn(b,vec3f(w.x+w.z,w.y-w.x,w.z+w.y)*110.+n2*.5,76u))*smoothstep(.45,.7,rc_stone_wn(b,w*14.,75u));
    c*=(1.+(n2-.5)*.55*k)*(1.-.28*wp*(1.-v12))*(1.-.35*smoothstep(.8,.88,rc_stone_wn(b,w*420.,74u))*k);
    c=mix(c,b.col_c,tr*min(.04+b.nb.y,.18)*k);
    // The seam, wandering and fading along its length.
    let wd=.12*b.na.y*(.3+1.4*rc_stone_wn(b,w*13.,83u));
    let v=(1.-smoothstep(wd*.3,wd,abs(fract(dot(w,dv)*rc_range(b.na.z,1.,50.)+(m-.5)*(.4-.3*v12)+(rc_stone_wn(b,w*30.,82u)-.5)*.14)-.5)))*smoothstep(.25,.45,rc_stone_wn(b,w*8.,98u))*step(.001,b.na.y)*k*(1.-.55*v12*m);
    // Each grain's face tilted its own way, a little domed.
    return RcWorn(mix(c,b.col_c*(.85+.3*g),v*.8),(rc_stone_b3(x.a>>3u)*.25+(qw-x.c)*.1)*k);
}

// Broken rock (variant 12) at world point w: the water-worn stone above
// (k the grain's fade, s its scale) and, where number 8 is above 0 (the
// vein quartz), crystal chips about 1.4 cm across, each its own shade and
// crisp-edged, each shaded across its face its own way (a fracture face
// catching the light); a smoky cloud of B read at each chip's centre a few
// centimetres under the surface (so it shifts with the view, fv), a white
// break on a quarter of the chips' borders; and two crossing families of
// thin iron seams of C (each 6 cm block shifting them up to 5 mm: angular
// jogs, gaps along them), a faint ochre soak a few millimetres out and the
// crack itself dark (number 8 their strength).
fn rc_stone_bk(b: RecBlock, w: vec3f, k: f32, s: f32, fv: vec3f) -> RcWorn {
    var ww = rc_stone_bw(b, w, k, s);
    if (b.nc.x > 0.) {
        let p=w*70.+rc_stone_wn(b,w*12.,36u)*1.2;
        let cx=rc_stone_x3(p,b.seed+39u,.5);
        let t=(.82+.36*rc_u01(rc_pcg(cx.a^7u)))*(1.+dot(p-cx.c,rc_stone_b3(cx.a>>4u))*.7);
        let n=rc_stone_wn(b,cx.c*.07-fv*.03,34u)*.55+rc_stone_wn(b,w*16.,35u)*.3+t*.2;
        let m=smoothstep(.66,.8,n);
        let wa=mix(b.col_a,vec3f(dot(b.col_a,vec3f(.3,.45,.25))),.45);
        var c=mix(wa*t,b.col_b*t,m)*(.82+.36*rc_stone_wn(b,w*400.,31u));
        c=mix(c,wa*1.3,(1.-smoothstep(0.,.04,cx.gap))*f32((rc_pcg(cx.a^cx.b)>>30u)==0u)*k);
        let wj=w+rc_stone_b3(rc_hash3(vec3i(floor(w*16.)),b.seed+44u))*.01;
        let d=min(abs(rc_stone_wn(b,vec3f(wj.x,wj.y*3.+wj.x,wj.z)*3.+rc_stone_wn(b,w*14.,37u)*.3,38u)-.5),abs(rc_stone_wn(b,vec3f(wj.x-wj.y*2.,wj.y,wj.z+wj.x)*3.,39u)-.5));
        let r=.0025+.0025*rc_stone_wn(b,w*25.,32u);
        let kk=smoothstep(.25,.5,rc_stone_wn(b,w*7.,33u))*b.nc.x*smoothstep(.3,.42,rc_stone_wn(b,w*10.,42u))*(.4+1.2*rc_stone_wn(b,w*90.,43u));
        ww.c=mix(c,b.col_c*1.2,(1.-smoothstep(r,r*10.,d))*kk*.45);
        ww.c=mix(ww.c,b.col_c*(.4+.6*smoothstep(r*.3,r,d)),kk*(1.-smoothstep(r,r*2.,d)));
    }
    return ww;
}

// Its normal: n tilted by the relief (number 7, about .6 mm at 1) and each
// grain's own tilt bt, in tangents t, faded by kw and near the camera by nr.
fn rc_stone_bn(b: RecBlock, n: vec3f, t: mat2x3<f32>, w: vec3f, ws: f32, kw: f32, bt: vec3f, nr: f32) -> vec3f {
    let e = .25 / ws;
    let h = rc_stone_bh(b, w, ws);
    return rc_bump(n, t, ((vec2f(rc_stone_bh(b, w + t[0] * e, ws), rc_stone_bh(b, w + t[1] * e, ws)) - h) * (6e-4 / e) * kw - bt * t) * b.nb.w * nr);
}
