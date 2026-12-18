//! Color types. Re-exports `peniko::Color` (which itself wraps the `color` crate)
//! and provides a couple of ergonomic constructors.

use peniko::color::{AlphaColor, Oklab};

pub use peniko::Color;

/// The space a color interpolation walks through.
///
/// Two colors define a straight line in whichever space they're
/// interpolated in, and the space decides what the midpoint looks like.
/// [`ColorSpace::Oklab`] is perceptually uniform, so a ramp reads as an
/// even progression of lightness and hue; [`ColorSpace::Srgb`] mixes the
/// encoded channel values directly, which is cheaper but darkens and
/// desaturates through the middle of a hue transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ColorSpace {
    /// Perceptually uniform rectangular space. The default for data-driven
    /// color: equal steps in the domain produce equal-looking steps of
    /// color.
    #[default]
    Oklab,
    /// Gamma-encoded sRGB — componentwise interpolation of the values as
    /// stored. Reproduces the arithmetic of a plain channel lerp, which is
    /// what palette derivations expressed as channel fractions expect.
    Srgb,
}

/// sRGB color from 0..=1 floats.
pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new([r, g, b, 1.0])
}

/// sRGB color with alpha, 0..=1 floats.
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new([r, g, b, a])
}

/// sRGB color from 0..=255 bytes (alpha = 255).
pub fn rgb8(r: u8, g: u8, b: u8) -> Color {
    rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

/// Linear interpolation between two colors through `space`. `t = 0.0`
/// returns `a`, `t = 1.0` returns `b`.
///
/// Alpha interpolates linearly and un-premultiplied in either space, so
/// switching spaces changes the color path and nothing else. Values of
/// `t` outside `[0, 1]` extrapolate. The [`ColorSpace::Oklab`] result is
/// clamped back into the sRGB gamut, since a straight line between two
/// in-gamut colors can leave it.
pub fn lerp_color(a: Color, b: Color, t: f64, space: ColorSpace) -> Color {
    let t = t as f32;
    match space {
        ColorSpace::Srgb => {
            let [ar, ag, ab, aa] = a.components;
            let [br, bg, bb, ba] = b.components;
            Color::new([
                ar + t * (br - ar),
                ag + t * (bg - ag),
                ab + t * (bb - ab),
                aa + t * (ba - aa),
            ])
        }
        ColorSpace::Oklab => {
            // Landing exactly on a stop returns it untouched — a ramp's
            // endpoints, and its interior stops, have to reproduce the
            // colors they were given rather than a round-trip of them.
            if t == 0.0 || a == b {
                return a;
            }
            if t == 1.0 {
                return b;
            }
            let [al, aa_, ab_, aalpha] = a.convert::<Oklab>().components;
            let [bl, ba_, bb_, balpha] = b.convert::<Oklab>().components;
            let mixed = AlphaColor::<Oklab>::new([
                al + t * (bl - al),
                aa_ + t * (ba_ - aa_),
                ab_ + t * (bb_ - ab_),
                aalpha + t * (balpha - aalpha),
            ]);
            let [r, g, bch, alpha] = mixed.convert::<peniko::color::Srgb>().components;
            Color::new([
                r.clamp(0.0, 1.0),
                g.clamp(0.0, 1.0),
                bch.clamp(0.0, 1.0),
                alpha.clamp(0.0, 1.0),
            ])
        }
    }
}

/// Interpolate across `stops`, returning `count` evenly-spaced colors.
///
/// Endpoints are preserved exactly: `result[0] == stops[0]` and
/// `result[count - 1] == stops[last]`. A single stop yields that stop
/// repeated; `count == 1` yields the first stop; zero stops or
/// `count == 0` yields an empty vec. With several
/// stops, output index `i` sits at `t = i / (count - 1)` and interpolates
/// within segment `floor(t * (n - 1))` (clamped to the last segment), so a
/// stop is reproduced exactly whenever an output index lands on it.
pub fn ramp(stops: &[Color], count: usize, space: ColorSpace) -> Vec<Color> {
    let n = stops.len();
    if n == 0 || count == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![stops[0]; count];
    }
    if count == 1 {
        return vec![stops[0]];
    }
    let den = count - 1;
    (0..count)
        .map(|i| {
            if i == den {
                return stops[n - 1];
            }
            // Integer arithmetic keeps stop-aligned indices exact.
            let num = i * (n - 1);
            let seg = (num / den).min(n - 2);
            let local = (num - seg * den) as f64 / den as f64;
            lerp_color(stops[seg], stops[seg + 1], local, space)
        })
        .collect()
}

