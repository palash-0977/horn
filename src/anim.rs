//! Terminal animation for "horn install". Only used when a person is watching.
use std::{io::{stdout, IsTerminal, Write}, thread, time::{Duration, Instant}};

#[cfg(windows)]
fn enable_ansi() -> bool {
    use std::ffi::c_void;
    extern "system" {
        fn GetStdHandle(n: u32) -> *mut c_void;
        fn GetConsoleMode(h: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: *mut c_void, mode: u32) -> i32;
    }
    unsafe {
        let h = GetStdHandle(-11i32 as u32);
        let mut mode = 0;
        GetConsoleMode(h, &mut mode) != 0 && SetConsoleMode(h, mode | 4) != 0
    }
}
#[cfg(not(windows))]
fn enable_ansi() -> bool { true }

pub fn on() -> bool { stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() && enable_ansi() }

// coral -> amber -> violet, moving with `shift`
fn color(at: usize, shift: usize) -> String {
    const STOPS: [(f32, f32, f32); 3] = [(255.0, 94.0, 120.0), (255.0, 196.0, 61.0), (123.0, 92.0, 255.0)];
    let t = ((at + shift) % 36) as f32 / 12.0;
    let (a, b, f) = (STOPS[t as usize % 3], STOPS[(t as usize + 1) % 3], t.fract());
    let mix = |x: f32, y: f32| (x + (y - x) * f) as u8;
    format!("\x1b[38;2;{};{};{}m", mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}
pub fn gradient(text: &str, shift: usize) -> String {
    text.chars().enumerate().map(|(i, c)| format!("{}{c}", color(i, shift))).collect::<String>() + "\x1b[0m"
}
fn pause(ms: u64) { let _ = stdout().flush(); thread::sleep(Duration::from_millis(ms)); }

pub fn banner() {
    const ART: [&str; 5] = [
        "██  ██   ████   █████   ██   ██",
        "██  ██  ██  ██  ██  ██  ███  ██",
        "██████  ██  ██  █████   ██ █ ██",
        "██  ██  ██  ██  ██ ██   ██  ███",
        "██  ██   ████   ██  ██  ██   ██",
    ];
    println!();
    for (row, line) in ART.iter().enumerate() {
        println!("  {}", gradient(line, row));
        pause(40);
    }
    println!();
}

const SPIN: [char; 4] = ['|', '/', '-', '\\'];

// spins until `done` says the work is finished
pub fn spin(label: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    let mut frame = 0;
    while !done() || start.elapsed() < Duration::from_millis(300) {
        print!("\r  {}{}\x1b[0m {}", color(frame * 2, 0), SPIN[frame % 4], gradient(label, frame));
        pause(50);
        frame += 1;
    }
    println!("\r  \x1b[32mOK\x1b[0m {label}\x1b[K");
}

// one bar per package; each fills up when its download has finished
pub fn bars(names: &[String], done: impl Fn(usize) -> bool) {
    const WIDTH: usize = 28;
    let mut filled = vec![0usize; names.len()];
    let mut frame = 0;
    loop {
        for (i, name) in names.iter().enumerate() {
            let finished = done(i);
            if finished { filled[i] = (filled[i] + 3).min(WIDTH); } else if filled[i] < WIDTH * 3 / 4 { filled[i] += 1; }
            let bar: String = "█".repeat(filled[i]) + &"░".repeat(WIDTH - filled[i]);
            let state = if filled[i] == WIDTH { "\x1b[32mdone\x1b[0m".to_string() } else { SPIN[(frame + i) % 4].to_string() };
            let short: String = name.chars().take(16).collect();
            println!("  {short:<16} {} {state}\x1b[K", gradient(&bar, 36 - frame % 36));
        }
        if filled.iter().all(|f| *f == WIDTH) { break; }
        pause(35);
        frame += 1;
        print!("\x1b[{}A", names.len());
    }
}

pub fn finish(message: &str) {
    const SPARKS: [&str; 4] = ["  .    ", " . * . ", "* . + .", " +   * "];
    for frame in 0..10 {
        print!("\r  {}  {}  {}\x1b[K", gradient(SPARKS[frame % 4], frame * 3), gradient(message, frame * 3), gradient(SPARKS[(frame + 2) % 4], frame * 3));
        pause(60);
    }
    println!("\n");
}