fn stars(ray:vec3f)->vec3f{
    let p=ray.xy/(.32+ray.z)*196.;
    let cell=floor(p);
    let r=seaRnd(cell);
    let spot=length(fract(p)-.5-.6*(seaRnd(cell+37.)-.5));
    let size=max(.05,fwidth(p.x)*.8);
    let bright=step(.986,r.x)*(.25+6.*pow(r.y,9.));
    return mix(vec3f(1.,.9,.8),vec3f(.8,.9,1.1),seaRnd(cell+11.).x)*bright*(1.-smoothstep(.35*size,1.4*size,spot))*smoothstep(.02,.3,ray.z);
}
