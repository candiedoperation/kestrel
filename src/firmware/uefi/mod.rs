pub mod bootconsole;
pub mod memory;

use crate::firmware::traits::{BootConsole, FirmwareInterface, MemoryDiscovery};
use r_efi::efi;

/* UEFI system table storage (set during firmware initialization) */
static mut SYSTEM_TABLE: *mut efi::SystemTable = core::ptr::null_mut();

/*
 * UEFI firmware implementation.
 * Zero-sized type serving as namespace for UEFI-specific methods.
 */
pub struct UefiFirmware;

impl FirmwareInterface for UefiFirmware {
    fn get_boot_console(&self) -> &'static dyn BootConsole {
        &bootconsole::INSTANCE
    }

    fn get_memory_discovery(&self) -> &'static dyn MemoryDiscovery {
        &memory::INSTANCE
    }

    fn name(&self) -> &'static str {
        "UEFI"
    }
}

/*
 * Initialize UEFI-specific data.
 * Called by firmware::init() when UEFI is detected.
 */
pub(crate) unsafe fn set_system_table(table: *mut efi::SystemTable) {
    SYSTEM_TABLE = table;
}

/* Get UEFI system table (for use by UEFI subsystems) */
pub fn system_table() -> *mut efi::SystemTable {
    unsafe { SYSTEM_TABLE }
}
