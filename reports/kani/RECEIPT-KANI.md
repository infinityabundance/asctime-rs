# RECEIPT — Kani

**Tool:** `cargo-kani 0.67.0`. **Harness:** `name_index_in_bounds`.

Proves the weekday/month name lookup indexes its table (`len` 7 or 12) only when
`0 <= idx < len`, so it is always in bounds for any `i32` `tm_wday`/`tm_mon` (else
`"???"`). Reduced-surface pure arithmetic.

```
VERIFICATION:- SUCCESSFUL   (0 of 1 failed)
```

Reproduce: `cargo kani --harness name_index_in_bounds`.
