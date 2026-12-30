// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

// Bytes: é 0..2, 👍 2..6, ! 6..7. Units: é 0..1, 👍 1..3, ! 3..4.
const TEXT: &str = "é👍!";

#[test]
fn converts_units_to_bytes() {
    let bytes: Vec<usize> = (0..6).map(|u| utf16_to_byte_offset(TEXT, u)).collect();
    assert_eq!(bytes, [0, 2, 6, 6, 7, 7]);
}

#[test]
fn converts_bytes_to_units() {
    let units: Vec<usize> = (0..9).map(|b| byte_to_utf16_offset(TEXT, b)).collect();
    assert_eq!(units, [0, 1, 1, 3, 3, 3, 3, 4, 4]);
}

#[test]
fn an_empty_text_has_one_position() {
    assert_eq!(utf16_to_byte_offset("", 3), 0);
    assert_eq!(byte_to_utf16_offset("", 3), 0);
}
