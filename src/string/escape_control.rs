// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use std::borrow::Cow;

/// Characters that act on the terminal or on the order of the text around them, without being
/// seen: control characters, line and paragraph separators and bidirectional controls.
fn acts_on_display(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// Makes the control characters of untrusted text visible, so that it can be printed in a
/// terminal or written in a log: a name cannot clear the screen, forge a log line or show itself
/// in another order than it is.
///
/// Control characters (escape sequences, line breaks, tabs), line and paragraph separators and
/// bidirectional controls are written as Rust writes them, such as `\n` or `\u{1b}`. Everything
/// else is kept, accents and emoji included. A backslash is kept too: the result is meant to be
/// read, not decoded.
///
/// To remove the colors of a text instead, see `ansi::strip`.
///
/// # Arguments
///
/// - `s` - The text to show.
///
/// # Returns
///
/// The printable text, borrowed when there is nothing to escape.
///
/// # Examples
///
/// ```
/// use helpers4::string::escape_control;
///
/// assert_eq!(escape_control("a\nb"), "a\\nb");
/// assert_eq!(escape_control("\u{1b}[2Jgone"), "\\u{1b}[2Jgone");
/// assert_eq!(escape_control("café"), "café");
/// ```
#[must_use]
pub fn escape_control(s: &str) -> Cow<'_, str> {
    if !s.contains(acts_on_display) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        if acts_on_display(c) {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
#[path = "escape_control.test.rs"]
mod tests;

#[cfg(test)]
#[path = "escape_control.spec.rs"]
mod spec;
