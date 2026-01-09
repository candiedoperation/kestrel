use r_efi::efi;

use crate::arch::uefi::systemtable::get_boot_services;

/**
 * Wrapper around UEFI memory descriptors providing typed fields and helper methods.
 * Provides a cleaner interface than raw EFI structures.
 */
#[derive(Debug, Clone, Copy)]
pub struct UefiMemoryDescriptor {
    /// Type of memory region (conventional, reserved, ACPI, etc.)
    pub memory_type: efi::MemoryType,
    /// Physical start address of the region
    pub physical_start: u64,
    /// Virtual start address (typically 0 before virtual mapping is set up)
    pub virtual_start: u64,
    /// Number of 4KiB pages in this region
    pub number_of_pages: u64,
    /// Memory region attributes (cacheable, write-back, etc.)
    pub attribute: u64,
}

impl UefiMemoryDescriptor {
    /**
     * Returns the size of this memory region in bytes (number_of_pages * 4096).
     */
    pub fn size(&self) -> u64 {
        self.number_of_pages * 4096
    }

    /**
     * Returns the end address of this memory region (physical_start + size).
     */
    pub fn end_address(&self) -> u64 {
        self.physical_start + self.size()
    }

    /**
     * Check if this region is usable memory (ConventionalMemory or BootServices types 3, 4, 7).
     */
    pub fn is_usable(&self) -> bool {
        // In r_efi, MemoryType is a u32 with constants defined separately
        // ConventionalMemory = 7, BootServicesCode = 3, BootServicesData = 4
        matches!(self.memory_type, 3 | 4 | 7)
    }
}

impl From<&efi::MemoryDescriptor> for UefiMemoryDescriptor {
    fn from(desc: &efi::MemoryDescriptor) -> Self {
        Self {
            memory_type: desc.r#type,
            physical_start: desc.physical_start,
            virtual_start: desc.virtual_start,
            number_of_pages: desc.number_of_pages,
            attribute: desc.attribute,
        }
    }
}

/**
 * Iterator over UEFI memory map descriptors.
 */
pub struct MemoryMapIter {
    buffer: *const u8,
    buffer_size: usize,
    descriptor_size: usize,
    current_offset: usize,
}

impl MemoryMapIter {
    /**
     * Create a new iterator over the UEFI memory map.
     *
     * # Safety
     * Buffer must point to a valid UEFI memory map with correct buffer_size and descriptor_size.
     * Buffer must remain valid for the iterator's lifetime.
     */
    unsafe fn new(buffer: *const u8, buffer_size: usize, descriptor_size: usize) -> Self {
        Self {
            buffer,
            buffer_size,
            descriptor_size,
            current_offset: 0,
        }
    }
}

impl Iterator for MemoryMapIter {
    type Item = UefiMemoryDescriptor;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_offset + self.descriptor_size > self.buffer_size {
            return None;
        }

        let descriptor_ptr =
            unsafe { self.buffer.add(self.current_offset) as *const efi::MemoryDescriptor };
        let descriptor = unsafe { &*descriptor_ptr };

        self.current_offset += self.descriptor_size;

        Some(UefiMemoryDescriptor::from(descriptor))
    }
}

/**
 * Retrieve the UEFI memory map from firmware.
 *
 * Returns an iterator over memory descriptors and the map_key needed for ExitBootServices().
 * Memory buffer is allocated via UEFI boot services.
 */
pub fn get_memory_map() -> Result<(MemoryMapIter, usize), efi::Status> {
    let boot_services = get_boot_services().ok_or(efi::Status::NOT_READY)?;

    // First call to get the required buffer size
    let mut map_size: usize = 0;
    let mut map_key: usize = 0;
    let mut descriptor_size: usize = 0;
    let mut descriptor_version: u32 = 0;

    // Call with null pointer to get required size
    let status = (boot_services.get_memory_map)(
        &mut map_size,
        core::ptr::null_mut(),
        &mut map_key,
        &mut descriptor_size,
        &mut descriptor_version,
    );

    // We expect BUFFER_TOO_SMALL on the first call
    if status != efi::Status::BUFFER_TOO_SMALL {
        return Err(status);
    }

    // Allocate buffer with extra space (memory map may grow between calls)
    let buffer_size = map_size + (descriptor_size * 8);
    let pages = (buffer_size + 4095) / 4096;

    let mut addr: efi::PhysicalAddress = 0;
    // AllocateAnyPages = 0, LoaderData = 2
    let alloc_status = (boot_services.allocate_pages)(
        0, // AllocateAnyPages
        2, // LoaderData
        pages, &mut addr,
    );

    if alloc_status != efi::Status::SUCCESS {
        return Err(alloc_status);
    }

    let buffer = addr as *mut u8;

    // Second call to actually get the memory map
    map_size = buffer_size;
    let status = (boot_services.get_memory_map)(
        &mut map_size,
        buffer as *mut efi::MemoryDescriptor,
        &mut map_key,
        &mut descriptor_size,
        &mut descriptor_version,
    );

    if status != efi::Status::SUCCESS {
        // Free the allocated buffer on error
        let _ = (boot_services.free_pages)(buffer as efi::PhysicalAddress, pages);
        return Err(status);
    }

    let iter = unsafe { MemoryMapIter::new(buffer, map_size, descriptor_size) };
    Ok((iter, map_key))
}
