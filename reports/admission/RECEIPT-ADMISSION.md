# RECEIPT — admission (tzdb-2026b)

| Artifact | sha256 |
|----------|--------|
| `tzdb-2026b.tar.lz` (bundle) | `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` |
| `asctime.c` (158 lines) | `4ed8cecb4aa5227cf3f330b9f7b002adc64ff5a55b46b438e524eb23cf26a9f3` |
| oracle harness binary | `efdb869a1473db1e…` |

- **Signature:** bundle OpenPGP **GOODSIG/VALIDSIG**, key `7E37 92A9 D8AC F7D6
  33BC 1588 ED97 E90E 62AA 7E34` ("Paul Eggert").
- **Build:** `cc -I<src> -o asctime_harness asctime_harness.c asctime.c localtime.c`
  (asctime.c's `ctime_r` references `localtime_r`; needs `tzdir.h`); `gcc 16.1.1`.
  The harness feeds explicit `struct tm` rows and prints `asctime()`'s output.
- **Locale:** `LC_ALL=C.UTF-8` (asctime output is locale-independent by design).
- Bundle / source / harness are **pinned by hash, never vendored**.
