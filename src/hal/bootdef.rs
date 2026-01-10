/// Max Supported Memory Regions provided by Firmware
/// Refer:
/// - https://docs.kernel.org/core-api/boot-time-mm.html
/// - https://github.com/torvalds/linux/blob/2061f18ad76ecaddf8ed17df81b8611ea88dbddd/mm/memblock.c#L31
pub const MAX_INIT_MEMBLOCKS: usize = 256;
pub const MAX_ARCH_RESERVED_RANGES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionType {
    Usable,
    Reserved,
    AcpiReclaimable,
    FirmwareReclaimable,
    Nvs,
    BadMemory,
    _Module, // Initramfs or other modules
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub range: MemoryRange,
    pub region_type: RegionType,
}

impl MemoryRegion {
    pub const fn empty() -> Self {
        Self {
            region_type: RegionType::Reserved,
            range: MemoryRange { start: 0, end: 0 },
        }
    }
}

pub struct KernelBootInfo {
    pub kernel_range: MemoryRange,
    pub arch_reserved_ranges: [MemoryRange; MAX_ARCH_RESERVED_RANGES],
    pub arch_reserved_ranges_count: usize,
}
