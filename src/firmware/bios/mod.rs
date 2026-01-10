pub mod bootconsole;
pub mod memory;

use crate::firmware::traits::{BootConsole, FirmwareInterface, MemoryDiscovery};

/*
 * BIOS firmware implementation.
 * Zero-sized type serving as namespace for BIOS-specific methods.
 */
pub struct BiosFirmware;

impl FirmwareInterface for BiosFirmware {
    fn get_boot_console(&self) -> &'static dyn BootConsole {
        &bootconsole::INSTANCE
    }

    fn get_memory_discovery(&self) -> &'static dyn MemoryDiscovery {
        &memory::INSTANCE
    }

    fn name(&self) -> &'static str {
        "BIOS"
    }
}
