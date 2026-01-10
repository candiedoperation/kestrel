/// Boot console trait for early firmware output
pub trait BootConsole {
    /// Write a string to the console
    fn write(&self, s: &str);

    /// Clear the console
    fn clear(&self);
}
