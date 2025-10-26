#![no_std]
#![no_main]
#![feature(lang_items)]

extern crate alloc;

mod global_allocator;
mod intrinsics;

use core::panic::PanicInfo;
use alloc::vec::Vec;
use alloc::string::ToString;

fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Panic handler - required in no_std environments
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Exception handling personality - required for unwinding (even with panic=abort)
#[lang = "eh_personality"]
extern "C" fn eh_personality() {}

// Entry point for bare metal - replaces the standard main()
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // The return type `!` means this function never returns
    let _result = add(2, 3);
    
    // Try to exhaust the arena by pushing many strings
    // The arena is 128KB, so we'll keep allocating until it crashes
    let mut v = Vec::new();
    let mut count = 0;
    
    loop {
        // Push a reasonably sized string to fill up memory
        //if count <= 100 {
            v.push("This is a test string that will consume memory from our 128KB arena!".to_string());
        //}
        count += 1;
        // This will eventually crash when the allocator runs out of memory
        // The panic handler will then trap in an infinite loop
    }
}
