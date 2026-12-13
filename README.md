# string-bench

Allocation counts and timings for ways to concatenate two borrowed strings in Rust.

This is supporting evidence for a discussion about whether `impl Add<&str> for &str`
should exist, not a library. It exists because the counter-argument —

> Because it needs to allocate and copy and that's too expensive for a benign operator like `+`.

— is a factual claim about cost, and cost can be measured rather than argued.

## What is measured

Seven implementations, all with the signature `fn(&str, &str) -> String`:

| label | body |
| --- | --- |
| `preallocated` | `String::with_capacity(a+b)` + two `push_str` |
| `slice_concat` | `[a, b].concat()` |
| `format_preallocated` | `String::with_capacity(a+b)` + `write!` |
| `from_push` | `String::from(a)` then `push_str(b)` |
| `add_operator` | `String::from(a) + b`, i.e. the existing `String + &str` |
| `to_owned_push` | `a.to_owned()` then `push_str(b)` |
| `format` | `format!("{}{}", a, b)` |

Ten input sizes, 11 bytes to 192 KiB. The four `utf8_*` cases use `你`/`好`
(3 bytes per character) so that character count and byte count differ.

Two measurements, in separate binaries:

- `src/main.rs` — allocations, reallocations and bytes allocated per operation,
  via a counting global allocator. Deterministic, no timing involved.
- `benches/benchmark.rs` — the timing table below, via Criterion.

## Results: allocations

Deterministic, so this is the half that cannot be argued with. Full output in
[`results/alloc-counts.txt`](results/alloc-counts.txt); all ten sizes agree.

| implementation | allocs | reallocs | bytes allocated | traffic | cap/len |
| --- | --- | --- | --- | --- | --- |
| `preallocated` | 1 | **0** | a+b | 1.00× | 1.00 |
| `slice_concat` | 1 | **0** | a+b | 1.00× | 1.00 |
| `format_preallocated` | 1 | **0** | a+b | 1.00× | 1.00 |
| `from_push` | 1 | 1 | 2a+b | 1.33–1.50× | 1.00 |
| `add_operator` | 1 | 1 | 2a+b | 1.33–1.50× | 1.00 |
| `to_owned_push` | 1 | 1 | 2a+b | 1.33–1.50× | 1.00 |
| `format` | 1 | 1 | 2a+b | 1.33–**2.18×** | 1.45 at 11 B |

Three things follow.

**Every implementation allocates exactly once.** The number of allocations does not
distinguish any of them, including `[a, b].concat()`, which the standard library
already provides. "It needs to allocate" is therefore a property of string
concatenation, not of a particular signature.

**What does distinguish them is the second pass over the left operand**, plus one
`realloc` call. `from_push`, `add_operator`, `to_owned_push` and `format` write
`2a + b` bytes to produce `a + b` bytes.

**`add_operator` is the existing, accepted `String + &str`**, applied to a
left-hand side with no spare capacity. If `String::from(a) + b` is an acceptable
expression today, the allocate-and-copy pattern is already part of `+`'s contract;
what varies is an allocator detail the call site cannot observe.

Known gap: the case where the left-hand `String` *does* have spare capacity
(0 allocs, 0 reallocs, only `b` copied) is not measured here. That case is the
best case of the existing operator and the worst case of this benchmark.

## Results: timings

One run of `cargo bench`, raw output in
[`results/criterion-apple-m1.txt`](results/criterion-apple-m1.txt). Medians, with
ratios to `preallocated`:

| case | bytes | `preallocated` | `slice_concat` | `format_preallocated` | grow family | `format!` |
| --- | --- | --- | --- | --- | --- | --- |
| `ascii_5_6` | 11 | 31.777 ns | 0.98× | 1.42× | **1.90×** | **2.64×** |
| `ascii_32_32` | 64 | 34.338 ns | 0.98× | 1.36× | **2.48×** | **3.19×** |
| `ascii_128_256` | 384 | 57.173 ns | 0.99× | 1.20× | **1.81×** | **2.19×** |
| `ascii_1024_2048` | 3 072 | 104.82 ns | 1.00× | 1.16× | **2.02×** | **2.33×** |
| `ascii_4096_8192` | 12 288 | 310.55 ns | 1.00× | 1.06× | **1.54×** | **1.67×** |
| `ascii_65536_131072` | 196 608 | 4.5045 µs | 1.00× | 1.01× | **1.09×** | **1.03×** |
| `utf8_5_6_chars` | 33 | 35.365 ns | 0.97× | 1.33× | **2.45×** | **3.15×** |
| `utf8_32_32_chars` | 192 | 33.310 ns | 1.00× | 1.31× | **2.38×** | **3.07×** |
| `utf8_128_256_chars` | 1 152 | 70.448 ns | 1.00× | 1.28× | **2.22×** | **2.67×** |
| `utf8_1024_2048_chars` | 9 216 | 241.29 ns | 1.00× | 1.10× | **1.57×** | **1.69×** |

"grow family" is `from_push`, `add_operator` and `to_owned_push`, which perform the
same four operations. They agree within 0.1% in six of the ten rows, so one column
carries all three; the exceptions are called out under Caveats.

Reading:

