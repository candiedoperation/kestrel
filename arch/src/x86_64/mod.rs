use core::arch::global_asm;

mod console;
mod osloader;

global_asm!(include_str!("osloader.asm"));
