// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn stays_within_the_colors_of_the_stops(
        stops in prop::collection::vec((0.0_f64..1.0, any::<u8>()), 1..6),
        t in -0.5_f64..1.5,
    ) {
        let grays: Vec<u8> = stops.iter().map(|&(_, gray)| gray).collect();
        let stops: Vec<ColorStop> = stops
            .iter()
            .map(|&(offset, gray)| ColorStop::new(offset, Rgba::new(gray, gray, gray, gray)))
            .collect();
        let color = gradient_color_at(&stops, t).unwrap();
        prop_assert!(grays.iter().min().is_some_and(|&min| color.r() >= min));
        prop_assert!(grays.iter().max().is_some_and(|&max| color.a() <= max));
    }

    #[test]
    fn never_panics(
        stops in prop::collection::vec((any::<f64>(), any::<u8>()), 0..6),
        t in any::<f64>(),
    ) {
        let stops: Vec<ColorStop> = stops
            .iter()
            .map(|&(offset, gray)| ColorStop::new(offset, Rgba::new(gray, 0, 0, 255)))
            .collect();
        prop_assert_eq!(gradient_color_at(&stops, t).is_none(), stops.is_empty());
    }
}
