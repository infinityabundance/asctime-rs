//! Print asctime-rs output for tm rows (sec min hour mday mon year wday), one
//! per stdin line — matching the C harness (output includes the trailing '\n').
use asctime::{asctime, Tm};
use std::io::Read;
fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 7 {
            continue;
        }
        let g = |i: usize| f[i].parse::<i32>().unwrap_or(0);
        let tm = Tm {
            tm_sec: g(0),
            tm_min: g(1),
            tm_hour: g(2),
            tm_mday: g(3),
            tm_mon: g(4),
            tm_year: g(5),
            tm_wday: g(6),
        };
        match asctime(&tm) {
            Ok(s) => print!("{s}"),
            Err(_) => println!("NULL"),
        }
    }
}
