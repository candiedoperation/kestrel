use core::arch::global_asm;

pub mod console;
mod osloader;

global_asm!(include_str!("osloader.asm"));
