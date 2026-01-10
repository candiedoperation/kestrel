use crate::firmware::traits::MemoryDiscovery;
use crate::hal::bootdef::MemoryRegion;

pub struct BiosMemory;
pub static INSTANCE: BiosMemory = BiosMemory;

impl MemoryDiscovery for BiosMemory {
    fn discover(&self, _func: &mut dyn FnMut(MemoryRegion)) {
        // TODO: Implement BIOS memory discovery
    }
}
