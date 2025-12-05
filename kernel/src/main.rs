#![no_std]
#![no_main]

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

#[no_mangle]
pub fn exec_kernel_core(kboot_info: &KernelBootInfo) -> ! {
    // Debug: print a message via QEMU debug console
    debug_print("core kernel started\n");

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
