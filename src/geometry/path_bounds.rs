// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::_normalize_path::normalize_path;
use super::{ParsePathError, Point, Rect, parse_path};

/// The bounding box of SVG path data, e.g. to compute the `viewBox` of an icon.
///
/// It is the box of the drawn line itself: the control points of a curve, which the curve does not
/// reach, are not counted. The width of a stroke is not either.
///
/// # Arguments
///
/// - `d` - The path data.
///
/// # Returns
///
/// The bounding rectangle, or `None` for an empty path. A lone move (`"M5 5"`) counts as a point.
///
/// # Errors
///
/// A [`ParsePathError`] if `d` is not valid path data.
///
/// # Examples
///
/// ```
/// use helpers4::geometry::{path_bounds, Rect};
///
/// assert_eq!(path_bounds("M10 10 h30 v-5 z")?, Some(Rect::new(10.0, 5.0, 30.0, 5.0)));
/// // The curve goes half-way to its control point.
/// assert_eq!(path_bounds("M0 0 Q5 10 10 0")?, Some(Rect::new(0.0, 0.0, 10.0, 5.0)));
/// assert_eq!(path_bounds("")?, None);
/// # Ok::<(), helpers4::geometry::ParsePathError>(())
/// ```
pub fn path_bounds(d: &str) -> Result<Option<Rect>, ParsePathError> {
    let mut points: Vec<Point> = Vec::new();
    let mut current = Point::new(0.0, 0.0);
    // A command after a `Z` starts from the start of the closed line, which is a point already
    // counted, but it bends the curve that follows.
    let mut start = current;
    for command in normalize_path(&parse_path(d)?) {
        let on_path: Vec<Point> = command
            .values
            .chunks_exact(2)
            .map(|pair| Point::new(pair[0], pair[1]))
            .collect();
        let Some(&end) = on_path.last() else {
            current = start;
            continue;
        };
        if let [control, _] = on_path[..] {
            points.extend(quadratic_extrema(current, control, end));
        } else if let [first, second, _] = on_path[..] {
            points.extend(cubic_extrema(current, first, second, end));
        }
        points.push(end);
        current = end;
        if command.letter == 'M' {
            start = end;
        }
    }
    Ok(Rect::from_points(points))
}

/// The points where a quadratic curve turns back horizontally or vertically.
fn quadratic_extrema(from: Point, control: Point, to: Point) -> Vec<Point> {
    let turn = |p0: f64, p1: f64, p2: f64| (p0 - p1) / (p0 - 2.0 * p1 + p2);
    let at = |t: f64| {
        let u = 1.0 - t;
        let axis = |p0: f64, p1: f64, p2: f64| u * u * p0 + 2.0 * u * t * p1 + t * t * p2;
        Point::new(axis(from.x, control.x, to.x), axis(from.y, control.y, to.y))
    };
    [turn(from.x, control.x, to.x), turn(from.y, control.y, to.y)]
        .into_iter()
        .filter(|&t| t > 0.0 && t < 1.0)
        .map(at)
        .collect()
}

/// The points where a cubic curve turns back horizontally or vertically.
fn cubic_extrema(from: Point, first: Point, second: Point, to: Point) -> Vec<Point> {
    // The roots of the derivative, `a t^2 + b t + c`, in the form that stays exact when `a` is
    // close to zero. A root that does not exist comes out infinite or NaN.
    let turns = |p0: f64, p1: f64, p2: f64, p3: f64| {
        let a = p3 - 3.0 * p2 + 3.0 * p1 - p0;
        let b = 2.0 * (p2 - 2.0 * p1 + p0);
        let c = p1 - p0;
        let q = -0.5 * (b + (b * b - 4.0 * a * c).sqrt().copysign(b));
        [q / a, c / q]
    };
    let at = |t: f64| {
        let u = 1.0 - t;
        let axis = |p0: f64, p1: f64, p2: f64, p3: f64| {
            u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
        };
        Point::new(
            axis(from.x, first.x, second.x, to.x),
            axis(from.y, first.y, second.y, to.y),
        )
    };
    turns(from.x, first.x, second.x, to.x)
        .into_iter()
        .chain(turns(from.y, first.y, second.y, to.y))
        .filter(|&t| t > 0.0 && t < 1.0)
        .map(at)
        .collect()
}

#[cfg(test)]
#[path = "path_bounds.test.rs"]
mod tests;

#[cfg(test)]
#[path = "path_bounds.spec.rs"]
mod spec;
