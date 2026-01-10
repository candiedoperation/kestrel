use crate::firmware::traits::BootConsole;

/*
 * BIOS boot console implementation.
 * Uses VGA text buffer at 0xB8000 for console operations.
 */
pub struct BiosBootConsole;

/* Static instance */
pub static INSTANCE: BiosBootConsole = BiosBootConsole;

impl BootConsole for BiosBootConsole {
    fn write(&self, _s: &str) {
        // TODO: Write to VGA text buffer at 0xB8000
    }

    fn clear(&self) {
        // TODO: Clear VGA text buffer
    }
}
