use r_efi::efi;

pub struct SimpleTextOutput;

impl SimpleTextOutput {
    pub fn output_string(
        protocol: &mut efi::protocols::simple_text_output::Protocol,
        string: *const u16,
    ) -> efi::Status {
        (protocol.output_string)(protocol, string as *mut u16)
    }

    pub fn clear_screen(
        protocol: &mut efi::protocols::simple_text_output::Protocol,
    ) -> efi::Status {
        (protocol.clear_screen)(protocol)
    }
}