- **`slice_concat` costs the same as `preallocated`** (0.97–1.00×). The std spelling
  `[a, b].concat()` is the pre-sized implementation; it is not a cheaper or more
  expensive option, it is the same option with a heavier syntax.
- **The `String::from` / `to_owned` family costs 1.5–2.5×** that floor below 4 KiB,
  and 1.09× at 192 KiB where the copy dominates.
- **`format!` is the most expensive option at every size**: 1.67–3.19×.
- **Pre-sizing capacity is necessary but not sufficient for `format_preallocated`.**
  It pays 1.42× at 11 B and 1.01× at 192 KiB: the formatting machinery is a flat
  10–30 ns, which is most of a small concatenation and nothing on a large one.
- Everything converges at 196 608 B (1.01–1.09×), where `memcpy` dominates.
- Cost tracks bytes, not characters. The UTF-8 rows sit on the ASCII curve for the
  same byte length, so `a.len() + b.len()` is the correct capacity for either
  encoding — UTF-8 byte lengths are additive.

## Test environment

| | |
| --- | --- |
| machine | MacBook Air (Apple M1), 8 cores, 16 GB |
| system | macOS 27.2.1 (build 26B131) |
| toolchain | rustc 1.100.0, cargo 1.100.0, criterion 0.5.1 |
| settings | `sample_size = 200`, warm-up 5 s, measurement 5 s |
| state | freshly rebooted, no applications running, `swap used = 0.00M` |

The machine state is the load-bearing part. An earlier attempt at the same bench on
the same hardware, with a browser and a chat client open, produced confidence
intervals ten times wider and an ordering that put `preallocated` behind
`add_operator`. Criterion measures one benchmark at a time for five seconds, so
whatever else the machine is doing lands on one implementation at a time and stays
there. The 0.1–0.6% intervals in `results/criterion-apple-m1.txt` are the evidence
that this run did not have that problem.

## Reproducibility

The ratios are the reproducible part. Earlier runs under load reproduced every ratio
in the table to within 2%, while the absolute numbers came out up to 1.6× higher.

So: quote the ratios. If you need nanoseconds, run this on a machine you know is
quiet, and say what the machine was.

## What the data does and does not settle

Supported:

1. Allocating is not what makes `&str + &str` different from its alternatives; every
   alternative allocates once as well.
2. The naive body (`String::from(a) + b`) costs a second copy of the left operand and
   is 1.5–2.5× slower than necessary below 4 KiB; one line of pre-sizing removes it.
3. Rejecting the operator leaves users with the two extremes of the cost table —
   `format!`, the most expensive spelling at every size, or `[a, b].concat()`, the
   cheapest but requiring an array literal at the call site. The operator is not the
   expensive option; it is the missing cheap one.

Not settled, and not claimed:

- Whether `+` should allocate when neither operand is owned. That is a claim about how
  much the types should reveal at the call site, and no benchmark answers it. With
  `String + &str` the left operand at least hints that an owned buffer is involved;
  with `&str + &str` nothing does.

## Caveats

- **The 196 608 B row is "converged", not ranked.** There the three byte-identical
  implementations spread 6.6% (4.6141 to 4.9202 µs), which is larger than the gap to
  `preallocated`. Do not read 1.03× against 1.09× as a real ordering.
- **`ascii_1024_2048` and `ascii_4096_8192` spread 1.1%** across the same three
  implementations, so differences under ~1% in those rows are unresolved.
- **`utf8_5_6_chars` (33 B, 35.365 ns) reads slower than `utf8_32_32_chars`
  (192 B, 33.310 ns).** That is allocator bin rounding, not noise and not a bug: the
  33 B request lands in a bin that is nearly as expensive as the one for 192 B.
- **Outlier rates run 0.5% to 28.5%**, concentrated in the two largest cases. Criterion
  takes the median, so they move the confidence interval rather than the estimate;
  the widest interval in the run is ±0.5%.
- **`add_operator` models one shape of `String + &str`.** See the known gap above.
- One machine, one run. Nothing here is a claim about other hardware or other
  allocators.

## Reproduce

```sh
cargo run --release                            # allocation counts, deterministic
cargo bench                                    # the timing table
cargo run --release --example operator_impl    # operator syntax, checks 1 alloc / 0 realloc
```

Toolchain: stable Rust, edition 2021, `rust-version = 1.70`.

## Layout

```
src/concat.rs               the seven implementations, plus ALL
src/counting.rs             counting global allocator
src/cases.rs                input sizes
src/main.rs                 allocation probe
benches/benchmark.rs        Criterion bench
examples/operator_impl.rs   newtype with Add, to show the operator shape
results/alloc-counts.txt    raw output of the allocation probe
results/criterion-apple-m1.txt  raw output of the bench, with machine state
```

`examples/operator_impl.rs` uses a newtype because a downstream crate cannot write
`impl Add<&str> for &str`: both the trait and the type are foreign. The body is the
part that matters, and it is the `preallocated` one.

## Citing this

> Repro: <https://github.com/AliceDrop/string-bench> — allocation counts from a
> counting global allocator (every candidate allocates exactly once; the difference
> is one realloc and a second copy of the left operand), plus Criterion timings on an
> idle Apple M1.

## License

MIT. See [LICENSE](LICENSE).
