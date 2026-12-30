// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

#[test]
fn escapes_markup_and_carriage_returns() {
    assert_eq!(escape_xml("&<>\"'\r\n"), "&amp;&lt;&gt;&quot;&apos;&#13;\n");
}

#[test]
fn replaces_what_xml_forbids() {
    assert_eq!(
        escape_xml("\u{0}\u{8}\u{b}\u{1f}\u{fffe}\u{ffff}"),
        "\u{fffd}".repeat(6)
    );
}

#[test]
fn borrows_when_every_character_is_kept() {
    let kept = "a\tb\nc \u{7f}\u{85}é\u{fffd}\u{10000}\u{10ffff}";
    assert!(matches!(escape_xml(kept), Cow::Borrowed(text) if text == kept));
}
