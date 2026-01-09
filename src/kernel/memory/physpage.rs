#[cfg(feature = "page-metadata")]
use core::sync::atomic::{AtomicU32, Ordering};

/// Flags for physical page state
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageFlags {
    Free = 0,      // Page is in buddy free lists
    Allocated = 1, // Page is allocated
    Slab = 2,      // Page is used by slab allocator
    PageTable = 3, // Page is used for page tables
    Reserved = 4,  // Page is reserved (firmware, etc.)
}

/// Metadata for a single physical page frame.
///
/// This structure tracks the state of each 4 KB page in physical memory.
/// When the `page-metadata` feature is enabled, an array of these structures
/// is maintained to allow O(1) buddy merging checks.
#[repr(C)]
pub struct PhysicalPage {
    /// Current state of the page
    flags: PageFlags,

    /// Buddy order if free (0-10 for 4 KB to 4 MB)
    order: u8,

    /// Reference count - how many virtual mappings point to this page
    /// Only available with page-metadata feature
    #[cfg(feature = "page-metadata")]
    ref_count: AtomicU32,

    /// Padding to maintain struct size consistency
    #[cfg(not(feature = "page-metadata"))]
    _padding: u32,

    /// Reserved for future use (alignment to 8 bytes)
    _reserved: u16,
}

impl PhysicalPage {
    /// Create a new page in reserved state
    pub const fn new() -> Self {
        Self {
            flags: PageFlags::Reserved,
            order: 0,
            #[cfg(feature = "page-metadata")]
            ref_count: AtomicU32::new(0),
            #[cfg(not(feature = "page-metadata"))]
            _padding: 0,
            _reserved: 0,
        }
    }

    /// Check if page is free
    pub fn is_free(&self) -> bool {
        self.flags == PageFlags::Free
    }

    /// Get the buddy order if page is free
    pub fn get_order(&self) -> u8 {
        self.order
    }

    /// Mark page as free with given buddy order
    pub fn mark_free(&mut self, order: u8) {
        self.flags = PageFlags::Free;
        self.order = order;
    }

    /// Mark page as allocated
    pub fn mark_allocated(&mut self) {
        self.flags = PageFlags::Allocated;
        #[cfg(feature = "page-metadata")]
        self.ref_count.store(1, Ordering::Release);
    }

    /// Increment reference count (for shared pages)
    #[cfg(feature = "page-metadata")]
    pub fn inc_ref(&self) -> u32 {
        self.ref_count.fetch_add(1, Ordering::AcqRel)
    }

    /// Decrement reference count, returns true if page should be freed
    #[cfg(feature = "page-metadata")]
    pub fn dec_ref(&self) -> bool {
        self.ref_count.fetch_sub(1, Ordering::AcqRel) == 1
    }

    /// Get current reference count
    #[cfg(feature = "page-metadata")]
    pub fn ref_count(&self) -> u32 {
        self.ref_count.load(Ordering::Acquire)
    }
}

/// Global page metadata array (initialized after VMM is ready)
///
/// This is a large array with one entry per physical page frame.
/// For 128 GB RAM, this is ~2 GB of metadata (1.5% overhead).
///
/// The array is virtually contiguous but backed by scattered physical pages,
/// allocated via the buddy allocator and mapped by the VMM.
#[cfg(feature = "page-metadata")]
static mut PAGE_METADATA: Option<&'static mut [PhysicalPage]> = None;

#[cfg(feature = "page-metadata")]
pub fn get_page_metadata(page_idx: usize) -> Option<&'static PhysicalPage> {
    unsafe { PAGE_METADATA.as_ref()?.get(page_idx) }
}

#[cfg(feature = "page-metadata")]
pub fn get_page_metadata_mut(page_idx: usize) -> Option<&'static mut PhysicalPage> {
    unsafe { PAGE_METADATA.as_mut()?.get_mut(page_idx) }
}

// Placeholder for future VMM integration
#[cfg(feature = "page-metadata")]
pub fn init_page_metadata(total_pages: usize) {
    // TODO: Implement after VMM is ready
    // This will:
    // 1. Allocate virtual address range
    // 2. Allocate physical pages from buddy
    // 3. Map them into virtual memory
    // 4. Initialize the array
    crate::debug_print("Page metadata initialization not yet implemented\n");
}
