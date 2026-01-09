pub const PAGE_SIZE: usize = 4096;
pub const BITS_PER_WORD: usize = 64;

// Define Physical Address wrapper to prevent math errors
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(C)]
pub struct PhysAddr(pub usize);

impl PhysAddr {
    pub fn as_usize(&self) -> usize {
        self.0
    }
}
