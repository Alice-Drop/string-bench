//! Allocation counts and timings for Rust string concatenation strategies.
//!
//! The repository answers one question: when concatenating two borrowed strings,
//! what does each implementation actually cost? It is the supporting evidence for
//! a discussion about whether `Add<&str>` should be implemented for `&str`.
//!
//! - [`concat`] holds the candidate implementations.
//! - [`counting`] holds a counting global allocator, used by the binary and examples.
//! - [`cases`] holds the input sizes shared by every measurement.

pub mod cases;
pub mod concat;
pub mod counting;
