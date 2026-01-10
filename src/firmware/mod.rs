pub mod bios;
pub mod macros;
pub mod traits;
pub mod uefi;

use r_efi::efi;
use traits::FirmwareInterface;

pub struct FirmwareOptions {
    pub efi_system_table: Option<*mut efi::SystemTable>,
}

static mut FIRMWARE: Option<&'static dyn FirmwareInterface> = None;

pub unsafe fn init(options: FirmwareOptions) {
    if let Some(system_table) = options.efi_system_table {
        uefi::foundation::set_system_table(system_table);
        FIRMWARE = Some(&uefi::UefiFirmware as &dyn FirmwareInterface);
    } else {
        FIRMWARE = Some(&bios::BiosFirmware as &dyn FirmwareInterface);
    }
}

pub fn handle() -> &'static dyn FirmwareInterface {
    unsafe { FIRMWARE.unwrap() }
}
