//! What `impl Add<&str> for &str` would look like, and the allocation count the
//! operator syntax produces with that body.
//!
//! A downstream crate cannot write `impl Add for &str` directly: both the trait
//! and the type are foreign. The newtype below exists only to demonstrate the
//! shape and to measure it; the body is the part that matters.
//!
//! Run with: cargo run --release --example operator_impl

use std::hint::black_box;
use std::ops::Add;

use string_bench::concat;
use string_bench::counting::{self, Counter};

#[global_allocator]
static A: Counter = Counter::new();

#[derive(Clone, Copy)]
struct Str<'a>(&'a str);

impl<'a, 'b> Add<Str<'b>> for Str<'a> {
    type Output = String;

    fn add(self, rhs: Str<'b>) -> String {
        concat::preallocated(self.0, rhs.0)
    }
}

fn main() {
    let a = "a".repeat(1024);
    let b = "b".repeat(2048);

    black_box(Str(&a) + Str(&b)); // warm the allocator bin

    const ITERS: usize = 10;
    counting::reset();
    for _ in 0..ITERS {
        black_box(Str(&a) + Str(&b));
    }

    let s = counting::stats();
    println!(
        "a + b via operator syntax: allocs/op={:.1} reallocs/op={:.1} bytes/op={:.1} (a = {} B, b = {} B)",
        s.allocs as f64 / ITERS as f64,
        s.reallocs as f64 / ITERS as f64,
        s.bytes as f64 / ITERS as f64,
        a.len(),
        b.len(),
    );

    assert_eq!(
        s.allocs, ITERS,
        "expected exactly one allocation per operation"
    );
    assert_eq!(s.reallocs, 0, "expected no reallocation");
}
