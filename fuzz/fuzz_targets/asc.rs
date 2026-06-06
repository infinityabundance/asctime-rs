#![no_main]
//! Fuzz asctime over arbitrary tm fields × buffer sizes. Must never panic.
use libfuzzer_sys::fuzz_target;
fn i32_at(d: &[u8], i: usize) -> i32 {
    let mut b = [0u8; 4];
    for k in 0..4 { b[k] = *d.get(i * 4 + k).unwrap_or(&0); }
    i32::from_le_bytes(b)
}
fuzz_target!(|data: &[u8]| {
    let tm = asctime::Tm {
        tm_sec: i32_at(data, 0), tm_min: i32_at(data, 1), tm_hour: i32_at(data, 2),
        tm_mday: i32_at(data, 3), tm_mon: i32_at(data, 4), tm_year: i32_at(data, 5),
        tm_wday: i32_at(data, 6),
    };
    let bufsize = (*data.get(28).unwrap_or(&26) as usize).max(1);
    asctime::__fuzz_asctime(&tm, bufsize);
});
