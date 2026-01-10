pub mod bios;
pub mod traits;
pub mod uefi;

use r_efi::efi;
use traits::FirmwareInterface;

/*
 * Firmware initialization options.
 * Pass to firmware::init() to configure firmware type and provide required data.
 */
pub struct FirmwareOptions {
    /* UEFI system table pointer (if booting via UEFI) */
    pub efi_system_table: Option<*mut efi::SystemTable>,
}

/*
 * Active firmware interface (trait object).
 * Fat pointer containing data pointer and vtable pointer.
 */
static mut FIRMWARE: Option<&'static dyn FirmwareInterface> = None;

/*
 * Initialize firmware.
 * Detects type from options and creates trait object pointing to appropriate implementation.
 */
pub unsafe fn init(options: FirmwareOptions) {
    if let Some(system_table) = options.efi_system_table {
        uefi::set_system_table(system_table);
        FIRMWARE = Some(&uefi::UefiFirmware as &dyn FirmwareInterface);
    } else {
        /* Create trait object pointing to BIOS implementation */
        FIRMWARE = Some(&bios::BiosFirmware as &dyn FirmwareInterface);
    }
}

/*
 * Get firmware interface handle.
 * Returns trait object for calling firmware methods via dynamic dispatch.
 */
pub fn handle() -> &'static dyn FirmwareInterface {
    unsafe { FIRMWARE.unwrap() }
}

/*
 * Check if firmware has been initialized.
 * Returns true if firmware has been initialized, false otherwise.
 */
pub fn is_initialized() -> bool {
    unsafe { FIRMWARE.is_some() }
}
