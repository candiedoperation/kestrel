use crate::hal::bootdef::MemoryRegion;

/// Memory discovery trait for getting firmware memory map
pub trait MemoryDiscovery {
    /// Get memory map from firmware
    fn get_memory_map(&self) -> &[MemoryRegion];
}
