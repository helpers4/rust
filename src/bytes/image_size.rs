// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::{Endian, read_u16, read_u32};

/// The size in a JPEG's frame header, found by walking its segments (what follows the `FF D8` of
/// its start).
fn jpeg_size(mut rest: &[u8]) -> Option<(u32, u32)> {
    loop {
        let [0xff, marker, tail @ ..] = rest else {
            return None;
        };
        rest = match marker {
            // A marker may be preceded by any number of fill bytes.
            0xff => &rest[1..],
            // Markers without a length: TEM and the restart markers.
            0x01 | 0xd0..=0xd7 => tail,
            // The image data or the end, with no frame header before.
            0xd9 | 0xda => return None,
            // DHT, JPG and DAC sit among the start of frame markers.
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let height = read_u16(tail, 3, Endian::Big)?;
                let width = read_u16(tail, 5, Endian::Big)?;
                return Some((width.into(), height.into()));
            }
            // The length counts its own two bytes.
            _ => tail.get(usize::from(read_u16(tail, 0, Endian::Big)?).max(2)..)?,
        };
    }
}

fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let kind = bytes.get(12..16)?;
    if kind == b"VP8 " {
        // Lossy: 14 bits each, after the frame tag and the start code. The two high bits scale.
        let side = |at| Some(u32::from(read_u16(bytes, at, Endian::Little)? & 0x3fff));
        Some((side(26)?, side(28)?))
    } else if kind == b"VP8L" {
        // Lossless: the two sides minus one, 14 bits each, after a signature byte.
        let bits = read_u32(bytes, 21, Endian::Little)?;
        Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
    } else if kind == b"VP8X" {
        // Extended: the canvas sides minus one, 24 bits each.
        let width = read_u32(bytes, 24, Endian::Little)? & 0x00ff_ffff;
        let height = read_u32(bytes, 26, Endian::Little)? >> 8;
        Some((width + 1, height + 1))
    } else {
        None
    }
}

/// Reads the size of a PNG, JPEG, GIF or WebP image from its header, without decoding it, for
/// instance to reserve its place in a page or to refuse one that is too large.
///
/// It is the size of the stored pixels: the orientation a camera writes in the EXIF data of a
/// JPEG is not applied, so a photo to be shown turned by 90 degrees has its sides swapped. For
/// an animation, it is the size of the whole canvas.
///
/// The header is not to be trusted more than the file: a small file can announce a huge image.
///
/// # Arguments
///
/// - `bytes` - The file, or its start. 30 bytes are enough but for a JPEG, whose size comes after
///   its metadata.
///
/// # Returns
///
/// `(width, height)` in pixels, or `None` for another format, a truncated header or an empty image.
///
/// # Examples
///
/// ```
/// use helpers4::bytes::image_size;
///
/// assert_eq!(image_size(b"GIF89a\x20\x03\x58\x02"), Some((800, 600)));
/// assert_eq!(image_size(b"hello"), None);
/// ```
#[must_use]
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let size = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        (
            read_u32(bytes, 16, Endian::Big)?,
            read_u32(bytes, 20, Endian::Big)?,
        )
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        (
            read_u16(bytes, 6, Endian::Little)?.into(),
            read_u16(bytes, 8, Endian::Little)?.into(),
        )
    } else if let Some(segments) = bytes.strip_prefix(&[0xff, 0xd8]) {
        jpeg_size(segments)?
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        webp_size(bytes)?
    } else {
        return None;
    };
    (size.0 > 0 && size.1 > 0).then_some(size)
}

#[cfg(test)]
#[path = "image_size.test.rs"]
mod tests;

#[cfg(test)]
#[path = "image_size.spec.rs"]
mod spec;
