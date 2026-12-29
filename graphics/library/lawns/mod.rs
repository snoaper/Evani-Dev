//! Standalone species profiles. Metres, linear RGB, and unitless artistic controls.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub name: &'static str,
    pub height: f32,
    pub width: f32,
    pub root: [f32; 3],
    pub tip: [f32; 3],
    pub lean: f32,
    pub curl: f32,
    pub clump: f32,
    pub heads: f32,
    pub dryness: f32,
    pub variation: f32,
}

mod lawn_cool;
mod lawn_meadow;
mod lawn_prairie;
mod lawn_warm;
mod lawn_wild;

pub fn profiles() -> impl Iterator<Item = &'static Profile> {
    [lawn_cool::TYPES, lawn_warm::TYPES, lawn_prairie::TYPES,
     lawn_meadow::TYPES, lawn_wild::TYPES].into_iter().flatten()
}

#[test]
fn profile_dimensions() {
    assert_eq!(profiles().count(), 27);
    for p in profiles() {
        assert!(p.height > p.width && p.width > 0.0);
        assert!(p.root.iter().chain(&p.tip).all(|x| x.is_finite()));
    }
}
