# RECEIPT — ASCTIME-RS.1

**Goal.** Port upstream tzcode `asctime.c` legacy fixed-format formatting to
memory-safe Rust (the `asctime` crate), oracle-first: exact-output parity vs a
compiled upstream C oracle for explicit `tm` rows, with the buffer/`EOVERFLOW`
behaviour, Kani, and fuzz.

**Result.** ✅ Complete. asctime-rs reproduces the upstream `asctime.c` oracle
**byte-for-byte** across 132 `tm` rows (all weekday/month indices + out-of-range,
day spacing, year-width branches, leap second, extreme fields, a 60000-day date
spread); the name-table index is Kani-proven; fuzzing ran 8.8M executions clean.
Zero runtime deps; `#![forbid(unsafe_code)]`.

## Method (oracle-first)

1. **Admit** tzdb-2026b (`ffad46a0…`, GOODSIG); read `asctime.c` (158 lines,
   `4ed8cecb…`); build a C harness linking it (+ localtime.c, for `ctime_r`) fed
   **explicit `struct tm` rows**, printing `asctime()`'s output. See
   `reports/admission/`.
2. **Port** to native Rust (no deps): the exact format string + branch logic +
   the C-printf width/precision nuances, cited to `asctime.c`.
3. **Verify** the tm-row sweep (`reports/asctime-oracle/`).
4. **Kani** (`reports/kani/`) + **fuzz** (`reports/fuzz/`).

## Diagnosed from the source (not guessed)

- Format `"%s %s%3d %.2d:%.2d:%.2d %04ld\n"` for actual year ∈ −999..9999; else
  `"%s %s%3d %.2d:%.2d:%.2d     %ld\n"` (five-space vintage-newline padding).
- `"???"` for `tm_wday`/`tm_mon` out of range.
- `%3d` = width 3 space-pad; `%.2d` = precision 2 (sign **outside** the two-digit
  magnitude, e.g. −1 → `-01`); `%04ld` = width 4 zero-pad (sign within).
- `asctime()` uses a 72-byte buffer (`2*3 + 5*INT_STRLEN_MAXIMUM + 7 + 2 + 1 + 1`)
  that never overflows for any `i32` `tm`; `asctime_r(tm, 26)` returns
  `Err(Overflow)` (C's `EOVERFLOW`) for a 5-digit year.

## Gate

`cargo test` 5 passed · `cargo fmt --check` clean · `cargo clippy --all-targets
-- -D warnings` clean · `cargo kani` verified · release `overflow-checks = true`.

## Non-claims

Not libc; not a general date/time formatter; not civil-time truth. The constant
legacy format only; out-of-range-year behaviour is ISO-C/POSIX-undefined and we
reproduce `asctime.c`'s defined choice.
