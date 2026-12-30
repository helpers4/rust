// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn output_has_no_markup_nor_forbidden_character(s in any::<String>()) {
        let out = escape_xml(&s);
        prop_assert!(!out.contains(['<', '>', '"', '\'', '\r']));
        prop_assert!(out.chars().all(is_xml_char));
    }

    #[test]
    fn agrees_with_unescape_html_on_allowed_text(s in "[ -~é\r\n\t]*") {
        let escaped = escape_xml(&s);
        prop_assert_eq!(crate::string::unescape_html(&escaped), s.as_str());
    }
}
