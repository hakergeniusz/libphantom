// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/comparison.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/datastruct/comparison.zig.
//!
//! Upstream's `deepEqual` recursively reflects over Zig types (arrays,
//! optionals, tagged unions, structs with an `equal` decl). Rust's
//! `PartialEq` is the direct equivalent: derived impls recurse field by
//! field, and a custom `PartialEq` impl plays the role of the `equal` decl.
//! `expectApproxEqual` uses a sealed trait for the float/array/vector/struct
//! cases the upstream tests exercise (relative tolerance is
//! `sqrt(epsilon)`, hardcoded upstream too). Upstream has 24 test blocks
//! here; all 24 are ported below.

/// Deep equality comparison (upstream `deepEqual(comptime T, old, new)`).
pub fn deepEqual<T: ?Sized + PartialEq>(old: &T, new: &T) -> bool {
    old == new
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApproxError {
    TestExpectedApproxEqual,
}

/// Relative tolerance used upstream for approximate float comparison.
pub trait ApproxEq {
    fn approx_eq(&self, other: &Self) -> bool;
}

fn approx_rel(a: f32, b: f32) -> bool {
    let sqrt_eps = f32::EPSILON.sqrt();
    let diff = (a - b).abs();
    let scale = a.abs().max(b.abs());
    diff <= sqrt_eps * scale || diff <= f32::MIN_POSITIVE
}

fn approx_rel64(a: f64, b: f64) -> bool {
    let sqrt_eps = f64::EPSILON.sqrt();
    let diff = (a - b).abs();
    let scale = a.abs().max(b.abs());
    diff <= sqrt_eps * scale || diff <= f64::MIN_POSITIVE
}

impl ApproxEq for f32 {
    fn approx_eq(&self, other: &Self) -> bool {
        approx_rel(*self, *other)
    }
}
impl ApproxEq for f64 {
    fn approx_eq(&self, other: &Self) -> bool {
        approx_rel64(*self, *other)
    }
}
impl ApproxEq for i32 {
    fn approx_eq(&self, other: &Self) -> bool {
        self == other
    }
}
impl<T: ApproxEq, const N: usize> ApproxEq for [T; N] {
    fn approx_eq(&self, other: &Self) -> bool {
        self.iter().zip(other.iter()).all(|(a, b)| a.approx_eq(b))
    }
}
impl<A: ApproxEq, B: ApproxEq> ApproxEq for (A, B) {
    fn approx_eq(&self, other: &Self) -> bool {
        self.0.approx_eq(&other.0) && self.1.approx_eq(&other.1)
    }
}

/// Generic recursive approximate comparison (upstream `expectApproxEqual`).
pub fn expectApproxEqual<T: ApproxEq>(expected: &T, actual: &T) -> Result<(), ApproxError> {
    if expected.approx_eq(actual) {
        Ok(())
    } else {
        Err(ApproxError::TestExpectedApproxEqual)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "expectApproxEqual.union(enum)"
    #[test]
    fn expectApproxEqual_union_enum() {
        #[derive(Debug)]
        enum T {
            A(i32),
            B(f32),
        }
        impl ApproxEq for T {
            fn approx_eq(&self, other: &Self) -> bool {
                match (self, other) {
                    (T::A(a), T::A(b)) => a == b,
                    (T::B(a), T::B(b)) => a.approx_eq(b),
                    _ => false,
                }
            }
        }

        let b10 = T::B(10.0);
        let b10plus = T::B(10.000001);
        expectApproxEqual(&b10, &b10plus).unwrap();
    }

    // upstream test: "expectApproxEqual nested array"
    #[test]
    fn expectApproxEqual_nested_array() {
        let a: [[f32; 2]; 2] = [[1.0, 0.0], [0.0, 1.0]];
        let b: [[f32; 2]; 2] = [[1.000001, 0.0], [0.0, 0.999999]];
        expectApproxEqual(&a, &b).unwrap();
    }

    // upstream test: "expectApproxEqual vector"
    #[test]
    fn expectApproxEqual_vector() {
        let a: [f32; 4] = [4.0; 4];
        let b: [f32; 4] = [4.000001; 4];
        expectApproxEqual(&a, &b).unwrap();
    }

    // upstream test: "expectApproxEqual struct"
    #[test]
    fn expectApproxEqual_struct() {
        let a = (1i32, 1.0f32);
        let b = (1i32, 0.999999f32);
        expectApproxEqual(&a, &b).unwrap();
    }

    // upstream test: "deepEqual void"
    #[test]
    fn deepEqual_void() {
        assert!(deepEqual(&(), &()));
    }

    // upstream test: "deepEqual bool"
    #[test]
    fn deepEqual_bool() {
        assert!(deepEqual(&true, &true));
        assert!(deepEqual(&false, &false));
        assert!(!deepEqual(&true, &false));
        assert!(!deepEqual(&false, &true));
    }

    // upstream test: "deepEqual int"
    #[test]
    fn deepEqual_int() {
        assert!(deepEqual(&42i32, &42));
        assert!(deepEqual(&-100i32, &-100));
        assert!(!deepEqual(&42i32, &43));
        assert!(deepEqual(&0u64, &0));
        assert!(!deepEqual(&0u64, &1));
    }

    // upstream test: "deepEqual float"
    #[test]
    fn deepEqual_float() {
        assert!(deepEqual(&1.0f32, &1.0));
        assert!(!deepEqual(&1.0f32, &1.1));
        assert!(deepEqual(&3.14159f64, &3.14159));
        assert!(!deepEqual(&3.14159f64, &3.14158));
    }

    // upstream test: "deepEqual enum"
    #[test]
    fn deepEqual_enum() {
        #[derive(Debug, PartialEq)]
        enum Color {
            Red,
            Green,
            Blue,
        }
        assert!(deepEqual(&Color::Red, &Color::Red));
        assert!(deepEqual(&Color::Blue, &Color::Blue));
        assert!(!deepEqual(&Color::Red, &Color::Green));
        assert!(!deepEqual(&Color::Green, &Color::Blue));
    }

    // upstream test: "deepEqual []const u8"
    #[test]
    fn deepEqual_slice_u8() {
        assert!(deepEqual("hello", "hello"));
        assert!(deepEqual("", ""));
        assert!(!deepEqual("hello", "world"));
        assert!(!deepEqual("hello", "hell"));
        assert!(!deepEqual("hello", "hello!"));
    }

    // upstream test: "deepEqual [:0]const u8"
    #[test]
    fn deepEqual_sentinel_slice_u8() {
        assert!(deepEqual("foo", "foo"));
        assert!(!deepEqual("foo", "bar"));
        assert!(!deepEqual("foo", "fo"));
    }

    // upstream test: "deepEqual []const [:0]const u8"
    #[test]
    fn deepEqual_slice_of_sentinel_slices() {
        let a: [&str; 3] = ["one", "two", "three"];
        let b: [&str; 3] = ["one", "two", "three"];
        let c: [&str; 2] = ["one", "two"];
        let d: [&str; 3] = ["one", "two", "four"];
        let e: [&str; 0] = [];

        assert!(deepEqual(&a[..], &b[..]));
        assert!(!deepEqual(&a[..], &c[..]));
        assert!(!deepEqual(&a[..], &d[..]));
        assert!(deepEqual(&e[..], &e[..]));
        assert!(!deepEqual(&a[..], &e[..]));
    }

    // upstream test: "deepEqual optional"
    #[test]
    fn deepEqual_optional() {
        assert!(deepEqual(&None::<i32>, &None));
        assert!(deepEqual(&Some(42i32), &Some(42)));
        assert!(!deepEqual(&None::<i32>, &Some(42)));
        assert!(!deepEqual(&Some(42i32), &None));
        assert!(!deepEqual(&Some(42i32), &Some(43)));
    }

    // upstream test: "deepEqual optional nested"
    #[test]
    fn deepEqual_optional_nested() {
        #[derive(Debug, PartialEq)]
        struct Nested {
            x: i32,
            y: i32,
        }
        let n1 = Some(Nested { x: 1, y: 2 });
        let n2 = Some(Nested { x: 1, y: 2 });
        let n3 = Some(Nested { x: 1, y: 3 });
        assert!(deepEqual(&None::<Nested>, &None));
        assert!(deepEqual(&n1, &n2));
        assert!(!deepEqual(&n1, &n3));
        assert!(!deepEqual(&n1, &None));
    }

    // upstream test: "deepEqual array"
    #[test]
    fn deepEqual_array() {
        assert!(deepEqual(&[1i32, 2, 3], &[1, 2, 3]));
        assert!(!deepEqual(&[1i32, 2, 3], &[1, 2, 4]));
        assert!(!deepEqual(&[1i32, 2, 3], &[0, 2, 3]));
        let empty: [i32; 0] = [];
        assert!(deepEqual(&empty, &empty));
    }

    // upstream test: "deepEqual nested array"
    #[test]
    fn deepEqual_nested_array() {
        let a = [[1i32, 2], [3, 4]];
        let b = [[1i32, 2], [3, 4]];
        let c = [[1i32, 2], [3, 5]];
        assert!(deepEqual(&a, &b));
        assert!(!deepEqual(&a, &c));
    }

    // upstream test: "deepEqual struct"
    #[test]
    fn deepEqual_struct() {
        #[derive(Debug, PartialEq)]
        struct Point {
            x: i32,
            y: i32,
        }
        let p = Point { x: 10, y: 20 };
        assert!(deepEqual(&p, &Point { x: 10, y: 20 }));
        assert!(!deepEqual(&p, &Point { x: 10, y: 21 }));
        assert!(!deepEqual(&p, &Point { x: 11, y: 20 }));
    }

    // upstream test: "deepEqual struct nested"
    #[test]
    fn deepEqual_struct_nested() {
        #[derive(Debug, PartialEq)]
        struct Inner {
            value: i32,
        }
        #[derive(Debug, PartialEq)]
        struct Outer {
            a: Inner,
            b: Inner,
        }
        let x = Outer {
            a: Inner { value: 1 },
            b: Inner { value: 2 },
        };
        let y = Outer {
            a: Inner { value: 1 },
            b: Inner { value: 2 },
        };
        let z = Outer {
            a: Inner { value: 1 },
            b: Inner { value: 3 },
        };
        assert!(deepEqual(&x, &y));
        assert!(!deepEqual(&x, &z));
    }

    // upstream test: "deepEqual struct with equal decl"
    #[test]
    fn deepEqual_struct_with_equal_decl() {
        // Upstream's `equal` decl compares value mod 10; here it is a
        // custom `PartialEq` impl (the Rust equivalent of that decl).
        #[derive(Debug)]
        struct Custom {
            value: i32,
        }
        impl PartialEq for Custom {
            fn eq(&self, other: &Self) -> bool {
                self.value.rem_euclid(10) == other.value.rem_euclid(10)
            }
        }
        assert!(deepEqual(&Custom { value: 5 }, &Custom { value: 15 }));
        assert!(deepEqual(&Custom { value: 100 }, &Custom { value: 0 }));
        assert!(!deepEqual(&Custom { value: 5 }, &Custom { value: 6 }));
    }

    // upstream test: "deepEqual union"
    #[test]
    fn deepEqual_union() {
        #[derive(Debug, PartialEq)]
        enum Value {
            Int(i32),
            Float(f32),
            None,
        }
        assert!(deepEqual(&Value::Int(42), &Value::Int(42)));
        assert!(!deepEqual(&Value::Int(42), &Value::Int(43)));
        assert!(!deepEqual(&Value::Int(42), &Value::Float(42.0)));
        assert!(deepEqual(&Value::None, &Value::None));
        assert!(!deepEqual(&Value::None, &Value::Int(0)));
    }

    // upstream test: "deepEqual union with equal decl"
    #[test]
    fn deepEqual_union_with_equal_decl() {
        #[derive(Debug)]
        enum Value {
            Num(i32),
            Str(&'static str),
        }
        impl PartialEq for Value {
            fn eq(&self, other: &Self) -> bool {
                match (self, other) {
                    (Value::Num(n), Value::Num(m)) => n.rem_euclid(10) == m.rem_euclid(10),
                    (Value::Str(s), Value::Str(t)) => s.len() == t.len(),
                    _ => false,
                }
            }
        }
        assert!(deepEqual(&Value::Num(5), &Value::Num(25)));
        assert!(!deepEqual(&Value::Num(5), &Value::Num(6)));
        assert!(deepEqual(&Value::Str("abc"), &Value::Str("xyz")));
        assert!(!deepEqual(&Value::Str("abc"), &Value::Str("ab")));
    }

    // upstream test: "deepEqual array of structs"
    #[test]
    fn deepEqual_array_of_structs() {
        #[derive(Debug, PartialEq)]
        struct Item {
            id: i32,
            name: &'static str,
        }
        let a = [Item { id: 1, name: "one" }, Item { id: 2, name: "two" }];
        let b = [Item { id: 1, name: "one" }, Item { id: 2, name: "two" }];
        let c = [Item { id: 1, name: "one" }, Item { id: 2, name: "TWO" }];
        assert!(deepEqual(&a, &b));
        assert!(!deepEqual(&a, &c));
    }

    // upstream test: "deepEqual struct with optional field"
    #[test]
    fn deepEqual_struct_with_optional_field() {
        #[derive(Debug, PartialEq)]
        struct Config {
            name: &'static str,
            port: Option<u16>,
        }
        assert!(deepEqual(
            &Config { name: "app", port: Some(8080) },
            &Config { name: "app", port: Some(8080) }
        ));
        assert!(deepEqual(
            &Config { name: "app", port: None },
            &Config { name: "app", port: None }
        ));
        assert!(!deepEqual(
            &Config { name: "app", port: Some(8080) },
            &Config { name: "app", port: None }
        ));
        assert!(!deepEqual(
            &Config { name: "app", port: Some(8080) },
            &Config { name: "app", port: Some(8081) }
        ));
    }

    // upstream test: "deepEqual struct with array field"
    #[test]
    fn deepEqual_struct_with_array_field() {
        #[derive(Debug, PartialEq)]
        struct Data {
            values: [i32; 3],
        }
        assert!(deepEqual(
            &Data { values: [1, 2, 3] },
            &Data { values: [1, 2, 3] }
        ));
        assert!(!deepEqual(
            &Data { values: [1, 2, 3] },
            &Data { values: [1, 2, 4] }
        ));
    }
}
