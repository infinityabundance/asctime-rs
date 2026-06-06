# RECEIPT — oracle sweep

**Harness:** `lab/oracle/sweep.py`. Explicit `struct tm` rows → both engines
print `asctime()`'s output; compared as full byte streams.

## Coverage (132 rows)

- All 7 weekday indices + out-of-range (−1, 7, 99) → `"???"`.
- All 12 month indices + out-of-range → `"???"`.
- Day-of-month spacing: 1, 9, 10, 31, 100, −5, 0, `i32::MIN`, `i32::MAX`.
- Year-width branches: year 1, 900, 901, −100, 0, 2000, 9999, 10000, and ±extreme
  (the `%04ld` vs five-space-`%ld` split at −999/9999).
- Time fields: leap second `tm_sec=60`, zeros, 23:59:59, negatives, 100s, `i32::MIN`.
- A 60000-day spread of realistic (consistent) dates.

## Result

```
rows=132
full-stream byte-identical: True
```

## Reproduce

```
cc -I lab/admit/tzdb-2026b -o lab/oracle/asctime_harness lab/oracle/asctime_harness.c lab/admit/tzdb-2026b/asctime.c lab/admit/tzdb-2026b/localtime.c
cargo build --release --example rows
python3 lab/oracle/sweep.py
```
