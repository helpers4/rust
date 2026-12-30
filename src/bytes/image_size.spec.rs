// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn never_panics(kind in 0_usize..6, rest in prop::collection::vec(any::<u8>(), 0..80)) {
        let head: &[u8] = [
            &b"\x89PNG\r\n\x1a\n"[..],
            b"GIF89a",
            b"\xff\xd8\xff",
            b"RIFF\0\0\0\0WEBPVP8X",
            b"RIFF\0\0\0\0WEBPVP8L",
            b"",
        ][kind];
        let _ = image_size(&[head, &rest].concat());
    }

    #[test]
    fn reads_back_what_a_jpeg_header_says(
        width in 1_u16..,
        height in 1_u16..,
        metadata in prop::collection::vec(any::<u8>(), 0..50),
    ) {
        let length = u16::try_from(metadata.len() + 2).unwrap();
        let bytes = [
            &[0xff, 0xd8, 0xff, 0xe1][..],
            &length.to_be_bytes(),
            &metadata,
            &[0xff, 0xc2, 0, 17, 8],
            &height.to_be_bytes(),
            &width.to_be_bytes(),
        ]
        .concat();
        prop_assert_eq!(image_size(&bytes), Some((width.into(), height.into())));
    }
}
