use crate::hal::bootdef::MemoryRegion;

/// Memory discovery trait
pub trait MemoryDiscovery {
    /// Discover memory regions provided by firmware.
    ///
    /// This method iterates over the platform-specific memory map, translates
    /// each region into a canonical `MemoryRegion`, and passes it to the
    /// provided callback function.
    ///
    /// The callback pattern is used instead of an Iterator to ensure object safety
    /// and avoid dynamic allocation or enum wrappers.
    fn discover(&self, func: &mut dyn FnMut(MemoryRegion));
}
