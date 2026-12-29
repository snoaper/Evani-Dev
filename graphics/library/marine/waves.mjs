// Three-band ocean surface, metres and seconds, positive Z up.
// A small directional mode set for CPU probes and matching GPU optics.
export function swell(seed, {wind = 14.6, bearing = 138, swellHeight = 2.4,
  swellPeriod = 10.6, swellBearing = 182, chop = 1.09, modes = 16} = {}) {
  if (!Number.isInteger(seed) || !Number.isInteger(modes) || modes < 1 || modes > 128 ||
      ![wind, bearing, swellHeight, swellPeriod, swellBearing, chop].every(Number.isFinite) ||
      wind < 0 || swellHeight < 0 || swellPeriod <= 0 || chop < 0)
    throw new RangeError("Supply an integer seed, 1–128 modes and physical wave settings");
  const tau = 2 * Math.PI, g = 9.81;
  let state = seed >>> 0;
  function random() {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  }
  const rows = [];
  // Each mode packs (wave vector, angular frequency, amplitude) and
  // (phase, horizontal excursion in X and Y, surface roughness band).
  function put(k, theta, amplitude, band) {
    const x = Math.cos(theta), y = Math.sin(theta);
    const excursion = Math.min(amplitude * chop, 0.72 / (k * (3 * modes + 1)));
    rows.push(k*x, k*y, Math.sqrt(g*k), amplitude, tau*random(), x*excursion, y*excursion, band);
  }
  put((tau/swellPeriod)**2/g, swellBearing*tau/360, swellHeight/2, 0);
  const lengths = [512, 96, 16, 1.6];
  for (let b=0; b<3; b++) {
    const ratio = lengths[b] / lengths[b+1];
    for (let j=0; j<modes; j++) {
      const k = tau/lengths[b] * ratio**((j+random())/modes);
      const theta = bearing*tau/360 + (random()+random()-1)*(0.51+0.3*b);
      // Phillips spectrum integrated over a logarithmic annulus.
      const energy = wind === 0 ? 0 : 0.003 * Math.exp(-1/(k*wind*wind/g)**2) / (k*k);
      put(k, theta, Math.sqrt(2*energy*Math.log(ratio)/modes), b);
    }
  }
  const buffer = Float32Array.from(rows);
  function sample(x,y,time) {
    let dx=0, dy=0, z=0, sx=0, sy=0, velocity=0, xx=1, yy=1, xy=0;
    for (let i=0; i<buffer.length; i+=8) {
      const kx=buffer[i], ky=buffer[i+1], omega=buffer[i+2], a=buffer[i+3];
      const phase=kx*x+ky*y-omega*time+buffer[i+4];
      const c=Math.cos(phase), s=Math.sin(phase);
      dx-=buffer[i+5]*s; dy-=buffer[i+6]*s; z+=a*c;
      sx-=a*kx*s; sy-=a*ky*s; velocity+=a*omega*s;
      xx-=buffer[i+5]*kx*c; yy-=buffer[i+6]*ky*c; xy-=buffer[i+5]*ky*c;
    }
    const jacobian=xx*yy-xy*xy;
    return {dx, dy, z, velocity, jacobian,
      slopeX:(yy*sx-xy*sy)/jacobian, slopeY:(xx*sy-xy*sx)/jacobian};
  }
  function height(x,y,time) {
    let u=x, v=y;
    for (let step=0; step<12; step++) {
      const w=sample(u,v,time);
      const a=x-w.dx, b=y-w.dy;
      if (Math.abs(a-u)+Math.abs(b-v)<1e-5) return w.z;
      u=a; v=b;
    }
    return sample(u,v,time).z;
  }
  return {buffer, sample, height};
}

// Least-squares surface plane from nine pairs of waterline probes.
export function waterline(height, x, y, heading, length, beam, time) {
  if (length<=0 || beam<=0) throw new RangeError("Positive vessel dimensions required");
  const c=Math.cos(heading), s=Math.sin(heading);
  let z=0, u=0, v=0, uu=0, vv=0;
  for (let i=-4; i<=4; i++) for (const side of [-1,1]) {
    const along=i*length/10, across=side*beam*(0.425-0.012*i*i);
    const h=height(x+c*along-s*across,y+s*along+c*across,time);
    z+=h; u+=along*h; v+=across*h; uu+=along*along; vv+=across*across;
  }
  return {height:z/18, pitch:Math.atan(u/uu), roll:Math.atan(v/vv)};
}
