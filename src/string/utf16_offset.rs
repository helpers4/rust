// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

/// The byte offset of a position counted in UTF-16 code units, as JavaScript, Java, the Language
/// Server Protocol and many design files count them.
///
/// A position in the middle of a character (between the two halves of a surrogate pair) moves to
/// the end of that character, and a position past the end is the end of the text, so the result
/// can always slice `text`.
///
/// # Arguments
///
/// - `text` - The text.
/// - `units` - The position, in UTF-16 code units from the start.
///
/// # Returns
///
/// The position in bytes, always on a character boundary.
///
/// # Examples
///
/// ```
/// use helpers4::string::utf16_to_byte_offset;
///
/// let text = "é👍!";
/// assert_eq!(&text[utf16_to_byte_offset(text, 1)..], "👍!");
/// assert_eq!(&text[utf16_to_byte_offset(text, 3)..], "!");
/// assert_eq!(utf16_to_byte_offset(text, 99), text.len());
/// ```
#[must_use]
pub fn utf16_to_byte_offset(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (byte, c) in text.char_indices() {
        if seen >= units {
            return byte;
        }
        seen += c.len_utf16();
    }
    text.len()
}

/// The position in UTF-16 code units of a byte offset, the inverse of [`utf16_to_byte_offset`].
///
/// An offset in the middle of a character moves to the end of that character, and an offset past
/// the end is the end of the text.
///
/// # Arguments
///
/// - `text` - The text.
/// - `byte` - The position, in bytes from the start.
///
/// # Returns
///
/// The position in UTF-16 code units.
///
/// # Examples
///
/// ```
/// use helpers4::string::byte_to_utf16_offset;
///
/// let text = "é👍!";
/// assert_eq!(text.find('!').map(|at| byte_to_utf16_offset(text, at)), Some(3));
/// ```
#[must_use]
pub fn byte_to_utf16_offset(text: &str, byte: usize) -> usize {
    text.char_indices()
        .take_while(|&(at, _)| at < byte)
        .map(|(_, c)| c.len_utf16())
        .sum()
}

#[cfg(test)]
#[path = "utf16_offset.test.rs"]
mod tests;

#[cfg(test)]
#[path = "utf16_offset.spec.rs"]
mod spec;
