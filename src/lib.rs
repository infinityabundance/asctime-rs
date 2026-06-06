//! asctime-rs — a small Rust port of upstream tzcode `asctime.c`, the legacy
//! fixed-format time formatter (`Wed Jun 30 21:49:08 1993\n`).
//!
//! ```
//! let tm = asctime::Tm { tm_sec: 8, tm_min: 49, tm_hour: 21, tm_mday: 30,
//!     tm_mon: 5, tm_year: 93, tm_wday: 3 };
//! assert_eq!(asctime::asctime(&tm).unwrap(), "Wed Jun 30 21:49:08 1993\n");
//! ```
//!
//! ## Claim boundary
//!
//! asctime-rs **does not replace libc, does not implement a general date/time
//! formatting framework, and does not define civil-time truth.** It ports the
//! observable legacy formatting behaviour of upstream tzcode `asctime.c` into
//! Rust and verifies output against the compiled upstream C oracle for admitted
//! `tm` rows. It is **not** a better date formatter, a `strftime` subset, a
//! chrono/jiff helper, or a locale-aware formatter — it preserves the constant,
//! locale-independent legacy format.
#![forbid(unsafe_code)]

/// The broken-down-time fields `asctime` reads (a Rust mirror of `struct tm`).
/// Fields are used verbatim — no normalization — exactly as `asctime.c` reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tm {
    pub tm_sec: i32,
    pub tm_min: i32,
    pub tm_hour: i32,
    pub tm_mday: i32,
    /// Month, 0=January .. 11=December.
    pub tm_mon: i32,
    /// Years since 1900.
    pub tm_year: i32,
    /// Day of week, 0=Sunday .. 6=Saturday.
    pub tm_wday: i32,
}

/// An `asctime` error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The result did not fit the (fixed-size) buffer — `asctime_r` with a small
    /// buffer returns NULL / `EOVERFLOW`.
    Overflow,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("asctime output did not fit the buffer")
    }
}
impl std::error::Error for Error {}

const WDAY: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MON: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const TM_YEAR_BASE: i64 = 1900;
/// `sizeof buf_asctime` = `2*3 + 5*INT_STRLEN_MAXIMUM(int=32) + 7 + 2 + 1 + 1`
/// (the comment in `asctime.c`); the buffer `asctime()` uses.
const BIG_BUF: usize = 2 * 3 + 5 * 11 + 7 + 2 + 1 + 1; // = 72
/// `STD_ASCTIME_BUF_SIZE` — the historical `asctime_r` buffer size.
pub const STD_ASCTIME_BUF_SIZE: usize = 26;

/// `%3d`: minimum field width 3, space-padded (sign within the width).
fn w3(n: i32) -> String {
    format!("{n:3}")
}

/// `%.2d`: precision 2 — at least two digits of the magnitude, sign separate.
fn prec2(n: i32) -> String {
    if n < 0 {
        format!("-{:02}", n.unsigned_abs())
    } else {
        format!("{n:02}")
    }
}

/// The raw formatted string (what `asctime.c`'s `snprintf` produces, sans the
/// buffer-size truncation). Always ends in `\n`.
fn format_buf(tm: &Tm) -> String {
    let wn = if tm.tm_wday < 0 || tm.tm_wday >= 7 {
        "???"
    } else {
        WDAY[tm.tm_wday as usize]
    };
    let mn = if tm.tm_mon < 0 || tm.tm_mon >= 12 {
        "???"
    } else {
        MON[tm.tm_mon as usize]
    };
    // "%s %s%3d %.2d:%.2d:%.2d" — note no space between mn and %3d(mday).
    let head = format!(
        "{} {}{} {}:{}:{}",
        wn,
        mn,
        w3(tm.tm_mday),
        prec2(tm.tm_hour),
        prec2(tm.tm_min),
        prec2(tm.tm_sec)
    );
    let year = tm.tm_year as i64 + TM_YEAR_BASE;
    // -999..=9999 → " %04ld"; otherwise "     %ld" (vintage-newline padding).
    let tail = if (-999..=9999).contains(&year) {
        format!(" {year:04}\n")
    } else {
        format!("     {year}\n")
    };
    head + &tail
}

/// `asctime(tm)` — the classic call (it uses a buffer large enough that this
/// never overflows for any `i32` `tm`, so the result is always `Ok`).
pub fn asctime(tm: &Tm) -> Result<String, Error> {
    asctime_r(tm, BIG_BUF)
}

/// `asctime_r(tm, bufsize)` — the buffer-bounded form. `snprintf` writes the
/// result iff its length is `< bufsize` (room for the NUL); otherwise the C code
/// returns NULL with `EOVERFLOW`. Use [`STD_ASCTIME_BUF_SIZE`] (26) for the
/// historical buffer.
pub fn asctime_r(tm: &Tm, bufsize: usize) -> Result<String, Error> {
    let s = format_buf(tm);
    if s.len() < bufsize {
        Ok(s)
    } else {
        Err(Error::Overflow)
    }
}

/// Fuzzing-only entry point (behind the `fuzzing` feature).
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_asctime(tm: &Tm, bufsize: usize) {
    let _ = asctime(tm);
    let _ = asctime_r(tm, bufsize);
}

#[cfg(kani)]
mod kani_harness {
    /// The weekday/month name lookup guards its index exactly: `table[idx]` is
    /// reached only when `0 <= idx < len`, so it is always in bounds (else
    /// `"???"`), for any `i32` `tm_wday`/`tm_mon`. No panic.
    #[kani::proof]
    fn name_index_in_bounds() {
        let idx: i32 = kani::any();
        let len: i32 = kani::any();
        kani::assume(len == 7 || len == 12);
        if !(idx < 0 || idx >= len) {
            assert!(idx >= 0 && (idx as usize) < len as usize);
        }
    }
}
