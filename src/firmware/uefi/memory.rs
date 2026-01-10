use crate::firmware::traits::MemoryDiscovery;
use crate::hal::bootdef::{MemoryRange, MemoryRegion, RegionType};
use r_efi::efi;

pub struct UefiMemory;
pub static INSTANCE: UefiMemory = UefiMemory;

impl MemoryDiscovery for UefiMemory {
    fn discover(&self, func: &mut dyn FnMut(MemoryRegion)) {
        let boot_services = match super::foundation::boot_services() {
            Some(bs) => bs,
            None => return,
        };

        /* 1. Get Memory Map Size */
        let mut map_size: usize = 0;
        let mut map_key: usize = 0;
        let mut descriptor_size: usize = 0;
        let mut descriptor_version: u32 = 0;

        let _ = (boot_services.get_memory_map)(
            &mut map_size,
            core::ptr::null_mut(),
            &mut map_key,
            &mut descriptor_size,
            &mut descriptor_version,
        );

        /*
            2. Allocate Buffer (using UEFI Allocator)
            Add extra space because allocation itself might create new descriptors
        */
        let buffer_size = map_size + (descriptor_size * 8);
        let pages = (buffer_size + 4095) / 4096;

        // Use helper
        let addr = match alloc_pages(pages) {
            Ok(a) => a,
            Err(_) => return,
        };

        let buffer = addr as *mut u8;
        map_size = buffer_size;

        /* 3. Get Actual Memory Map */
        let status = (boot_services.get_memory_map)(
            &mut map_size,
            buffer as *mut efi::MemoryDescriptor,
            &mut map_key,
            &mut descriptor_size,
            &mut descriptor_version,
        );

        if status != efi::Status::SUCCESS {
            let _ = free_pages(buffer as efi::PhysicalAddress, pages);
            return;
        }

        /* 4. Iterate and Call Visitor */
        let mut current_offset = 0;
        while current_offset + descriptor_size <= map_size {
            let desc = unsafe { &*(buffer.add(current_offset) as *const efi::MemoryDescriptor) };

            let region = MemoryRegion {
                range: MemoryRange {
                    start: desc.physical_start as usize,
                    end: (desc.physical_start + desc.number_of_pages * 4096) as usize,
                },
                region_type: uefi_type_to_hal(desc.r#type),
            };

            /* Call the user callback */
            func(region);

            current_offset += descriptor_size;
        }

        /* 5. Cleanup (Free the temporary buffer) */
        if free_pages(buffer as efi::PhysicalAddress, pages) != efi::Status::SUCCESS {
            panic!("Failed to free memory map buffer");
        }
    }
}

/*
    Allocates pages using UEFI Boot Services.
    Uses AllocateAnyPages and LoaderData.
*/
fn alloc_pages(pages: usize) -> Result<efi::PhysicalAddress, efi::Status> {
    let boot_services = super::foundation::boot_services().ok_or(efi::Status::NOT_READY)?;

    let mut addr: efi::PhysicalAddress = 0;
    let status =
        (boot_services.allocate_pages)(efi::ALLOCATE_ANY_PAGES, efi::LOADER_DATA, pages, &mut addr);

    if status == efi::Status::SUCCESS {
        Ok(addr)
    } else {
        Err(status)
    }
}

/*
    Frees pages using UEFI Boot Services.
    Returns UEFI Status for error handling.
*/
fn free_pages(addr: efi::PhysicalAddress, pages: usize) -> efi::Status {
    let boot_services = match super::foundation::boot_services() {
        Some(bs) => bs,
        None => return efi::Status::NOT_READY,
    };

    (boot_services.free_pages)(addr, pages)
}

fn uefi_type_to_hal(uefi_type: u32) -> RegionType {
    match uefi_type {
        efi::CONVENTIONAL_MEMORY => RegionType::Usable,
        efi::BOOT_SERVICES_CODE | efi::BOOT_SERVICES_DATA => RegionType::FirmwareReclaimable,
        efi::ACPI_RECLAIM_MEMORY | efi::ACPI_MEMORY_NVS => RegionType::AcpiReclaimable,
        efi::MEMORY_MAPPED_IO => RegionType::Nvs,
        efi::RUNTIME_SERVICES_CODE => RegionType::BadMemory,
        _ => RegionType::Reserved,
    }
}
