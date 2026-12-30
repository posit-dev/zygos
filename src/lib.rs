//! Scale primitives — values, ranges, transforms, scale-type kinds, and
//! tick / break algorithms — as plain enums + free functions. No rendering
//! lives here: a consumer maps domain `Value`s to visual outputs and draws
//! the result itself.
//!
//! Also home to the color types ([`color`]): the sRGB [`Color`](color::Color)
//! and the colorspace-aware interpolation palettes are built from.
//!
//! ## Surface
//!
//! - [`Value`] / [`DataColumn`] / [`Date`] / [`DateTime`] / [`Time`] /
//!   [`Duration`] / [`LinetypeStep`] — the data scales operate on.
//! - [`InputRange`] / [`OutputRange`] — POD configuration types.
//! - [`Transform`] + [`TransformKind`] — value transforms: Identity,
//!   Log10 / Log2 / Log, Sqrt, Square, Exp10 / Exp2 / Exp, Asinh, and
//!   PseudoLog / PseudoLog2 / PseudoLog10.
//! - [`ScaleTypeKind`] — discriminator for the six scale families.
//! - [`Direction`] — whether the mapping runs forward across the domain
//!   or reversed. Flips the normalised fraction / domain index, so one
//!   flag reverses a position axis and a palette alike.
//! - [`AxisSide`] / [`LegendSide`] — placement enums.
//! - [`Locale`] — a locale tag threaded into label generation.
//! - [`LabelSpec`] / [`Template`] — break-label specs: a
//!   [`Value`]-keyed rename table plus a template minilanguage,
//!   re-rendered against whatever break set a scale currently
//!   produces.
//! - Free-function algorithms:
//!   - Per scale type: [`continuous_map`], [`discrete_map`],
//!     [`ordinal_map`], [`binned_map`], [`identity_map`].
//!   - Per scale type: [`continuous_breaks`], [`continuous_minor_breaks`],
//!     [`discrete_breaks`], [`binned_breaks`], [`temporal_breaks`],
//!     [`temporal_breaks_with_interval`], [`temporal_minor_breaks`],
//!     [`temporal_minor_breaks_with_interval`].
//!   - Break placement, where it differs from the data mapping:
//!     [`binned_map_break`]; [`wrap_temporal_value`] types a raw f64
//!     position back into its calendar [`Value`].
//!   - Band-width queries: [`discrete_band_width`],
//!     [`binned_band_width`], [`binned_band_width_at`].
//!   - Transform dispatch: [`transform_forward`], [`transform_inverse`],
//!     [`transform_allowed_domain`]; [`expand_range_transformed`] pads a
//!     continuous domain in transformed space so a log scale's expansion
//!     can't escape the transform's domain.
//!   - Tick selection: [`extended_breaks`] (Wilkinson), [`linear_breaks`],
//!     [`integer_breaks`], [`graticule_breaks`], [`log_pretty_breaks`],
//!     [`log_minor_breaks`], [`sqrt_breaks`], [`symlog_breaks`],
//!     [`symlog_minor_breaks`], [`linear_minor_breaks_between`].
//!   - Calendar arithmetic behind the temporal families:
//!     [`pick_temporal_interval`], [`auto_temporal_interval`],
//!     [`derive_minor_interval`],
//!     [`smallest_calendar_unit`], and the `align_*_to_interval` /
//!     `align_*_to_grid` / `advance_*` / `retreat_*` /
//!     `temporal_breaks_*` families over [`Date`] / [`DateTime`] /
//!     [`Time`].
//!
//! ## What's not here
//!
//! - No `Scale` aggregate struct or `ScaleRegistry`. Consumers bundle
//!   `(scale_type, transform, input_range, output_range)` — plus bin
//!   edges for [`ScaleTypeKind::Binned`] — as they see fit.
//! - No rendering. Axes and legends are drawn by the consuming crate
//!   (hephaestus, ggsql) against its own scene abstraction.

pub mod break_target;
pub mod breaks;
pub mod brush;
pub mod chrome;
pub mod color;
pub mod direction;
pub mod geometry;
pub mod input;
pub mod label;
mod linetype_step;
pub mod locale;
pub mod oob;
pub mod output;
#[cfg(feature = "palettes")]
pub mod palettes;
pub mod patterns;
pub mod scale_type;
pub mod transform;
pub mod value;
pub mod viewport;

// ─── Optional datetime-library interop ───────────────────────────────────────
//
// Each gated module supplies bidirectional `From` impls between our
// temporal newtypes and the matching types in the named library. All
// three default off — with no feature enabled the scales crate has zero
// datetime dependencies.
#[cfg(feature = "chrono")]
pub mod interop_chrono;
#[cfg(feature = "jiff")]
pub mod interop_jiff;
#[cfg(feature = "time")]
pub mod interop_time;

pub use break_target::{resolve_target, BreakTarget};
pub use breaks::{
    advance_date_by_interval, advance_datetime_by_interval, advance_time_by_interval,
    align_date_to_grid, align_date_to_interval, align_datetime_to_grid, align_datetime_to_interval,
    align_time_to_grid, align_time_to_interval, auto_temporal_interval, derive_minor_interval,
    extended_breaks, graticule_breaks, integer_breaks, linear_breaks, linear_minor_breaks_between,
    log_minor_breaks, log_pretty_breaks, pick_temporal_interval, retreat_date_by_interval,
    retreat_datetime_by_interval, retreat_time_by_interval, smallest_calendar_unit, sqrt_breaks,
    symlog_breaks, symlog_minor_breaks, temporal_breaks_date, temporal_breaks_datetime,
    temporal_breaks_from_f64, temporal_breaks_time, temporal_minor_breaks_date,
    temporal_minor_breaks_datetime, temporal_minor_breaks_from_f64_with_interval,
    temporal_minor_breaks_time, CalendarUnit, TemporalInterval, DEFAULT_BREAK_COUNT,
};
pub use brush::{Brush, Gradient, ImageBrush};
pub use chrome::{AxisSide, LegendSide};
pub use direction::Direction;
pub use geometry::{Coord, Geometry, ParseError as GeometryParseError, Polygon as GeometryPolygon};
pub use input::InputRange;
pub use label::{default_label, shared_precision, LabelSpec, Placeholder, Template};
pub use locale::Locale;
pub use oob::OobPolicy;
pub use output::OutputRange;
pub use patterns::fill::{
    fill_pattern, pattern_key_eq, pattern_key_hash, FillPattern, PatternElement, PatternPaint,
};
pub use scale_type::{
    binned_band_width, binned_band_width_at, binned_breaks, binned_map, binned_map_break,
    continuous_breaks, continuous_breaks_with_target, continuous_map, continuous_minor_breaks,
    discrete_band_width, discrete_breaks, discrete_map, discrete_map_at, identity_map, ordinal_map,
    ordinal_map_at, temporal_breaks, temporal_breaks_with_interval, temporal_breaks_with_target,
    temporal_minor_breaks, temporal_minor_breaks_with_interval, wrap_temporal_value, Closed,
    ScaleTypeKind, TemporalUnit,
};
pub use transform::{
    expand_range_transformed, expand_range_transformed_selective, transform_allowed_domain,
    transform_forward, transform_inverse, Transform, TransformKind,
};
pub use value::{rel, DataColumn, Date, DateTime, Duration, LinetypeStep, Rel, Time, Value};
pub use viewport::{pan_domain, zoom_domain};
