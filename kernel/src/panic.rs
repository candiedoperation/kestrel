use core::{fmt::Write, panic::PanicInfo};

pub fn debug_print(s: &str) {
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

struct DebugWriter;
impl Write for DebugWriter {
    /* Debug Writer Implementation for Cases like .expect("<MESSAGE>") */
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        debug_print(s);
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    use core::fmt::Write;

    let mut writer = DebugWriter;
    let _ = write!(writer, "KERNEL PANIC: {}\n", info.message());

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}
