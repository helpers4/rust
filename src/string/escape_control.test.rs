// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

#[test]
fn escapes_controls() {
    assert_eq!(
        escape_control("a\r\n\t\u{8}\u{7f}\u{9b}z"),
        "a\\r\\n\\t\\u{8}\\u{7f}\\u{9b}z"
    );
}

#[test]
fn escapes_separators_and_bidirectional_controls() {
    for c in [
        '\u{61c}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{202e}', '\u{2066}', '\u{2069}',
    ] {
        assert_eq!(
            escape_control(&c.to_string()),
            c.escape_default().to_string()
        );
    }
}

#[test]
fn borrows_what_is_safe_to_print() {
    // The family emoji is held together by zero-width joiners.
    let kept = "C:\\é 👨\u{200d}👩\u{200d}👧 \u{202f}\u{2065}\u{206a}";
    assert!(matches!(escape_control(kept), Cow::Borrowed(text) if text == kept));
}
