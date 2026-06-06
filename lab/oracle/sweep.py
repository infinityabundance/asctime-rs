#!/usr/bin/env python3
"""ASCTIME-RS.1 oracle sweep: asctime-rs vs compiled upstream asctime.c.

Explicit `struct tm` rows (sec min hour mday mon year wday) → both engines print
asctime()'s output; compared as full byte streams.
"""
import os, subprocess, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
H = os.path.join(ROOT, "lab/oracle/asctime_harness")
R = os.path.join(ROOT, "target/release/examples/rows")

rows = []
# All 7 weekday indices + 2 out-of-range, all 12 month indices + 2 out-of-range.
for wd in list(range(7)) + [-1, 7, 99]:
    rows.append(f"8 49 21 30 5 93 {wd}")
for mo in list(range(12)) + [-1, 12, 99]:
    rows.append(f"0 0 12 15 {mo} 123 6")
# Day-of-month spacing (single/double/triple digit, negative, extreme).
for d in [1, 9, 10, 31, 100, -5, 0, -2147483648, 2147483647]:
    rows.append(f"0 0 0 {d} 0 100 1")
# Year widths / extremes (tm_year so that actual = year+1900).
for y in [-1900, -1899, -1000, -901, -900, 0, 100, 1, 8099, 8100, 9999, -2147483648, 2147483647, 2147481747]:
    rows.append(f"0 0 0 1 0 {y} 1")
# Time fields incl. leap second and out-of-range.
for (s, m, h) in [(60, 59, 23), (0, 0, 0), (59, 59, 23), (-5, -1, 25), (100, 100, 100), (-2147483648, 0, 0)]:
    rows.append(f"{s} {m} {h} 1 0 123 0")
# A spread of realistic dates.
import datetime
base = datetime.date(1970, 1, 1)
for k in range(0, 60000, 777):
    d = base + datetime.timedelta(days=k)
    wd = (d.weekday() + 1) % 7  # python Mon=0 → tm Sun=0
    rows.append(f"30 15 13 {d.day} {d.month-1} {d.year-1900} {wd}")

inp = "\n".join(rows) + "\n"
def run(b):
    p = subprocess.run([b], input=inp.encode(), stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, env=dict(os.environ, LC_ALL="C.UTF-8"))
    return p.stdout

o = run(H)
r = run(R)
ok = (o == r)
print(f"rows={len(rows)}")
print(f"full-stream byte-identical: {ok}")
if not ok:
    ol, rl = o.decode("utf-8","replace").splitlines(), r.decode("utf-8","replace").splitlines()
    shown = 0
    for i, (a, b) in enumerate(zip(ol, rl)):
        if a != b and shown < 20:
            print(f"  row {i} ({rows[i] if i < len(rows) else '?'}):\n    oracle={a!r}\n    rs    ={b!r}")
            shown += 1
    if len(ol) != len(rl):
        print(f"  LINE COUNT oracle={len(ol)} rs={len(rl)}")
sys.exit(0 if ok else 1)
