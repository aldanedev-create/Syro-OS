//! Syro OS console shell (`/bin/shell`).
//!
//! Reads lines from the console (serial/keyboard tty) and executes them with
//! the shared command interpreter.

#![no_std]
#![no_main]

extern crate alloc;

use syro_commands::Shell;
use syro_crt::*;

fn print_line(s: &str) {
    println!("{}", s);
}

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    println!("Syro OS shell 0.1.0 - type 'help' for commands");
    let mut shell = Shell::new();
    let mut line = String::new();
    loop {
        print!("{} $ ", shell.cwd);
        line.clear();
        loop {
            let mut b = [0u8; 1];
            match read(0, &mut b) {
                Ok(0) => {
                    yield_now();
                }
                Ok(_) => match b[0] {
                    b'\r' | b'\n' => {
                        println!("");
                        break;
                    }
                    0x7f | 0x08 => {
                        if !line.is_empty() {
                            line.pop();
                            print!("\x08 \x08");
                        }
                    }
                    0x03 => {
                        line.clear();
                        println!("^C");
                        break;
                    }
                    c if c >= 0x20 => {
                        line.push(c as char);
                        print!("{}", c as char);
                    }
                    _ => {}
                },
                Err(_) => yield_now(),
            }
        }
        if !line.is_empty() {
            shell.exec(&line, &mut print_line);
        }
    }
}
