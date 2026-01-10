use core::fmt::Write;

use crate::firmware::{traits::BootConsole, uefi::protocols::SimpleTextOutput};

/*
 * UEFI boot console implementation.
 * Uses UEFI Simple Text Output Protocol for console operations.
 */
pub struct UefiBootConsole;

/* Static instance */
pub static INSTANCE: UefiBootConsole = UefiBootConsole;

impl BootConsole for UefiBootConsole {
    /*
        Converts and Writes UTF-8 input to UCS-2 for UEFI.
        Uses a stack buffer to batch calls to OutputString, avoiding
        dynamic allocation while handling newline conversion (\n -> \r\n).
    */
    fn write(&self, s: &str) {
        let proto = match super::foundation::con_out() {
            Some(p) => p,
            None => return,
        };

        let mut buffer = [0u16; 128];
        let mut i = 0;

        for c in s.chars() {
            if c == '\n' {
                // Handle newline: \r\n
                if i + 2 >= buffer.len() {
                    buffer[i] = 0;
                    let _ = SimpleTextOutput::output_string(proto, buffer.as_ptr());
                    i = 0;
                }
                buffer[i] = '\r' as u16;
                buffer[i + 1] = '\n' as u16;
                i += 2;
                continue;
            }

            if i + 1 >= buffer.len() {
                buffer[i] = 0;
                let _ = SimpleTextOutput::output_string(proto, buffer.as_ptr());
                i = 0;
            }

            buffer[i] = c as u16;
            i += 1;
        }

        if i > 0 {
            buffer[i] = 0;
            let _ = SimpleTextOutput::output_string(proto, buffer.as_ptr());
        }
    }

    fn clear(&self) {
        if let Some(proto) = super::foundation::con_out() {
            let _ = SimpleTextOutput::clear_screen(proto);
        }
    }
}

impl Write for UefiBootConsole {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        UefiBootConsole.write(s);
        Ok(())
    }
}
