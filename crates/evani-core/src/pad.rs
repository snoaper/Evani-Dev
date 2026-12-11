//! Gamepad extras (README "Gamepads"). Every piece here is opt-in: a game
//! that sets nothing gets the engine's long-standing pad behaviour (hard
//! per-axis dead zone 0.15, buttons down at 0.5, 17 buttons plus button 17).
//!
//! The pieces are plain data and pure functions so they test without a
//! browser; `input.rs` wires them into [`crate::input::Input`] and
//! `web/runner.rs` feeds them from `navigator.getGamepads()`.
//!
//! * [`PadLayout`]: Xbox / PlayStation / other, read from the pad's id string.
//! * [`StickShape`]: smooth radial dead zone and response curve for a stick.
//! * [`hysteresis`]: separate press and release values for a trigger.
//! * [`Rumble`]: a vibration request the browser layer plays.
//! * [`is_blocked_error`]: the polling error that means "the host page
//!   switched gamepads off" (Permissions-Policy `gamepad=()`).

/// Which family of controller a pad is, for button pictures and words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PadLayout {
    /// No pad seen yet, or an id that says nothing.
    #[default]
    Unknown,
    /// Xbox 360 / One / Series, or any XInput pad.
    Xbox,
    /// DualShock 3/4, DualSense, or any PlayStation pad.
    PlayStation,
    /// Anything else (Switch, generic USB pads, ...).
    Other,
}

impl PadLayout {
    /// Classify a `Gamepad.id` string. Chrome reads like
    /// `"Xbox 360 Controller (XInput STANDARD GAMEPAD)"` or
    /// `"Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)"`,
    /// Firefox like `"054c-09cc-Wireless Controller"`; the vendor ids
    /// (045e Microsoft, 054c Sony) catch both.
    pub fn from_id(id: &str) -> Self {
        let id = id.trim().to_ascii_lowercase();
        if id.is_empty() {
            return Self::Unknown;
        }
        let has = |s: &str| id.contains(s);
        if has("xbox") || has("xinput") || has("045e") {
            Self::Xbox
        } else if has("playstation")
            || has("dualshock")
            || has("dualsense")
            || has("054c")
            || has("wireless controller")
        {
            Self::PlayStation
        } else {
            Self::Other
        }
    }
}

/// A pad plugged in or out, for the tick it happened in (see
/// [`crate::input::Input::pad_events`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadEventKind {
    Connected,
    Disconnected,
}

/// One connect or disconnect. `pad` is the 0-based pad index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PadEvent {
    pub pad: u8,
    pub kind: PadEventKind,
}

/// Smooth radial dead zone for a stick, read as a pair (axes 0 and 1, or 2
/// and 3). Off by default; set [`crate::input::Input::stick_shape`] to use it.
///
/// A push shorter than `inner` reads 0; from `inner` to `outer` the length
/// rises from 0 to 1 along `exponent` (1 straight, 2 gentle near the centre);
/// past `outer` it is 1. The direction is kept, so a small diagonal push
/// does not snap to a straight line as the per-axis cut does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickShape {
    /// Radius below which the stick reads 0 (0 to 0.95).
    pub inner: f32,
    /// Radius at and beyond which the stick reads full (above `inner`, at most 1).
    pub outer: f32,
    /// Response curve exponent (0.1 to 8; 1 linear).
    pub exponent: f32,
}

impl Default for StickShape {
    fn default() -> Self {
        Self { inner: 0.15, outer: 0.95, exponent: 1.0 }
    }
}

impl StickShape {
    /// Shape one stick. Not-a-number input reads as the centre.
    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        if !x.is_finite() || !y.is_finite() {
            return (0.0, 0.0);
        }
        let inner = if self.inner.is_finite() { self.inner.clamp(0.0, 0.95) } else { 0.15 };
        let outer = if self.outer.is_finite() { self.outer.clamp(inner + 0.01, 1.0) } else { 1.0 };
        let exp = if self.exponent.is_finite() { self.exponent.clamp(0.1, 8.0) } else { 1.0 };
        let m = (x * x + y * y).sqrt();
        if m <= inner || m <= f32::EPSILON {
            return (0.0, 0.0);
        }
        let t = ((m - inner) / (outer - inner)).min(1.0);
        // 1 and 2 are exact on every platform; other exponents use powf.
        let out = if exp == 1.0 {
            t
        } else if exp == 2.0 {
            t * t
        } else {
            t.powf(exp)
        };
        let k = out / m;
        (x * k, y * k)
    }
}

/// Trigger / button hysteresis: `on` stays as it was between `release` and
/// `press`; it turns on at `v >= press` and off at `v <= release`.
/// (`release` above `press` is treated as equal to `press`.)
pub fn hysteresis(on: bool, v: f32, press: f32, release: f32) -> bool {
    let release = release.min(press);
    if on { v > release } else { v >= press }
}

