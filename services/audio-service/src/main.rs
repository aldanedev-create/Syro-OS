#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

use core::cell::UnsafeCell;
struct Counter(UnsafeCell<u32>);
unsafe impl Sync for Counter {}
static PLAYS: Counter = Counter(UnsafeCell::new(0));

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("audio", |arg| {
        unsafe {
            let plays = &mut *PLAYS.0.get();
            if let Some(name) = arg.strip_prefix("play:") {
                *plays += 1;
                // Null sink: accepts the stream and counts it.
                return format!("playing:{}:{}", name, *plays);
            }
            if arg == "status" {
                return format!("sink=null plays={}", *plays);
            }
        }
        String::from("audio ok")
    })
}
