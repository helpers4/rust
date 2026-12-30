// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

/// Checks that the size is read, and that no shorter header gives one.
fn reads(bytes: &[u8], size: (u32, u32)) {
    assert_eq!(image_size(bytes), Some(size));
    for len in 0..bytes.len() {
        assert_eq!(image_size(&bytes[..len]), None, "{len} bytes");
    }
}

fn webp(kind: [u8; 4], data: &[u8]) -> Vec<u8> {
    [b"RIFF\0\0\0\0WEBP", &kind[..], &[0; 4], data].concat()
}

#[test]
fn reads_png() {
    let head = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR";
    reads(
        &[&head[..], &[0, 1, 0, 2, 0, 0, 0, 3]].concat(),
        (0x1_0002, 3),
    );
    // An image without a width or without a height is no image.
    assert_eq!(
        image_size(&[&head[..], &[0, 0, 0, 0, 0, 0, 0, 1]].concat()),
        None
    );
    assert_eq!(
        image_size(&[&head[..], &[0, 0, 0, 1, 0, 0, 0, 0]].concat()),
        None
    );
}

#[test]
fn reads_gif() {
    reads(b"GIF87a\x02\x01\x04\x03", (0x102, 0x304));
    reads(b"GIF89a\x02\x01\x04\x03", (0x102, 0x304));
}

#[test]
fn reads_jpeg_past_its_other_segments() {
    let frame = [0xff, 0xc0, 0, 17, 8, 0x01, 0x02, 0x03, 0x04];
    reads(&[&[0xff, 0xd8][..], &frame].concat(), (0x304, 0x102));
    // Metadata, a Huffman table, fill bytes, then markers without a length.
    let before = [
        0xff, 0xd8, 0xff, 0xe1, 0, 4, 9, 9, 0xff, 0xc4, 0, 3, 9, 0xff, 0xff, 0xff, 0x01, 0xff,
        0xd0, 0xff, 0xd7,
    ];
    reads(&[&before[..], &frame].concat(), (0x304, 0x102));
    let progressive = [0xff, 0xd8, 0xff, 0xcf, 0, 17, 8, 0, 1, 0, 2];
    reads(&progressive, (2, 1));
}

#[test]
fn a_jpeg_without_a_frame_header_has_no_size() {
    let frame = [0xff, 0xc0, 0, 17, 8, 0, 1, 0, 1];
    for before in [
        &[0xff, 0xd9][..],
        &[0xff, 0xda, 0, 2],
        &[0, 0xff],
        &[0xff, 0xc8, 0, 99],
        &[0xff, 0xcc, 0, 99],
    ] {
        assert_eq!(
            image_size(&[&[0xff, 0xd8], before, &frame].concat()),
            None,
            "{before:x?}"
        );
    }
    // A length shorter than itself still moves forward.
    assert_eq!(
        image_size(&[&[0xff, 0xd8, 0xff, 0xe0, 0, 0][..], &frame].concat()),
        Some((1, 1))
    );
}

#[test]
fn reads_the_three_kinds_of_webp() {
    let lossy = [0, 0, 0, 0x9d, 0x01, 0x2a, 0x02, 0x41, 0x04, 0x83];
    reads(&webp(*b"VP8 ", &lossy), (0x102, 0x304));
    // 0x102 - 1 and 0x304 - 1 on 14 bits each, then the alpha and version bits.
    let bits: u32 = 0x101 | (0x303 << 14) | (0b1111 << 28);
    let lossless = [&[0x2f][..], &bits.to_le_bytes()].concat();
    reads(&webp(*b"VP8L", &lossless), (0x102, 0x304));
    let extended = [0, 0, 0, 0, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    reads(&webp(*b"VP8X", &extended), (0x03_0202, 0x06_0505));
    assert_eq!(image_size(&webp(*b"ALPH", &[9; 20])), None);
}

#[test]
fn other_formats_have_no_size() {
    for bytes in [
        &b""[..],
        b"RIFF\0\0\0\0WAVEVP8 0000000000000000",
        b"JUNK\0\0\0\0WEBPVP8 0000000000000000",
        b"<svg width='1' height='1'/>",
    ] {
        assert_eq!(image_size(bytes), None);
    }
}