/// A rumble request, played by the browser layer after the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rumble {
    /// 0-based pad index.
    pub pad: u8,
    /// How long, in milliseconds, handed to the browser (0 stops the motors).
    pub duration_ms: u16,
    /// Low-frequency (strong) motor, 0 to 1.
    pub strong: f32,
    /// High-frequency (weak) motor, 0 to 1.
    pub weak: f32,
}

/// The longest rumble a request may ask for.
pub const MAX_RUMBLE_MS: u16 = 5000;

/// Whether a `getGamepads()` error name means the host page forbids
/// gamepads (`SecurityError`, from `Permissions-Policy: gamepad=()`).
pub fn is_blocked_error(name: &str) -> bool {
    name == "SecurityError"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_from_ids() {
        for (id, want) in [
            ("Xbox 360 Controller (XInput STANDARD GAMEPAD)", PadLayout::Xbox),
            ("Microsoft Xbox One pad", PadLayout::Xbox),
            ("045e-0b13-Xbox Wireless Controller", PadLayout::Xbox),
            ("Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)", PadLayout::PlayStation),
            ("054c-0ce6-DualSense Wireless Controller", PadLayout::PlayStation),
            ("PS4 DualShock", PadLayout::PlayStation),
            ("Pro Controller (STANDARD GAMEPAD Vendor: 057e Product: 2009)", PadLayout::Other),
            ("USB Gamepad", PadLayout::Other),
            ("", PadLayout::Unknown),
            ("   ", PadLayout::Unknown),
        ] {
            assert_eq!(PadLayout::from_id(id), want, "{id}");
        }
    }

    #[test]
    fn stick_shape_dead_zone_rescale_and_direction() {
        let s = StickShape { inner: 0.2, outer: 0.9, exponent: 1.0 };
        assert_eq!(s.apply(0.0, 0.0), (0.0, 0.0));
        assert_eq!(s.apply(0.1, 0.1), (0.0, 0.0), "inside the inner ring (m=0.141)");
        // Full push (and beyond the outer ring) reads length 1.
        let (x, y) = s.apply(1.0, 0.0);
        assert!((x - 1.0).abs() < 1e-6 && y == 0.0);
        let (x, y) = s.apply(0.0, -0.9);
        assert!(x == 0.0 && (y + 1.0).abs() < 1e-6, "{x} {y}");
        // Midway between the rings reads half, direction kept.
        let (x, y) = s.apply(0.55 * 0.6, 0.55 * 0.8);
        let m = (x * x + y * y).sqrt();
        assert!((m - 0.5).abs() < 1e-5, "{m}");
        assert!((x / y - 0.75).abs() < 1e-5, "direction kept: {x} {y}");
    }

    #[test]
    fn stick_shape_small_diagonal_is_not_snapped_to_an_axis() {
        // The per-axis 0.15 cut would turn (0.14, 0.4) into (0, 0.4).
        let (x, y) = StickShape { inner: 0.1, outer: 1.0, exponent: 1.0 }.apply(0.14, 0.4);
        assert!(x > 0.0 && y > 0.0 && x < y);
    }

    #[test]
    fn stick_shape_curve_and_bad_numbers() {
        let lin = StickShape { inner: 0.0, outer: 1.0, exponent: 1.0 };
        let sq = StickShape { exponent: 2.0, ..lin };
        let cube = StickShape { exponent: 3.0, ..lin };
        assert!((lin.apply(0.5, 0.0).0 - 0.5).abs() < 1e-6);
        assert!((sq.apply(0.5, 0.0).0 - 0.25).abs() < 1e-6);
        assert!((cube.apply(0.5, 0.0).0 - 0.125).abs() < 1e-5);
        assert_eq!(sq.apply(f32::NAN, 0.3), (0.0, 0.0));
        // Silly settings are clamped, never NaN or out of range.
        let silly = StickShape { inner: 5.0, outer: -1.0, exponent: f32::NAN };
        let (x, y) = silly.apply(1.0, 1.0);
        assert!(x.is_finite() && y.is_finite() && x.hypot(y) <= 1.0 + 1e-6);
    }

    #[test]
    fn hysteresis_press_and_release() {
        let (p, r) = (0.30, 0.25);
        assert!(!hysteresis(false, 0.29, p, r), "below press stays off");
        assert!(hysteresis(false, 0.30, p, r), "press at 0.30");
        assert!(hysteresis(true, 0.28, p, r), "between: stays on");
        assert!(hysteresis(true, 0.26, p, r));
        assert!(!hysteresis(true, 0.25, p, r), "release at 0.25");
        assert!(!hysteresis(false, 0.28, p, r), "between: stays off (no flicker)");
        // release above press collapses to press.
        assert!(!hysteresis(true, 0.4, 0.5, 0.9));
    }

    #[test]
    fn blocked_error_is_security_error_only() {
        assert!(is_blocked_error("SecurityError"));
        assert!(!is_blocked_error("TypeError"));
        assert!(!is_blocked_error(""));
    }
}
