//! Interactive viewport arithmetic: zooming and panning a continuous
//! domain, expressed as pure functions over the domain, its transform,
//! and its direction.
//!
//! These are the scale-layer primitives behind zoom/pan gestures. The
//! caller owns everything pixel-shaped: it converts a cursor position to
//! a normalised fraction of the output span (0 = the low end as drawn)
//! and a drag distance to a normalised delta, then applies the returned
//! domain. Working in *transformed* space is what makes one pair of
//! functions serve every family — a zoom on a log scale holds the anchor
//! fixed in log space, which is exactly the behaviour users expect, and
//! panning a log scale multiplies rather than adds.
//!
//! Domains stay in their natural ascending order regardless of
//! [`Direction`]; the direction only mirrors the incoming fraction, the
//! same convention the mapping functions follow.

use crate::direction::Direction;
use crate::transform::Transform;

/// Zoom a continuous domain around a normalised anchor.
///
/// `anchor_frac` is the position the gesture is centred on, as a fraction
/// of the output span **as drawn** — 0 at the low end of the axis (left
/// or bottom, after reversal). `factor` multiplies the domain span:
/// `0.5` doubles the magnification, `2.0` halves it. The value under the
/// anchor is held fixed, in transformed space.
///
/// A non-positive or non-finite `factor` is not a zoom; the domain is
/// returned unchanged rather than allowed to collapse or invert.
pub fn zoom_domain(
    min: f64,
    max: f64,
    transform: Transform,
    direction: Direction,
    anchor_frac: f64,
    factor: f64,
) -> (f64, f64) {
    if !factor.is_finite() || factor <= 0.0 {
        return (min, max);
    }
    let (tmin, tmax) = (transform.forward(min), transform.forward(max));
    let frac = direction.apply_fraction(anchor_frac);
    let anchor = tmin + frac * (tmax - tmin);
    let new_tmin = anchor - (anchor - tmin) * factor;
    let new_tmax = anchor + (tmax - anchor) * factor;
    (transform.inverse(new_tmin), transform.inverse(new_tmax))
}

/// Pan a continuous domain by a normalised delta.
///
/// `delta_frac` is the gesture's travel as a fraction of the output
/// span, positive towards the high end of the axis **as drawn** (right
/// or up, after reversal). Panning follows the content: a positive delta
/// moves the domain towards lower values, as if the data were dragged
/// along with the pointer. The shift is applied in transformed space,
/// so a panned log scale keeps its multiplicative shape.
pub fn pan_domain(
    min: f64,
    max: f64,
    transform: Transform,
    direction: Direction,
    delta_frac: f64,
) -> (f64, f64) {
    let (tmin, tmax) = (transform.forward(min), transform.forward(max));
    let span = tmax - tmin;
    // Mirroring maps fraction t to 1 - t, so a screen delta negates.
    let sign = if direction.is_reversed() { -1.0 } else { 1.0 };
    let shift = sign * delta_frac * span;
    (
        transform.inverse(tmin - shift),
        transform.inverse(tmax - shift),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform::TransformKind;

    const ID: Transform = Transform {
        kind: TransformKind::Identity,
    };
    const LOG10: Transform = Transform {
        kind: TransformKind::Log10,
    };

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn zoom_holds_the_anchor() {
        // Zooming to half the span around the quarter point keeps the
        // value at the quarter point where it is.
        let (min, max) = zoom_domain(0.0, 100.0, ID, Direction::Forward, 0.25, 0.5);
        close(min, 12.5);
        close(max, 62.5);
    }

    #[test]
    fn zoom_at_an_edge_extends_the_other() {
        let (min, max) = zoom_domain(0.0, 100.0, ID, Direction::Forward, 0.0, 0.5);
        close(min, 0.0);
        close(max, 50.0);
    }

    #[test]
    fn zoom_out_widens() {
        let (min, max) = zoom_domain(25.0, 75.0, ID, Direction::Forward, 0.5, 2.0);
        close(min, 0.0);
        close(max, 100.0);
    }

    #[test]
    fn reversed_mirrors_the_anchor() {
        // Anchoring at the drawn low end of a reversed axis anchors at
        // the domain's high end.
        let (min, max) = zoom_domain(0.0, 100.0, ID, Direction::Reversed, 0.0, 0.5);
        close(min, 50.0);
        close(max, 100.0);
    }

    #[test]
    fn log_zoom_holds_the_anchor_in_log_space() {
        // On 1..100 with an anchor at the drawn midpoint (domain value
        // 10 in log10 space), zooming to a tenth of the span leaves 10
        // at the midpoint.
        let (min, max) = zoom_domain(1.0, 100.0, LOG10, Direction::Forward, 0.5, 0.1);
        // The anchor is preserved in *transformed* space: log10 of the
        // drawn midpoint value stays the drawn midpoint.
        close(min.log10() + 0.5 * (max.log10() - min.log10()), 1.0);
    }

    #[test]
    fn pan_shifts_against_the_drag() {
        // Dragging towards the high end moves the domain to lower values.
        let (min, max) = pan_domain(0.0, 100.0, ID, Direction::Forward, 0.25);
        close(min, -25.0);
        close(max, 75.0);
    }

    #[test]
    fn pan_reversed_flips_the_shift() {
        let (min, max) = pan_domain(0.0, 100.0, ID, Direction::Reversed, 0.25);
        close(min, 25.0);
        close(max, 125.0);
    }

    #[test]
    fn pan_preserves_log_shape() {
        // A pan in log space multiplies both ends by the same factor.
        let (min, max) = pan_domain(1.0, 100.0, LOG10, Direction::Forward, -0.5);
        close(min, 10.0);
        close(max, 1000.0);
    }

    #[test]
    fn invalid_factor_is_a_no_op() {
        assert_eq!(
            zoom_domain(0.0, 1.0, ID, Direction::Forward, 0.5, 0.0),
            (0.0, 1.0)
        );
        assert_eq!(
            zoom_domain(0.0, 1.0, ID, Direction::Forward, 0.5, f64::NAN),
            (0.0, 1.0)
        );
    }
}
