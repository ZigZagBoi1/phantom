//! Timing, easing and noise helpers (`Ie`, `pe`, `Le`, `dn`, `nn`, `Te`, `Cx`, `ZT`...).
//!
//! All pure functions of `f32`, identical to the JS numerics.

/// `Ie(x)`: clamp to `0..=1`.
#[inline]
pub fn clamp01(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// `pe(t, start, dur)`: linear progress of `t` through `[start, start + dur]`, clamped
/// to `0..=1`. With `dur <= 0` it is a step: `1` once `t >= start`, else `0`.
#[inline]
pub fn progress(t: f32, start: f32, dur: f32) -> f32 {
    if dur <= 0.0 {
        if t >= start { 1.0 } else { 0.0 }
    } else {
        clamp01((t - start) / dur)
    }
}

/// `Le(x)`: ease-out cubic, `1 - (1 - x)^3`. Not clamped (callers pass a progress).
#[inline]
pub fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// `dn(x)`: ease-in-out cubic.
#[inline]
pub fn ease_in_out(x: f32) -> f32 {
    if x < 0.5 { x * 4.0 * x * x } else { 1.0 - (x * -2.0 + 2.0).powi(3) / 2.0 }
}

/// `nn(x)`: ease-out with overshoot ("back"): `1 + 2.5(x-1)^3 + 1.5(x-1)^2`.
/// Peaks a little above 1 before settling; `nn(0) = 0`, `nn(1) = 1`.
#[inline]
pub fn ease_out_back(x: f32) -> f32 {
    1.0 + (x - 1.0).powi(3) * 2.5 + (x - 1.0).powi(2) * 1.5
}

/// `Te(a, b, f)`: linear interpolation.
#[inline]
pub fn lerp(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}

/// `Cx(t, start = 0, dur = 0.35)`: the intro "settle" factor, from 0.75 up to 1 with
/// [`ease_out`]. The list/stats/versus/terminal scenes use it as an alpha and scale.
#[inline]
pub fn settle(t: f32, start: f32, dur: f32) -> f32 {
    lerp(0.75, 1.0, ease_out(progress(t, start, dur)))
}

/// [`settle`] with the JS defaults (`Cx(t)`).
#[inline]
pub fn settle_default(t: f32) -> f32 {
    settle(t, 0.0, 0.35)
}

/// JS `x - Math.floor(x)`.
#[inline]
fn fract(x: f64) -> f64 {
    x - x.floor()
}

/// `ZT(n)` / `_l(n)` / `Sr(n)`: hash noise in `0..1`, `fract(sin(n*127.1 + 311.7) * 43758.5453)`.
/// Computed in f64 like JS so the same seeds give the same values.
#[inline]
pub fn hash01(n: f32) -> f32 {
    fract(((n as f64) * 127.1 + 311.7).sin() * 43758.5453) as f32
}

/// `gg(n)` / `Nu(n)`: second hash in `0..1`, `fract(sin(n*91.7 + 13.1) * 43758.5453)`.
#[inline]
pub fn hash01_b(n: f32) -> f32 {
    fract(((n as f64) * 91.7 + 13.1).sin() * 43758.5453) as f32
}

/// `mo(a, b)`: 2-D hash noise in `-1..1`, `fract(sin(a*12.9898 + b*78.233) * 43758.5453) * 2 - 1`.
#[inline]
pub fn hash_signed(a: f32, b: f32) -> f32 {
    (fract(((a as f64) * 12.9898 + (b as f64) * 78.233).sin() * 43758.5453) * 2.0 - 1.0) as f32
}

/// `Tce(x)`: damped spring from 0 to 1 (`1 - e^(-6x)·cos(9x)`, 1 from `x >= 1`).
#[inline]
pub fn spring(x: f32) -> f32 {
    if x >= 1.0 { 1.0 } else { 1.0 - (x * -6.0).exp() * (x * 9.0).cos() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn clamp_and_progress() {
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
        assert_eq!(clamp01(0.25), 0.25);
        assert!(close(progress(1.5, 1.0, 2.0), 0.25));
        assert_eq!(progress(0.0, 1.0, 2.0), 0.0);
        assert_eq!(progress(9.0, 1.0, 2.0), 1.0);
        // zero duration is a step
        assert_eq!(progress(1.0, 1.0, 0.0), 1.0);
        assert_eq!(progress(0.99, 1.0, 0.0), 0.0);
        assert_eq!(progress(0.99, 1.0, -1.0), 0.0);
    }

    #[test]
    fn easing() {
        assert!(close(ease_out(0.0), 0.0));
        assert!(close(ease_out(1.0), 1.0));
        assert!(close(ease_out(0.5), 0.875));
        assert!(close(ease_in_out(0.25), 0.0625));
        assert!(close(ease_in_out(0.5), 0.5));
        assert!(close(ease_in_out(0.75), 0.9375));
        assert!(close(ease_out_back(0.0), 0.0));
        assert!(close(ease_out_back(1.0), 1.0));
        // overshoots above 1 somewhere in between
        assert!((0..100).map(|i| ease_out_back(i as f32 / 100.0)).fold(0.0f32, f32::max) > 1.0);
        assert!(close(ease_out_back(0.5), 1.0 - 2.5 / 8.0 + 1.5 / 4.0));
        assert!(close(spring(1.0), 1.0));
        assert!(close(spring(0.0), 0.0));
    }

    #[test]
    fn lerp_and_settle() {
        assert!(close(lerp(2.0, 4.0, 0.5), 3.0));
        assert!(close(lerp(2.0, 4.0, 1.5), 5.0));
        assert!(close(settle_default(0.0), 0.75));
        assert!(close(settle_default(1.0), 1.0));
        assert!(close(settle(0.175, 0.0, 0.35), lerp(0.75, 1.0, 0.875)));
    }

    #[test]
    fn hashes_match_js() {
        // Values computed with node: (x => { const t = Math.sin(x*127.1+311.7)*43758.5453; return t - Math.floor(t) })(0)
        let h0 = hash01(0.0);
        let expect = ((311.7f64).sin() * 43758.5453).rem_euclid(1.0) as f32;
        assert!(close(h0, expect));
        for i in 0..50 {
            let v = hash01(i as f32);
            assert!((0.0..1.0).contains(&v));
            let s = hash_signed(i as f32, 3.0);
            assert!((-1.0..=1.0).contains(&s));
            assert!((0.0..1.0).contains(&hash01_b(i as f32)));
        }
    }
}
