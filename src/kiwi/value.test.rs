// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

use super::*;

fn object() -> Value {
    Value::Object(vec![
        ("a".into(), Value::Uint(1)),
        ("b".into(), Value::String("text".into())),
    ])
}

#[test]
fn get_finds_a_field_of_an_object() {
    assert_eq!(object().get("a"), Some(&Value::Uint(1)));
    assert_eq!(object().get("b").and_then(Value::as_str), Some("text"));
    assert_eq!(object().get("c"), None);
}

#[test]
fn get_on_anything_but_an_object_is_none() {
    assert_eq!(Value::Uint(1).get("a"), None);
    assert_eq!(Value::Array(vec![]).get("a"), None);
}

#[test]
fn as_str_reads_strings_and_enum_names() {
    assert_eq!(Value::String("s".into()).as_str(), Some("s"));
    assert_eq!(Value::Enum("RED".into()).as_str(), Some("RED"));
    assert_eq!(Value::Uint(1).as_str(), None);
}

#[test]
fn the_scalar_accessors_only_read_their_own_type() {
    assert_eq!(Value::Bool(true).as_bool(), Some(true));
    assert_eq!(Value::Int(-1).as_i32(), Some(-1));
    assert_eq!(Value::Uint(1).as_u32(), Some(1));
    assert_eq!(Value::Int64(-2).as_i64(), Some(-2));
    assert_eq!(Value::Uint64(2).as_u64(), Some(2));
    assert_eq!(Value::Float(0.5).as_f32(), Some(0.5));
    assert_eq!(Value::Bytes(vec![1, 2]).as_bytes(), Some(&[1u8, 2][..]));

    let other = Value::Byte(0);
    assert_eq!(other.as_bool(), None);
    assert_eq!(other.as_i32(), None);
    assert_eq!(other.as_u32(), None);
    assert_eq!(other.as_i64(), None);
    assert_eq!(other.as_u64(), None);
    assert_eq!(other.as_f32(), None);
    assert_eq!(other.as_bytes(), None);
}

#[test]
fn as_array_is_empty_for_anything_but_an_array() {
    assert_eq!(
        Value::Array(vec![Value::Uint(1)]).as_array(),
        [Value::Uint(1)]
    );
    assert_eq!(Value::Uint(1).as_array(), []);
}

fn nested() -> Value {
    let size = Value::Object(vec![("x".into(), Value::Float(1.5))]);
    Value::Object(vec![
        ("size".into(), size),
        ("list".into(), Value::Array(vec![Value::Uint(1)])),
    ])
}

#[test]
fn get_path_follows_nested_objects() {
    let value = nested();
    assert_eq!(value.get_path(&["size", "x"]), Some(&Value::Float(1.5)));
    assert_eq!(value.get_path(&[]), Some(&value));
    assert_eq!(value.get_path(&["size", "x", "y"]), None);
    assert_eq!(value.get_path(&["missing", "x"]), None);
}

#[test]
fn items_reads_a_list_or_nothing() {
    let value = nested();
    assert_eq!(value.items("list"), [Value::Uint(1)]);
    assert_eq!(value.items("size"), []);
    assert_eq!(value.items("missing"), []);
}

#[test]
fn as_f64_widens_every_exact_number() {
    let exact = [
        (Value::Float(0.25), 0.25),
        (Value::Int(i32::MIN), -2_147_483_648.0),
        (Value::Uint(u32::MAX), 4_294_967_295.0),
        (Value::Byte(255), 255.0),
    ];
    for (value, number) in exact {
        assert_eq!(value.as_f64(), Some(number));
    }
    for other in [Value::Int64(1), Value::Uint64(1), Value::Bool(true)] {
        assert_eq!(other.as_f64(), None);
    }
}

#[test]
fn set_replaces_in_place_or_adds_at_the_end() {
    let mut value = nested();
    assert!(value.set("size", Value::Uint(7)));
    assert!(value.set("new", Value::Uint(8)));
    let Value::Object(fields) = &value else {
        panic!("expected an object");
    };
    let names: Vec<&str> = fields.iter().map(|(name, _)| &**name).collect();
    assert_eq!(names, ["size", "list", "new"]);
    assert_eq!(value.get("size"), Some(&Value::Uint(7)));
    let mut number = Value::Uint(1);
    assert!(!number.set("x", Value::Uint(2)));
    assert_eq!(number, Value::Uint(1));
}

#[test]
fn get_mut_and_remove_reach_a_field() {
    let mut value = nested();
    if let Some(x) = value.get_mut("size").and_then(|size| size.get_mut("x")) {
        *x = Value::Float(9.0);
    }
    assert_eq!(value.get_path(&["size", "x"]), Some(&Value::Float(9.0)));
    assert_eq!(
        value.remove("list"),
        Some(Value::Array(vec![Value::Uint(1)]))
    );
    assert_eq!(value.get("list"), None);
    assert_eq!(value.remove("list"), None);
    assert_eq!(Value::Uint(1).remove("list"), None);
    assert_eq!(Value::Uint(1).get_mut("list"), None);
}
