//! أدوات الطرفية
use std::io::{self, Write};

pub const RESET: &str = "\x1b[0m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const CYAN: &str = "\x1b[38;2;0;81;255m"; // Youby blue #0051ff

pub fn header(title: &str) {
    print!("\x1b[2J\x1b[H");
    let line = "=".repeat(40);
    println!("{CYAN}{line}{RESET}\n  {title}\n{CYAN}{line}{RESET}");
}

pub fn ask(prompt: &str) -> String {
    print!(" {GREEN}{prompt}{RESET} ");
    let _ = io::stdout().flush();
    let mut s = String::new();
    // إغلاق الإدخال (EOF) = خروج، حتى لا تدور القائمة للأبد
    if matches!(io::stdin().read_line(&mut s), Ok(0) | Err(_)) { std::process::exit(0); }
    s.trim().to_string()
}

pub fn pause() { ask("Press Enter to continue..."); }

/// اختيار رقم من قائمة
pub fn pick<'a>(items: &'a [String]) -> Option<&'a String> {
    for (i, item) in items.iter().enumerate() { println!("  [{}] {item}", i + 1); }
    let n: usize = ask("Select number:").parse().ok()?;
    items.get(n.checked_sub(1)?)
}
