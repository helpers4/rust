// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn gives_all_the_data_or_an_error(data in prop::collection::vec(any::<u8>(), 0..200), max in 0_u64..200) {
        match read_limited(&data[..], max) {
            Ok(read) => prop_assert_eq!(read, data),
            Err(_) => prop_assert!(data.len() as u64 > max),
        }
    }
}
