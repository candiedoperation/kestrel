pub mod bootconsole;
pub mod memory;

use crate::firmware::traits::{BootConsole, FirmwareInterface, MemoryDiscovery};

pub struct BiosFirmware;

impl FirmwareInterface for BiosFirmware {
    fn get_bootconsole(&self) -> &'static dyn BootConsole {
        &bootconsole::INSTANCE
    }

    fn get_memory(&self) -> &'static dyn MemoryDiscovery {
        &memory::INSTANCE
    }

    fn name(&self) -> &'static str {
        "BIOS"
    }
}
