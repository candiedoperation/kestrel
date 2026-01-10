use crate::firmware::traits::MemoryDiscovery;
use crate::hal::bootdef::MemoryRegion;

/*
 * BIOS memory discovery implementation.
 * Uses E820 memory map or Multiboot memory info.
 */
pub struct BiosMemory;

/* Static instance */
pub static INSTANCE: BiosMemory = BiosMemory;

impl MemoryDiscovery for BiosMemory {
    fn get_memory_map(&self) -> &[MemoryRegion] {
        // TODO: Return BIOS/Multiboot memory map
        &[]
    }
}
