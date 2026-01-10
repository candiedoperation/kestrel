pub mod boot;
pub mod memory;
pub mod panic;

use crate::hal::bootdef::KernelBootInfo;
use crate::kernel::memory::allocator::buddy::BuddyAllocator;

#[no_mangle]
pub fn exec_kernel_core(kboot_info: &KernelBootInfo) -> ! {
    crate::debug_print("core kernel started\n");
    boot::discover_memory();

    let buddy_allocator = BuddyAllocator::init(&kboot_info);
    let _frame = buddy_allocator.allocate_frames(0);
    crate::debug_print("Frame Allocated!\n");

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
