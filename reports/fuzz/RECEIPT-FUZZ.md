# RECEIPT — fuzz

**Tool:** `cargo-fuzz 0.13.1` (libFuzzer + ASan), Rust nightly.
**Target:** `fuzz/fuzz_targets/asc.rs` → `asctime::__fuzz_asctime` — arbitrary
`tm` fields (7 `i32`s) × buffer sizes, exercising `asctime` and `asctime_r`.
Detached crate (empty `[workspace]`); the parent gate never builds it (verified).

## Result

```
Done 8852474 runs in 41 seconds — 0 crashes
```

0 crashes / 0 panics. Reproduce: `cargo +nightly fuzz run asc -- -max_total_time=40`.
