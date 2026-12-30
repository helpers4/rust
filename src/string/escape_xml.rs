// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use std::borrow::Cow;

/// Whether XML 1.0 allows `c` in a document (the `Char` production). A document that holds any
/// other character is not well-formed, even with the character written as a reference.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..)
}

/// Escapes text for an XML document: a text node or a quoted attribute value.
///
/// `&`, `<`, `>`, `"` and `'` become entities, and a carriage return becomes `&#13;`, which a
/// parser would otherwise turn into a line feed. The characters XML 1.0 forbids (most control
/// characters, U+FFFE and U+FFFF) become U+FFFD, the replacement character: they would make the
/// whole document unreadable, and [`escape_html`](super::escape_html) keeps them.
///
/// Tabs and line feeds are kept. In an attribute value, a parser reads them as spaces.
///
/// # Arguments
///
/// - `s` - The text to escape.
///
/// # Returns
///
/// The escaped text, borrowed when there is nothing to escape.
///
/// # Examples
///
/// ```
/// use helpers4::string::escape_xml;
///
/// assert_eq!(escape_xml("Tom & \"Jerry\""), "Tom &amp; &quot;Jerry&quot;");
/// assert_eq!(escape_xml("a\u{0}b"), "a\u{fffd}b");
/// assert_eq!(escape_xml("plain"), "plain");
/// ```
#[must_use]
pub fn escape_xml(s: &str) -> Cow<'_, str> {
    let special = |c: char| matches!(c, '&' | '<' | '>' | '"' | '\'' | '\r') || !is_xml_char(c);
    if !s.contains(special) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\r' => out.push_str("&#13;"),
            c if is_xml_char(c) => out.push(c),
            _ => out.push('\u{fffd}'),
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
#[path = "escape_xml.test.rs"]
mod tests;

#[cfg(test)]
#[path = "escape_xml.spec.rs"]
mod spec;
