#![no_std]
#![no_main]

extern crate alloc;
use alloc::collections::VecDeque;
use core::cell::UnsafeCell;
use syro_crt::*;
use syro_service::*;

struct Queue(UnsafeCell<VecDeque<String>>);
unsafe impl Sync for Queue {}
static QUEUE: Queue = Queue(UnsafeCell::new(VecDeque::new()));

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("notify", |arg| {
        unsafe {
            let q = &mut *QUEUE.0.get();
            if let Some(msg) = arg.strip_prefix("send:") {
                if q.len() < 16 {
                    q.push_back(String::from(msg));
                }
                return String::from("queued");
            }
            if arg == "list" {
                let mut out = String::new();
                for m in q.iter() {
                    out.push_str(m);
                    out.push('|');
                }
                return out;
            }
            if arg == "clear" {
                q.clear();
                return String::from("cleared");
            }
        }
        String::from("notify ok")
    })
}
