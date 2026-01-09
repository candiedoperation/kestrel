use core::fmt::Write;

pub struct QemuDebugConsole {}
/// Write a string to QEMU debug console (port 0xE9).
/// Each byte of the string is sent with an `out` instruction.
pub fn emit(s: &str) {
    for &byte in s.as_bytes() {
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
            );
        }
    }
}

impl Write for QemuDebugConsole {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        emit(s);
        Ok(())
    }
}
