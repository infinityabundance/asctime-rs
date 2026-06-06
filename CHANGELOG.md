# Changelog

## 0.1.0

Initial release. Rust port of upstream tzcode `asctime.c`.

- `Tm` + `asctime` (classic, big buffer) and `asctime_r` (buffer-bounded,
  `EOVERFLOW`). The exact legacy format incl. the year-width branches, `"???"`
  for out-of-range names, and the C-printf width/precision nuances.
- Verified byte-for-byte against the compiled upstream `asctime.c` oracle
  (sweep 132/132). Kani index bound; cargo-fuzz clean (8.8M runs).
- Zero runtime dependencies; `#![forbid(unsafe_code)]`; `overflow-checks` in release.
