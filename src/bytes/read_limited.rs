// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use std::io::{Error, ErrorKind, Read, Result};

/// Reads a source to its end, but fails once it gives more than `max` bytes: for an upload, a
/// response or a compressed stream from someone else, whose real size is known only by reading it.
///
/// `reader.take(max)` alone stops without a word, and leaves truncated data that looks complete.
///
/// # Arguments
///
/// - `reader` - The source. Pass `&mut reader` to keep it.
/// - `max` - The most bytes to accept.
///
/// # Returns
///
/// Everything the source gave.
///
/// # Errors
///
/// An error of kind [`ErrorKind::FileTooLarge`] when there are more than `max` bytes (one byte
/// past the limit is read to know it), or the error of the source.
///
/// # Examples
///
/// ```
/// use helpers4::bytes::read_limited;
/// use std::io::ErrorKind;
///
/// assert_eq!(read_limited(&b"hello"[..], 5)?, b"hello");
/// let error = read_limited(std::io::repeat(0), 1000).unwrap_err();
/// assert_eq!(error.kind(), ErrorKind::FileTooLarge);
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn read_limited(mut reader: impl Read, max: u64) -> Result<Vec<u8>> {
    read_all(&mut reader, max)
}

fn read_all(reader: &mut dyn Read, max: u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    let read = reader.take(max.saturating_add(1)).read_to_end(&mut data)?;
    if read as u64 > max {
        return Err(Error::new(
            ErrorKind::FileTooLarge,
            format!("more than {max} bytes"),
        ));
    }
    Ok(data)
}

#[cfg(test)]
#[path = "read_limited.test.rs"]
mod tests;

#[cfg(test)]
#[path = "read_limited.spec.rs"]
mod spec;
