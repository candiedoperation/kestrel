use core::arch::global_asm;

mod console;
pub(crate) mod memdiscover;
mod osloader;

// Re-export UEFI module for convenience
pub use crate::uefi;

global_asm!(include_str!("osloader.asm"));
