// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

struct Broken;

impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> Result<usize> {
        Err(ErrorKind::ConnectionReset.into())
    }
}

#[test]
fn reads_up_to_the_limit() {
    assert_eq!(read_limited(&b"abc"[..], 3).unwrap(), b"abc");
    assert_eq!(read_limited(&b"abc"[..], u64::MAX).unwrap(), b"abc");
    assert_eq!(read_limited(&b""[..], 0).unwrap(), b"");
}

#[test]
fn fails_past_the_limit() {
    let error = read_limited(&b"abc"[..], 2).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::FileTooLarge);
    assert_eq!(error.to_string(), "more than 2 bytes");
}

#[test]
fn passes_the_error_of_the_source_on() {
    let error = read_limited(Broken, 2).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::ConnectionReset);
}
