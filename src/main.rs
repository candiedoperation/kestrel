#![no_std]
#![no_main]

// Module declarations
mod arch;
mod firmware;
mod hal;
mod kernel;

// Re-export exec_kernel_core so arch can call it
pub use kernel::exec_kernel_core;

// Panic handler
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    kernel::panic::panic_handler(info)
}
