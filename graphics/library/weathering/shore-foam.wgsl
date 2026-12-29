// Return the fraction of breaking foam from water depth, wave compression
// and two independently scrolling noise values. Distances are metres.
fn shoreFoam(depth: f32, compression: f32, travel: f32, broad: f32, fine: f32) -> f32 {
    let shallows = 1.0-smoothstep(0.03,1.6,depth);
    let wash = 0.5+0.5*cos(depth*7.9-travel+broad*3.14);
    let breaker = smoothstep(0.25,0.9,compression);
    let air = max(shallows*mix(0.41,1.0,wash),breaker);
    let cells = smoothstep(0.06,0.38,air*1.2 - mix(broad,fine,0.66));
    return cells*smoothstep(0.0,0.026,depth);
}
