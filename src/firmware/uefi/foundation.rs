use r_efi::efi;

/* UEFI system table storage */
static mut SYSTEM_TABLE: *mut efi::SystemTable = core::ptr::null_mut();

pub(crate) unsafe fn set_system_table(table: *mut efi::SystemTable) {
    SYSTEM_TABLE = table;
}

pub fn system_table() -> *mut efi::SystemTable {
    unsafe { SYSTEM_TABLE }
}

pub fn boot_services() -> Option<&'static efi::BootServices> {
    let st = system_table();
    if st.is_null() {
        return None;
    }
    unsafe {
        let bs = (*st).boot_services;
        if bs.is_null() {
            None
        } else {
            Some(&*bs)
        }
    }
}

pub fn con_out() -> Option<&'static mut efi::protocols::simple_text_output::Protocol> {
    let st = system_table();
    if st.is_null() {
        return None;
    }
    unsafe {
        let con_out = (*st).con_out;
        if con_out.is_null() {
            None
        } else {
            Some(&mut *con_out)
        }
    }
}
