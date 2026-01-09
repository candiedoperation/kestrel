use r_efi::efi;

use super::SYSTEM_TABLE;

/**
 * Returns a mutable reference to the UEFI System Table.
 *
 * # Safety
 * The system table becomes invalid after ExitBootServices() is called.
 * Only use boot services before that point.
 */
pub fn get_system_table() -> Option<&'static mut efi::SystemTable> {
    unsafe { SYSTEM_TABLE.and_then(|ptr| Some(&mut *ptr)) }
}

/**
 * Returns a mutable reference to the UEFI Boot Services table.
 * Returns None if uninitialized or after ExitBootServices() has been called.
 */
pub fn get_boot_services() -> Option<&'static mut efi::BootServices> {
    get_system_table().and_then(|st| {
        if st.boot_services.is_null() {
            None
        } else {
            Some(unsafe { &mut *st.boot_services })
        }
    })
}

/**
 * Returns a mutable reference to the UEFI Runtime Services table.
 * Runtime services remain available even after ExitBootServices().
 */
pub fn get_runtime_services() -> Option<&'static mut efi::RuntimeServices> {
    get_system_table().and_then(|st| {
        if st.runtime_services.is_null() {
            None
        } else {
            Some(unsafe { &mut *st.runtime_services })
        }
    })
}
