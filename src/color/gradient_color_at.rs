// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::Rgba;

/// One color of a gradient and where it sits.
///
/// # Examples
///
/// ```
/// use helpers4::color::{ColorStop, Rgba};
///
/// let half_red = ColorStop::new(0.5, Rgba::new(255, 0, 0, 255));
/// assert_eq!(half_red.offset, 0.5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorStop {
    /// The position along the gradient, from `0.0` (its start) to `1.0` (its end).
    pub offset: f64,
    /// The color at that position.
    pub color: Rgba,
}

impl ColorStop {
    /// Builds a stop.
    ///
    /// # Arguments
    ///
    /// - `offset` - The position, from `0.0` to `1.0`.
    /// - `color` - The color there.
    ///
    /// # Returns
    ///
    /// The stop.
    #[must_use]
    pub const fn new(offset: f64, color: Rgba) -> Self {
        Self { offset, color }
    }
}

/// The color of a gradient at a position, for a color scale (a heat map, a gauge) or for a
/// renderer that has no gradient of that kind.
///
/// The colors are mixed in sRGB with a straight alpha, channel by channel, as SVG gradients do.
/// CSS gradients mix premultiplied colors, which only differs between two stops of different
/// opacity. The first and the last colors go on past their stops.
///
/// Stops are read in the order given: as in SVG and CSS, one placed before the previous one is
/// moved to it. Where several stops share a position, the color changes at once, and the position
/// itself has the last of their colors.
///
/// # Arguments
///
/// - `stops` - The colors of the gradient.
/// - `t` - The position, `0.0` to `1.0` from the start to the end. A `NaN` is the start.
///
/// # Returns
///
/// The color, or `None` without any stop.
///
/// # Examples
///
/// ```
/// use helpers4::color::{gradient_color_at, ColorStop, Rgba};
///
/// let scale = [
///     ColorStop::new(0.0, Rgba::new(0, 0, 255, 255)),
///     ColorStop::new(1.0, Rgba::new(255, 0, 0, 255)),
/// ];
/// assert_eq!(gradient_color_at(&scale, 0.5), Some(Rgba::new(128, 0, 128, 255)));
/// assert_eq!(gradient_color_at(&scale, 2.0), Some(Rgba::new(255, 0, 0, 255)));
/// assert_eq!(gradient_color_at(&[], 0.5), None);
/// ```
#[must_use]
pub fn gradient_color_at(stops: &[ColorStop], t: f64) -> Option<Rgba> {
    let t = if t.is_nan() { f64::NEG_INFINITY } else { t };
    let mut before: Option<ColorStop> = None;
    for stop in stops {
        let Some(previous) = before else {
            if t < stop.offset {
                return Some(stop.color);
            }
            before = Some(*stop);
            continue;
        };
        let offset = stop.offset.max(previous.offset);
        if t < offset {
            let ratio = (t - previous.offset) / (offset - previous.offset);
            return Some(mix(previous.color, stop.color, ratio));
        }
        before = Some(ColorStop::new(offset, stop.color));
    }
    before.map(|last| last.color)
}

fn mix(from: Rgba, to: Rgba, ratio: f64) -> Rgba {
    let (from, to) = (from.to_unit(), to.to_unit());
    let channel = |i: usize| from[i] * (1.0 - ratio) + to[i] * ratio;
    Rgba::from_unit(channel(0), channel(1), channel(2), channel(3))
}

#[cfg(test)]
#[path = "gradient_color_at.test.rs"]
mod tests;

#[cfg(test)]
#[path = "gradient_color_at.spec.rs"]
mod spec;
