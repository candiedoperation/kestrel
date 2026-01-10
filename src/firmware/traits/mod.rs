pub mod bootconsole;
pub mod memory;

pub use bootconsole::BootConsole;
pub use memory::MemoryDiscovery;

/*
 * Master firmware interface trait.
 *
 * Provides access to firmware subsystems via getter methods.
 * Each getter returns a trait object for the specific subsystem.
 */
pub trait FirmwareInterface {
    /* Get boot console subsystem */
    fn get_bootconsole(&self) -> &'static dyn BootConsole;

    /* Get memory discovery subsystem */
    fn get_memory(&self) -> &'static dyn MemoryDiscovery;

    /* Get firmware type name */
    fn name(&self) -> &'static str;
}
