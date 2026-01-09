use r_efi::efi;

use crate::arch::uefi::systemtable::get_boot_services;

/// UEFI Boot Services wrappers.
pub struct BootServices;

impl BootServices {
    /**
     * Transition from UEFI boot services to runtime services. After this call,
     * boot services will no longer be available and only runtime services remain.
     * Requires a valid map_key obtained from get_memory_map().
     */
    pub fn exit_boot_services(
        image_handle: efi::Handle,
        map_key: usize,
    ) -> Result<(), efi::Status> {
        let boot_services = get_boot_services().ok_or(efi::Status::NOT_READY)?;

        let status = (boot_services.exit_boot_services)(image_handle, map_key);

        if status == efi::Status::SUCCESS {
            Ok(())
        } else {
            Err(status)
        }
    }

    /**
     * Allocate memory pages from UEFI boot services. Returns physical address of allocated memory.
     *
     * # Safety
     * Allocates raw uninitialized memory. Caller must initialize before use and free when done.
     */
    pub unsafe fn allocate_pages(
        alloc_type: efi::AllocateType,
        memory_type: efi::MemoryType,
        pages: usize,
    ) -> Result<efi::PhysicalAddress, efi::Status> {
        let boot_services = get_boot_services().ok_or(efi::Status::NOT_READY)?;

        let mut address: efi::PhysicalAddress = 0;
        let status = (boot_services.allocate_pages)(alloc_type, memory_type, pages, &mut address);

        if status == efi::Status::SUCCESS {
            Ok(address)
        } else {
            Err(status)
        }
    }

    /**
     * Free memory pages previously allocated with allocate_pages().
     */
    pub unsafe fn free_pages(
        address: efi::PhysicalAddress,
        pages: usize,
    ) -> Result<(), efi::Status> {
        let boot_services = get_boot_services().ok_or(efi::Status::NOT_READY)?;

        let status = (boot_services.free_pages)(address, pages);

        if status == efi::Status::SUCCESS {
            Ok(())
        } else {
            Err(status)
        }
    }
}
