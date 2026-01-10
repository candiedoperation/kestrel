#![no_std]
#![no_main]

// Module declarations
mod arch;
mod firmware;
mod hal;
mod kernel;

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

// Re-export exec_kernel_core so arch can call it
pub use kernel::exec_kernel_core;

// Panic handler
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    kernel::panic::panic_handler(info)
}
