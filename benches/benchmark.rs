// Criterion bench over every implementation and input size.
//
// Notes on methodology, since these timings are quoted outside the repository:
//   * group id == case id, so IDs read `ascii_5_6/preallocated` rather than
//     `ascii_5_6/preallocated/ascii_5_6`
//   * sample size and warm-up are raised from the defaults; the default 100
//     samples on a loaded machine produced 11-23% outliers and overlapping
//     confidence intervals between adjacent implementations
//   * throughput is reported because it makes the asymptotic behaviour visible;
//     see the README for why the absolute value is not meaningful on its own
//
// Run on an idle machine, and compare runs with `critcmp` rather than by eye.

use std::time::Duration;

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::hint::black_box;
use string_bench::{cases, concat};

fn bench_case(c: &mut Criterion, case: &cases::TestCase) {
    let mut group = c.benchmark_group(case.name);
    group.throughput(Throughput::Bytes(case.total_bytes() as u64));
    group.sample_size(200);
    group.warm_up_time(Duration::from_secs(5));

    let (a, b) = (case.a.as_str(), case.b.as_str());

    for imp in concat::ALL {
        group.bench_with_input(imp.label, &(a, b), |bh, &(a, b)| {
            bh.iter(|| black_box((imp.f)(black_box(a), black_box(b))));
        });
    }

    group.finish();
}

fn bench_all(c: &mut Criterion) {
    for case in cases::all() {
        bench_case(c, &case);
    }
}

criterion_group!(benches, bench_all);
criterion_main!(benches);
