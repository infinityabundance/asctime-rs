# STATUS — asctime-rs

**Campaign:** ASCTIME-RS.1 — port upstream tzcode `asctime.c` legacy fixed-format
formatting to memory-safe Rust (the `asctime` crate), oracle-first.

**State:** ✅ complete. Byte-identical output vs the compiled upstream `asctime.c`
oracle across the tm-row matrix; Kani index bound; fuzz clean.

## Evidence ledger

| Axis | Result |
|------|--------|
| Oracle sweep (explicit tm rows) | **132/132 byte-identical** |
| — weekday/month indices + out-of-range → "???" | match |
| — day spacing, year-width branches, leap sec, extreme fields | match |
| Kani | `name_index_in_bounds` verified (0 failed) |
| Fuzz | `asc` (tm × buffer) · 8.8M runs · 0 crashes |
| Tests | 5 (`cargo test`) |
| `fmt` / `clippy -D warnings` | clean |
| Runtime dependencies | 0 |
| `unsafe` | forbidden (`#![forbid(unsafe_code)]`) |

## What the port covers

The exact `asctime.c` format: `"%s %s%3d %.2d:%.2d:%.2d %04ld\n"` for actual years
−999..9999, the five-space `%ld` variant beyond, `"???"` for out-of-range
wday/mon, the C-printf nuances (`%3d` width-space, `%.2d` precision/sign-separate,
`%04ld` width-zero), and the buffer/`EOVERFLOW` return (`asctime_r`). `asctime()`
uses the 72-byte buffer that, per the source's sizing comment, never overflows
for any `i32` `tm`.

## Pinned admission (tzdb-2026b)

| Artifact | sha256 |
|----------|--------|
| `asctime.c` (158 lines) | `4ed8cecb4aa5227cf3f330b9f7b002adc64ff5a55b46b438e524eb23cf26a9f3` |
| oracle harness binary | `efdb869a1473db1e…` (cc/gcc 16.1.1; links asctime.c + localtime.c) |
| bundle `tzdb-2026b.tar.lz` | `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` (GOODSIG) |

## Non-claims

- Not libc; not a general formatter; not civil-time truth.
- The constant legacy format only; behaviour for out-of-range years is undefined
  in ISO C/POSIX (we reproduce `asctime.c`'s defined choice). Deferred sibling:
  DIFFTIME-RS.1, POSIX-TZ-RUNTIME.1.
