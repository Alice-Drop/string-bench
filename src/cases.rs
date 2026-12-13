//! Input sizes shared by the allocation probe and the Criterion bench.
//!
//! The UTF-8 cases exist to separate character count from byte count: `你` and
//! `好` are 3 bytes each, so `utf8_5_6_chars` is 33 bytes, not 11.

pub struct TestCase {
    pub name: &'static str,
    pub a: String,
    pub b: String,
}

impl TestCase {
    pub fn ascii(name: &'static str, a_len: usize, b_len: usize) -> Self {
        Self {
            name,
            a: "a".repeat(a_len),
            b: "b".repeat(b_len),
        }
    }

    pub fn utf8(name: &'static str, a_chars: usize, b_chars: usize) -> Self {
        Self {
            name,
            a: "你".repeat(a_chars),
            b: "好".repeat(b_chars),
        }
    }

    pub fn total_bytes(&self) -> usize {
        self.a.len() + self.b.len()
    }
}

pub fn all() -> Vec<TestCase> {
    vec![
        TestCase::ascii("ascii_5_6", 5, 6),
        TestCase::ascii("ascii_32_32", 32, 32),
        TestCase::ascii("ascii_128_256", 128, 256),
        TestCase::ascii("ascii_1024_2048", 1024, 2048),
        TestCase::ascii("ascii_4096_8192", 4096, 8192),
        TestCase::ascii("ascii_65536_131072", 65536, 131072),
        TestCase::utf8("utf8_5_6_chars", 5, 6),
        TestCase::utf8("utf8_32_32_chars", 32, 32),
        TestCase::utf8("utf8_128_256_chars", 128, 256),
        TestCase::utf8("utf8_1024_2048_chars", 1024, 2048),
    ]
}
