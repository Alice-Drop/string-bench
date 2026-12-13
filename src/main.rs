//! Allocation counts and bytes touched per concatenation, for each candidate
//! implementation and each input size.
//!
//! Output is deterministic: no timing, no warm-up effects, nothing that depends
//! on machine load.

use std::hint::black_box;

use string_bench::counting::{self, Counter};
use string_bench::{cases, concat};

#[global_allocator]
static A: Counter = Counter::new();

const ITERS: usize = 10;

fn measure(label: &str, a: &str, b: &str, f: fn(&str, &str) -> String) {
    // Warm the allocator bin so the first call does not skew the counts.
    black_box(f(black_box(a), black_box(b)));

    counting::reset();

    let mut cap = 0;
    let mut len = 0;
    for _ in 0..ITERS {
        let out = black_box(f(black_box(a), black_box(b)));
        cap = out.capacity();
        len = out.len();
    }

    let s = counting::stats();
    let need = a.len() + b.len();
    println!(
        "{:<20} allocs={:>3.1} reallocs={:>3.1} bytes={:>7.1} (need {:>6}) traffic={:>4.2}x cap/len={:.2}",
        label,
        s.allocs as f64 / ITERS as f64,
        s.reallocs as f64 / ITERS as f64,
        s.bytes as f64 / ITERS as f64,
        need,
        s.bytes as f64 / ITERS as f64 / need as f64,
        cap as f64 / len as f64,
    );
}

fn main() {
    println!(
        "allocs/reallocs/bytes are per operation, averaged over {ITERS} iterations.\n\
         traffic = bytes allocated / bytes needed; cap/len > 1 means the capacity was over-estimated."
    );

    for case in cases::all() {
        println!(
            "\n--- {} (a = {} B, b = {} B, total = {} B) ---",
            case.name,
            case.a.len(),
            case.b.len(),
            case.total_bytes()
        );

        let (a, b) = (case.a.as_str(), case.b.as_str());
        for imp in concat::ALL {
            measure(imp.label, a, b, imp.f);
        }
    }
}
