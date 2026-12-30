// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn agrees_with_encode_utf16(text in any::<String>()) {
        for (byte, _) in text.char_indices() {
            let units = text[..byte].encode_utf16().count();
            prop_assert_eq!(byte_to_utf16_offset(&text, byte), units);
            prop_assert_eq!(utf16_to_byte_offset(&text, units), byte);
        }
    }

    #[test]
    fn always_lands_on_a_character_boundary(text in any::<String>(), units in 0_usize..100) {
        prop_assert!(text.is_char_boundary(utf16_to_byte_offset(&text, units)));
    }
}
