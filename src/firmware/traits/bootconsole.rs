use core::fmt::Write;

/// Boot console trait for early firmware output
pub trait BootConsole: Write {
    /// Write a string to the console
    fn write(&self, s: &str);

    /// Clear the console
    fn clear(&self);
}
