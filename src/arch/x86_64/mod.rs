use core::arch::global_asm;

mod console;
pub(crate) mod memdiscover;
mod osloader;

global_asm!(include_str!("osloader.asm"));
