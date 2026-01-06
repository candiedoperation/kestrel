#![no_std]
#![no_main]

mod memory;
mod panic;

#[allow(unused_imports)]

/// Write a string to QEMU debug console (port 0xE9).
/// Each byte of the string is sent with an `out` instruction.
pub fn debug_print(s: &str) {
    for &byte in s.as_bytes() {
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
            );
        }
    }
}

use arch as _;
use hal::bootdef::KernelBootInfo;

use crate::memory::allocator::{bitmap::BitmapAllocator, FrameAllocator};

#[no_mangle]
pub fn exec_kernel_core(kboot_info: &KernelBootInfo) -> ! {
    // Debug: print a message via QEMU debug console
    debug_print("core kernel started\n");

    let mut bitmap_allocator = BitmapAllocator::init(&kboot_info);
    let frame = bitmap_allocator.allocate_frame();
    debug_print("Frame Allocated!");

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
