/// Max Supported Memory Regions provided by Firmware
/// Refer:
/// - https://docs.kernel.org/core-api/boot-time-mm.html
/// - https://github.com/torvalds/linux/blob/2061f18ad76ecaddf8ed17df81b8611ea88dbddd/mm/memblock.c#L31
pub const MAX_INIT_MEMBLOCKS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionType {
    Usable,
    Reserved,
    AcpiReclaimable,
    Nvs,
    BadMemory,
    KernelCode,
    Bootloader, // Includes Multiboot structure itself
    Module,     // Initramfs or other modules
    Unknown,
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub start: usize,
    pub end: usize,
    pub region_type: RegionType,
}

impl MemoryRegion {
    pub const fn empty() -> Self {
        Self {
            start: 0,
            end: 0,
            region_type: RegionType::Unknown,
        }
    }
}

pub struct KernelBootInfo {
    pub memblocks: [MemoryRegion; MAX_INIT_MEMBLOCKS],
    pub memblock_count: usize,
}
