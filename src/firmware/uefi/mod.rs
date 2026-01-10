pub mod bootconsole;
pub mod foundation;
pub mod memory;
pub mod protocols;

use crate::firmware::traits::{BootConsole, FirmwareInterface, MemoryDiscovery};

pub struct UefiFirmware;

impl FirmwareInterface for UefiFirmware {
    fn get_bootconsole(&self) -> &'static dyn BootConsole {
        &bootconsole::INSTANCE
    }

    fn get_memory(&self) -> &'static dyn MemoryDiscovery {
        &memory::INSTANCE
    }

    fn name(&self) -> &'static str {
        "UEFI"
    }
}
