//! Candidate implementations of `a + b` for two borrowed strings.
//!
//! Every function has the signature `fn(&str, &str) -> String`, so they can be
//! iterated over from [`ALL`] and measured identically by the allocation probe
//! and the Criterion bench.

use std::fmt::Write as _;

/// One allocation sized to the exact final byte length, then two appends.
///
/// This is the shape a well-behaved `impl Add<&str> for &str` should have.
pub fn preallocated(a: &str, b: &str) -> String {
    // `[T]::concat` also uses checked addition: a plain `a.len() + b.len()`
    // overflows on 32-bit targets with two ~2 GiB operands.
    let total = a.len().checked_add(b.len()).expect("capacity overflow");
    let mut r = String::with_capacity(total);
    r.push_str(a);
    r.push_str(b);
    r
}

/// Build from `a`, then append `b`.
///
/// `String::from(&str)` allocates exactly `a.len()`, so the first `push_str`
/// must reallocate and copy `a` a second time.
pub fn from_push(a: &str, b: &str) -> String {
    let mut r = String::from(a);
    r.push_str(b);
    r
}

/// The existing `String + &str` operator, applied to a left-hand side with no
/// spare capacity.
pub fn add_operator(a: &str, b: &str) -> String {
    String::from(a) + b
}

/// `format!`, the usual spelling of borrowed-string concatenation today.
pub fn format_impl(a: &str, b: &str) -> String {
    format!("{}{}", a, b)
}

/// `write!` into a pre-sized `String`. Separates the cost of the formatting
/// machinery from the cost of guessing the capacity.
pub fn format_preallocated(a: &str, b: &str) -> String {
    let mut r = String::with_capacity(a.len() + b.len());
    write!(&mut r, "{}{}", a, b).unwrap();
    r
}

pub fn to_owned_push(a: &str, b: &str) -> String {
    let mut r = a.to_owned();
    r.push_str(b);
    r
}

/// What the standard library already offers for this exact operation.
pub fn slice_concat(a: &str, b: &str) -> String {
    [a, b].concat()
}

pub struct Implementation {
    pub label: &'static str,
    pub f: fn(&str, &str) -> String,
}

pub const ALL: &[Implementation] = &[
    Implementation {
        label: "preallocated",
        f: preallocated,
    },
    Implementation {
        label: "from_push",
        f: from_push,
    },
    Implementation {
        label: "add_operator",
        f: add_operator,
    },
    Implementation {
        label: "format",
        f: format_impl,
    },
    Implementation {
        label: "format_preallocated",
        f: format_preallocated,
    },
    Implementation {
        label: "to_owned_push",
        f: to_owned_push,
    },
    Implementation {
        label: "slice_concat",
        f: slice_concat,
    },
];
