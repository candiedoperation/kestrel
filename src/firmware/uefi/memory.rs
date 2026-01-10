use crate::firmware::traits::MemoryDiscovery;
use crate::hal::bootdef::MemoryRegion;

/*
 * UEFI memory discovery implementation.
 * Uses UEFI memory map from boot services.
 */
pub struct UefiMemory;

/* Static instance */
pub static INSTANCE: UefiMemory = UefiMemory;

impl MemoryDiscovery for UefiMemory {
    fn get_memory_map(&self) -> &[MemoryRegion] {
        // TODO: Return UEFI memory map
        // Access system table via firmware::uefi_system_table()
        &[]
    }
}
