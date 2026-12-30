// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

const WEB: [&str; 3] = ["http", "https", "mailto"];

#[test]
fn accepts_the_listed_schemes_whatever_their_case() {
    for url in [
        "http://a.b",
        "HTTPS://a.b",
        "mailto:me@a.b",
        "ht\ttps://a.b",
    ] {
        assert!(is_safe(url, &WEB), "{url}");
    }
}

#[test]
fn accepts_links_without_a_scheme() {
    for url in [
        "", "/a", "a/b", "?q=a:b", "#a:b", "//a.b", "1a:b", ":x", "é:b", "a b:c",
    ] {
        assert!(is_safe(url, &WEB), "{url}");
    }
}

#[test]
fn refuses_other_schemes_however_they_are_hidden() {
    for url in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "\u{1} javascript:alert(1)",
        "java\r\nscript:alert(1)",
        "javascript\t:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "a+b-c.1:x",
        "localhost:3000",
    ] {
        assert!(!is_safe(url, &WEB), "{url}");
    }
}

#[test]
fn an_empty_list_accepts_only_links_without_a_scheme() {
    assert!(!is_safe("https://a.b", &[]));
    assert!(is_safe("/a", &[]));
}
