// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

#![no_main]

// In a `.fig` file the schema comes from the same untrusted source as the message, so both are
// fuzzed: no pair may panic, hang or exhaust memory. The first byte is the length of the schema.
use helpers4::kiwi::Schema;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&length, rest)) = data.split_first() else {
        return;
    };
    let (schema, message) = rest.split_at(usize::from(length).min(rest.len()));
    if let Ok(schema) = Schema::parse(schema) {
        for definition in &schema.definitions {
            let _ = schema.decode(message, &definition.name);
        }
    }
});
