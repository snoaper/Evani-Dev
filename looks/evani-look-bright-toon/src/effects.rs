//! Small, deterministic animation profiles for styled mesh effects.

/// Brief pulse for an accent above a collectible. The phase lets a row of
/// collectibles catch the light independently.
pub fn glint(time_s: f32, phase: f32) -> f32 {
    let cycle = (time_s * 0.87 + phase).rem_euclid(1.0);
    (1.0 - (cycle - 0.4).abs() * 8.0).clamp(0.0, 1.0).powi(2)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dust {
    pub position: [f32; 3],
    pub size: f32,
    pub opacity: f32,
}

/// Follow the vehicle's heading and spread as the puff ages. Pass a phase
/// from 0 to 1 and a lateral offset from -1 to 1.
pub fn dust(position: [f32; 3], yaw: f32, speed: f32, phase: f32, lateral: f32) -> Dust {
    let age = phase.clamp(0.0, 1.0);
    let (sin, cos) = yaw.sin_cos();
    let behind = 1.10 + age * (0.25 + 0.11 * speed.abs().min(28.0));
    let spread = lateral.clamp(-1.0, 1.0) * (0.24 + 0.47 * age);
    Dust {
        position: [
            position[0] - behind * sin + spread * cos,
            position[1] + 0.11 + 0.23 * age,
            position[2] - behind * cos - spread * sin,
        ],
        size: 0.12 + 0.47 * age,
        opacity: (1.0 - age) * 0.63,
    }
}
