//! A caller's seed for code that builds from named seed constants (the mixes:
//! hundreds of `SEED ^ k` uses deep in their laying), so it can be re-seeded
//! without threading a value through every helper (DECISIONS.md "Blocks are
//! built to a seed and can be re-seeded").
//!
//! [`scoped`] runs a build with the caller's seed; inside it every constant
//! read through [`shifted`] is moved by the seed's distance from the block's
//! default. At the default the distance is 0, so the default output is the
//! same byte for byte. Deterministic: no clock, no random source; the shift
//! is this thread's and is put back when the build ends (also on a panic).

use std::cell::Cell;

thread_local! {
    static SHIFT: Cell<u32> = const { Cell::new(0) };
}

/// Puts the previous shift back when a [`scoped`] build ends.
struct Restore(u32);

impl Drop for Restore {
    fn drop(&mut self) {
        SHIFT.with(|s| s.set(self.0));
    }
}

/// Run `build` with the caller's `seed` (the block's own default is
/// `default`): every [`shifted`] constant read inside it is moved by the seed.
pub fn scoped<R>(seed: u32, default: u32, build: impl FnOnce() -> R) -> R {
    let shift = if seed == default { 0 } else { mix(seed ^ default) };
    let _restore = Restore(SHIFT.with(|s| s.replace(shift)));
    build()
}

/// A named seed constant as the current [`scoped`] build reads it: itself at
/// the default seed (and outside any scope), another number at another seed.
pub fn shifted(constant: u32) -> u32 {
    constant ^ SHIFT.with(Cell::get)
}

/// Spreads a small seed difference over every bit (never 0 for a nonzero input).
fn mix(x: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    if h == 0 { x } else { h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_seed_changes_nothing_and_another_seed_does() {
        assert_eq!(shifted(42), 42, "outside a scope");
        assert_eq!(scoped(7, 7, || shifted(42)), 42, "at the default");
        let a = scoped(8, 7, || shifted(42));
        assert_ne!(a, 42, "another seed");
        assert_eq!(scoped(8, 7, || shifted(42)), a, "the same seed twice is the same");
        assert_ne!(scoped(9, 7, || shifted(42)), a, "a third seed is a third variation");
        assert_eq!(shifted(42), 42, "put back after the build");
        let nested = scoped(8, 7, || (scoped(7, 7, || shifted(1)), shifted(1)));
        assert_eq!(nested.0, 1);
        assert_ne!(nested.1, 1, "the outer build's shift is back after an inner one");
    }
}
