// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

/// The points of a cubic curve at regular steps.
fn sample(p: [f64; 8]) -> Vec<Point> {
    (0..=200)
        .map(|step| {
            let t = f64::from(step) / 200.0;
            let u = 1.0 - t;
            let axis = |i: usize| {
                u * u * u * p[i]
                    + 3.0 * u * u * t * p[i + 2]
                    + 3.0 * u * t * t * p[i + 4]
                    + t * t * t * p[i + 6]
            };
            Point::new(axis(0), axis(1))
        })
        .collect()
}

proptest! {
    #[test]
    fn agrees_with_the_points_of_the_curve(p in prop::array::uniform8(-100.0_f64..100.0)) {
        let [x0, y0, x1, y1, x2, y2, x3, y3] = p;
        let d = format!("M{x0} {y0} C{x1} {y1} {x2} {y2} {x3} {y3}");
        let bounds = path_bounds(&d).unwrap().unwrap();
        let sampled = Rect::from_points(sample(p)).unwrap();
        // The samples are on the curve, at most a little short of its extrema.
        for (exact, near) in [
            (-bounds.x, -sampled.x),
            (-bounds.y, -sampled.y),
            (bounds.right(), sampled.right()),
            (bounds.bottom(), sampled.bottom()),
        ] {
            prop_assert!(exact >= near - 1e-9 && exact <= near + 0.1, "{exact} {near}");
        }
    }

    #[test]
    fn never_panics(d in "[MmLlHhVvCcSsQqTtAaZz0-9 .,-]{0,40}") {
        let _ = path_bounds(&d);
    }
}
