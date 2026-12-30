// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

fn gray(value: u8) -> Rgba {
    Rgba::new(value, value, value, 255)
}

fn at(stops: &[(f64, Rgba)], t: f64) -> Option<Rgba> {
    let stops: Vec<ColorStop> = stops.iter().map(|&(o, c)| ColorStop::new(o, c)).collect();
    gradient_color_at(&stops, t)
}

#[test]
fn mixes_every_channel_between_two_stops() {
    let stops = [
        (0.2, Rgba::new(0, 100, 200, 0)),
        (0.6, Rgba::new(200, 0, 100, 100)),
    ];
    assert_eq!(at(&stops, 0.3), Some(Rgba::new(50, 75, 175, 25)));
    assert_eq!(at(&stops, 0.2), Some(stops[0].1));
    assert_eq!(at(&stops, 0.6), Some(stops[1].1));
}

#[test]
fn goes_on_with_the_end_colors() {
    let stops = [(0.2, gray(10)), (0.6, gray(20))];
    assert_eq!(at(&stops, 0.0), Some(gray(10)));
    assert_eq!(at(&stops, f64::NAN), Some(gray(10)));
    assert_eq!(at(&stops, 1.0), Some(gray(20)));
    assert_eq!(at(&stops, f64::INFINITY), Some(gray(20)));
}

#[test]
fn uses_the_two_stops_around_the_position() {
    let stops = [(0.0, gray(0)), (0.5, gray(100)), (1.0, gray(0))];
    assert_eq!(at(&stops, 0.25), Some(gray(50)));
    assert_eq!(at(&stops, 0.75), Some(gray(50)));
}

#[test]
fn changes_at_once_where_stops_share_a_position() {
    let stops = [
        (0.0, gray(0)),
        (0.5, gray(100)),
        (0.5, gray(150)),
        (0.5, gray(200)),
        (1.0, gray(200)),
    ];
    assert_eq!(at(&stops, 0.25), Some(gray(50)));
    assert_eq!(at(&stops, 0.5), Some(gray(200)));
}

#[test]
fn moves_a_misplaced_stop_to_the_previous_one() {
    let stops = [(0.5, gray(0)), (0.1, gray(100)), (1.0, gray(200))];
    assert_eq!(at(&stops, 0.3), Some(gray(0)));
    assert_eq!(at(&stops, 0.5), Some(gray(100)));
    assert_eq!(at(&stops, 0.75), Some(gray(150)));
}

#[test]
fn one_stop_is_a_flat_color_and_none_is_nothing() {
    assert_eq!(at(&[(0.5, gray(7))], 0.0), Some(gray(7)));
    assert_eq!(at(&[(0.5, gray(7))], 1.0), Some(gray(7)));
    assert_eq!(at(&[], 0.5), None);
}
