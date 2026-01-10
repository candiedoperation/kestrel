pub mod boot;
pub mod memory;
pub mod panic;

use crate::hal::bootdef::KernelBootInfo;
use crate::kernel::memory::allocator::buddy::BuddyAllocator;
use crate::{bootcon_writeln, firmware};

pub const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");

#[no_mangle]
pub fn exec_kernel_core(kboot_info: &KernelBootInfo) -> ! {
    let fw_handle = firmware::handle();

    bootcon_writeln!("=== Starting Kestrel v{} ===", KERNEL_VERSION);
    bootcon_writeln!("Initializing Memory Discovery");
    boot::discover_memory();

    let buddy_allocator = BuddyAllocator::init(&kboot_info);
    let _frame = buddy_allocator.allocate_frames(0);
    bootcon_writeln!("Test Physical Frame Allocated!");

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
