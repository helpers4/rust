// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn output_is_printable_and_stable(s in any::<String>()) {
        let once = escape_control(&s).into_owned();
        prop_assert!(!once.contains(acts_on_display));
        prop_assert_eq!(escape_control(&once), once.as_str());
    }
}
