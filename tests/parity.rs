//! Self-contained tests: `Tm` rows + expected output from the compiled upstream
//! `asctime.c` oracle (full sweep: `lab/oracle/sweep.py`, `reports/asctime-oracle/`).

use asctime::{asctime, asctime_r, Error, Tm, STD_ASCTIME_BUF_SIZE};

fn tm(sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32, wday: i32) -> Tm {
    Tm {
        tm_sec: sec,
        tm_min: min,
        tm_hour: hour,
        tm_mday: mday,
        tm_mon: mon,
        tm_year: year,
        tm_wday: wday,
    }
}

#[test]
fn classic_and_spacing() {
    assert_eq!(
        asctime(&tm(8, 49, 21, 30, 5, 93, 3)).unwrap(),
        "Wed Jun 30 21:49:08 1993\n"
    );
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, 70, 4)).unwrap(),
        "Thu Jan  1 00:00:00 1970\n"
    ); // single-digit day → "  1"
    assert_eq!(
        asctime(&tm(0, 0, 0, 9, 0, 100, 1)).unwrap(),
        "Mon Jan  9 00:00:00 2000\n"
    );
    assert_eq!(
        asctime(&tm(0, 0, 0, 31, 11, 124, 2)).unwrap(),
        "Tue Dec 31 00:00:00 2024\n"
    );
}

#[test]
fn out_of_range_names() {
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, 100, 9)).unwrap(),
        "??? Jan  1 00:00:00 2000\n"
    );
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, 100, -1)).unwrap(),
        "??? Jan  1 00:00:00 2000\n"
    );
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 12, 100, 1)).unwrap(),
        "Mon ???  1 00:00:00 2000\n"
    );
}

#[test]
fn year_width_branches() {
    // -999..=9999 → %04ld (zero-padded to 4); negatives keep their sign.
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, -1899, 1)).unwrap(),
        "Mon Jan  1 00:00:00 0001\n"
    ); // year 1
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, -1000, 1)).unwrap(),
        "Mon Jan  1 00:00:00 0900\n"
    ); // year 900
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, -2000, 1)).unwrap(),
        "Mon Jan  1 00:00:00 -100\n"
    ); // year -100
       // beyond 9999 → five spaces + plain %ld.
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, 8100, 1)).unwrap(),
        "Mon Jan  1 00:00:00     10000\n"
    );
    assert_eq!(
        asctime(&tm(0, 0, 0, 1, 0, -3000, 1)).unwrap(),
        "Mon Jan  1 00:00:00     -1100\n"
    );
}

#[test]
fn leap_second_and_extreme_fields() {
    assert_eq!(
        asctime(&tm(60, 59, 23, 30, 5, 116, 4)).unwrap(),
        "Thu Jun 30 23:59:60 2016\n"
    );
    // negative time fields: %.2d keeps the sign outside the 2-digit magnitude.
    assert_eq!(
        asctime(&tm(-5, -1, 25, 1, 0, 100, 1)).unwrap(),
        "Mon Jan  1 25:-01:-05 2000\n"
    );
    // asctime() never overflows for any i32 tm (the big buffer is sized for it).
    assert!(asctime(&tm(
        i32::MIN,
        i32::MIN,
        i32::MIN,
        i32::MIN,
        99,
        i32::MIN,
        99
    ))
    .is_ok());
}

#[test]
fn buffer_bounded_form() {
    // Classic date = 24 chars + '\n' = 25; fits the historical 26-byte buffer.
    let s = asctime_r(&tm(8, 49, 21, 30, 5, 93, 3), STD_ASCTIME_BUF_SIZE).unwrap();
    assert_eq!(s.len(), 25);
    // A 5-digit year overflows the 26-byte buffer.
    assert_eq!(
        asctime_r(&tm(0, 0, 0, 1, 0, 8100, 1), STD_ASCTIME_BUF_SIZE),
        Err(Error::Overflow)
    );
    // The big-buffer form still formats it.
    assert!(asctime(&tm(0, 0, 0, 1, 0, 8100, 1)).is_ok());
}
