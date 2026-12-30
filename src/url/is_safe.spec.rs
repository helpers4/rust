// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn agrees_with_the_parser_on_valid_urls(url in "[a-zA-Z][a-zA-Z0-9+.-]{0,8}://[a-z]{1,8}/[a-z]{0,8}") {
        let parsed = crate::url::Url::parse(&url).unwrap();
        prop_assert!(is_safe(&url, &[parsed.scheme()]));
        prop_assert!(!is_safe(&url, &[]));
    }

    #[test]
    fn spaces_tabs_and_line_breaks_hide_nothing(
        at in 0_usize..11,
        hidden in "[\t\r\n]{1,3}",
        before in "[\u{0}-\u{20}]{0,3}",
    ) {
        let mut url = String::from("javascript:x");
        url.insert_str(at, &hidden);
        let url = format!("{before}{url}");
        prop_assert!(!is_safe(&url, &["http", "https"]));
    }
}
