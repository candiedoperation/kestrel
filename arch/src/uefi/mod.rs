use r_efi::efi;

pub mod memory;
pub mod services;
mod systemtable;

pub use memory::{get_memory_map, MemoryMapIter, UefiMemoryDescriptor};
pub use services::BootServices;
pub use systemtable::get_system_table;

/// Static storage for UEFI system table pointer (no allocation available)
static mut SYSTEM_TABLE: Option<*mut efi::SystemTable> = None;

/**
 * Initialize the UEFI abstraction layer with the system table pointer.
 *
 * Must be called once during early boot from the architecture-specific loader (e.g., osloader.rs).
 * Subsequent calls are ignored.
 *
 * # Safety
 * Caller must ensure system_table_ptr points to a valid EFI System Table that remains
 * valid for the kernel's lifetime. Must be called only once before any multi-threading.
 */
pub unsafe fn init(system_table_ptr: *mut efi::SystemTable) {
    if SYSTEM_TABLE.is_none() {
        SYSTEM_TABLE = Some(system_table_ptr);
    }
}

/**
 * Check if the UEFI module has been initialized via init().
 */
pub fn is_initialized() -> bool {
    unsafe { SYSTEM_TABLE.is_some() }
}