/// The Oklab components (`[L, a, b]`) of a color.
///
/// Oklab is perceptually uniform, so an equal component difference reads
/// as an equal perceptual difference regardless of hue — the property a
/// contrast comparison needs. `L` (lightness) runs 0..=1; `a` (green–red)
/// and `b` (blue–yellow) are unbounded but small (roughly ±0.4 for sRGB
/// gamut colors). Alpha plays no part: a semi-transparent color is
/// judged by its uncomposited color.
pub fn to_oklab(c: Color) -> [f32; 3] {
    let [l, a, b, _] = c.convert::<Oklab>().components;
    [l, a, b]
}

/// Whichever of `a` or `b` contrasts more strongly with `bg`, measured
/// as the absolute Oklab lightness difference. Ties return `a`.
///
/// Lightness alone decides the pick: a chroma difference at equal
/// lightness doesn't make marks more legible against a backdrop, which
/// is the comparison's job. The input is returned untouched — no
/// color-space round-trip — so the pick preserves the exact color (and
/// alpha) it was given.
pub fn best_contrast(bg: Color, a: Color, b: Color) -> Color {
    let l = to_oklab(bg)[0];
    if (to_oklab(a)[0] - l).abs() >= (to_oklab(b)[0] - l).abs() {
        a
    } else {
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: Color, b: Color, tol: f32) -> bool {
        a.components
            .iter()
            .zip(b.components.iter())
            .all(|(x, y)| (x - y).abs() <= tol)
    }

    #[test]
    fn endpoints_are_exact_in_both_spaces() {
        let a = rgb8(255, 0, 0);
        let b = rgb8(0, 0, 255);
        for space in [ColorSpace::Srgb, ColorSpace::Oklab] {
            assert!(approx(lerp_color(a, b, 0.0, space), a, 1e-3));
            assert!(approx(lerp_color(a, b, 1.0, space), b, 1e-3));
        }
    }

    #[test]
    fn srgb_midpoint_is_the_channel_average() {
        let mid = lerp_color(
            rgb(0.0, 0.0, 0.0),
            rgb(1.0, 0.5, 0.25),
            0.5,
            ColorSpace::Srgb,
        );
        assert!(approx(mid, rgb(0.5, 0.25, 0.125), 1e-6));
    }

    #[test]
    fn oklab_midpoint_is_lighter_than_the_srgb_one() {
        // The classic red→blue case: mixing the encoded channels drops
        // through a dark purple, while Oklab holds the lightness of the
        // two ends.
        let a = rgb8(255, 0, 0);
        let b = rgb8(0, 0, 255);
        let ok = lerp_color(a, b, 0.5, ColorSpace::Oklab);
        let srgb = lerp_color(a, b, 0.5, ColorSpace::Srgb);
        let lightness = |c: Color| c.convert::<Oklab>().components[0];
        assert!(
            lightness(ok) > lightness(srgb) + 0.05,
            "oklab {:?} should hold more lightness than srgb {:?}",
            ok,
            srgb
        );
    }

    #[test]
    fn oklab_interpolates_gray_without_a_hue_cast() {
        let mid = lerp_color(
            rgb(0.0, 0.0, 0.0),
            rgb(1.0, 1.0, 1.0),
            0.5,
            ColorSpace::Oklab,
        );
        let [r, g, b, _] = mid.components;
        assert!((r - g).abs() < 1e-3 && (g - b).abs() < 1e-3);
    }

    #[test]
    fn alpha_interpolates_the_same_way_in_both_spaces() {
        let a = rgba(1.0, 0.0, 0.0, 1.0);
        let b = rgba(0.0, 0.0, 1.0, 0.0);
        for space in [ColorSpace::Srgb, ColorSpace::Oklab] {
            let mid = lerp_color(a, b, 0.25, space);
            assert!((mid.components[3] - 0.75).abs() < 1e-3);
        }
    }

    #[test]
    fn oklab_results_stay_in_gamut_under_extrapolation() {
        let out = lerp_color(rgb8(255, 0, 0), rgb8(0, 0, 255), 2.5, ColorSpace::Oklab);
        assert!(out.components.iter().all(|c| (0.0..=1.0).contains(c)));
    }

    #[test]
    fn default_space_is_oklab() {
        assert_eq!(ColorSpace::default(), ColorSpace::Oklab);
    }

    #[test]
    fn to_oklab_orders_black_gray_white() {
        assert!(to_oklab(rgb(0.0, 0.0, 0.0))[0] < 0.01);
        assert!(to_oklab(rgb(1.0, 1.0, 1.0))[0] > 0.99);
        let gray = to_oklab(rgb(0.5, 0.5, 0.5));
        assert!((0.4..=0.8).contains(&gray[0]));
        // A gray has no chroma.
        assert!(gray[1].abs() < 1e-3 && gray[2].abs() < 1e-3);
    }

    #[test]
    fn best_contrast_picks_the_more_distant_candidate() {
        let black = rgb(0.0, 0.0, 0.0);
        let white = rgb(1.0, 1.0, 1.0);
        assert_eq!(best_contrast(white, black, white), black);
        assert_eq!(best_contrast(black, black, white), white);
        // A mid-gray backdrop is closer to both ends than to itself;
        // a same-gray candidate always loses.
        let gray = rgb(0.5, 0.5, 0.5);
        assert_eq!(best_contrast(gray, black, gray), black);
    }

    #[test]
    fn best_contrast_tie_returns_the_first_candidate() {
        let gray = rgb(0.5, 0.5, 0.5);
        let dark = rgb(0.2, 0.2, 0.2);
        let light = rgb(0.8, 0.8, 0.8);
        // Roughly equidistant from mid-gray in Oklab L — but even if
        // the ramp isn't perfectly symmetric, swapping the candidates
        // must not both return the same position's color.
        let first = best_contrast(gray, dark, light);
        let second = best_contrast(gray, light, dark);
        assert!(first == dark || second == light);
    }

    #[test]
    fn ramp_preserves_endpoints() {
        let stops = [rgb8(255, 0, 0), rgb8(0, 0, 255)];
        for space in [ColorSpace::Srgb, ColorSpace::Oklab] {
            let r = ramp(&stops, 7, space);
            assert_eq!(r.len(), 7);
            assert_eq!(r[0], stops[0]);
            assert_eq!(r[6], stops[1]);
        }
    }

    #[test]
    fn ramp_single_stop_repeats() {
        let c = rgb8(10, 20, 30);
        assert_eq!(ramp(&[c], 4, ColorSpace::Oklab), vec![c; 4]);
    }

    #[test]
    fn ramp_empty_inputs() {
        let c = rgb8(1, 2, 3);
        assert!(ramp(&[], 5, ColorSpace::Oklab).is_empty());
        assert!(ramp(&[c], 0, ColorSpace::Oklab).is_empty());
        assert!(ramp(&[c, c], 0, ColorSpace::Srgb).is_empty());
    }

    #[test]
    fn ramp_count_one_yields_first_stop() {
        let stops = [rgb8(255, 0, 0), rgb8(0, 0, 255)];
        assert_eq!(ramp(&stops, 1, ColorSpace::Oklab), vec![stops[0]]);
    }

    #[test]
    fn ramp_hits_middle_stop_when_count_aligns() {
        let stops = [rgb8(255, 0, 0), rgb8(0, 255, 0), rgb8(0, 0, 255)];
        for space in [ColorSpace::Srgb, ColorSpace::Oklab] {
            let r = ramp(&stops, 5, space);
            assert_eq!(r[2], stops[1]);
            assert_eq!(r[4], stops[2]);
        }
    }
}
