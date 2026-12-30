// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

fn assert_bounds(d: &str, x: f64, y: f64, width: f64, height: f64) {
    let bounds = path_bounds(d).unwrap().unwrap();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-3;
    assert!(
        close(bounds.x, x)
            && close(bounds.y, y)
            && close(bounds.width, width)
            && close(bounds.height, height),
        "{d}: {bounds:?}"
    );
}

#[test]
fn surrounds_lines() {
    assert_bounds("M1 2 L4 -3 H-2 V8 Z", -2.0, -3.0, 6.0, 11.0);
    assert_bounds("m5 5", 5.0, 5.0, 0.0, 0.0);
}

#[test]
fn surrounds_quadratic_curves_without_their_control_points() {
    assert_bounds("M0 0 Q5 10 10 0", 0.0, 0.0, 10.0, 5.0);
    assert_bounds("M0 0 Q-10 5 0 10", -5.0, 0.0, 5.0, 10.0);
    // One whose ends are not aligned: it turns back two thirds of the way down.
    assert_bounds("M0 0 Q10 20 0 10", 0.0, 0.0, 5.0, 40.0 / 3.0);
    // From elsewhere than the origin, so that every term of the curve counts.
    assert_bounds("M1 2 Q11 22 1 12", 1.0, 2.0, 5.0, 40.0 / 3.0);
    // One that never turns back.
    assert_bounds("M0 0 Q5 0 10 10", 0.0, 0.0, 10.0, 10.0);
    // One that would turn back past its end, and one before its start.
    assert_bounds("M0 0 Q2 2 3 3", 0.0, 0.0, 3.0, 3.0);
    assert_bounds("M3 3 Q2 2 0 0", 0.0, 0.0, 3.0, 3.0);
}

#[test]
fn surrounds_cubic_curves_without_their_control_points() {
    assert_bounds("M0 0 C0 10 10 10 10 0", 0.0, 0.0, 10.0, 7.5);
    assert_bounds("M0 0 C-10 0 -10 10 0 10", -7.5, 0.0, 7.5, 10.0);
    // An S turns back twice on the same axis.
    let reach = 10.0 * 3.0_f64.sqrt() / 6.0;
    assert_bounds("M0 0 C5 10 5 -10 10 0", 0.0, -reach, 10.0, 2.0 * reach);
    // A straight one.
    assert_bounds("M0 0 C1 1 2 2 3 3", 0.0, 0.0, 3.0, 3.0);
}

#[test]
fn surrounds_arcs() {
    assert_bounds("M0 0 A5 5 0 0 1 10 0", 0.0, -5.0, 10.0, 5.0);
}

#[test]
fn a_curve_after_a_closed_line_starts_where_the_line_started() {
    // From (0, 0): from the last corner, (10, 10), it would reach further.
    assert_bounds("M0 0 H10 V10 Z Q0 -20 0 0", 0.0, -10.0, 10.0, 20.0);
    assert_bounds("M0 0 H1 M5 5 H10 Z Q5 -5 5 5", 0.0, 0.0, 10.0, 5.0);
}

#[test]
fn an_empty_path_has_no_bounds_and_an_invalid_one_is_an_error() {
    assert_eq!(path_bounds(" "), Ok(None));
    assert!(path_bounds("M0 0 L").is_err());
}
