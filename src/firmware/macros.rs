use core::fmt;
use core::fmt::Write;

pub struct ConsoleWriter;

impl fmt::Write for ConsoleWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        crate::firmware::handle().get_bootconsole().write(s);
        Ok(())
    }
}

#[macro_export]
macro_rules! bootcon_write {
    ($($arg:tt)*) => {
        {
            use core::fmt::Write;
            let _ = write!($crate::firmware::macros::ConsoleWriter, $($arg)*);
        }
    };
}

#[macro_export]
macro_rules! bootcon_writeln {
    () => {
        $crate::bootcon_write!("\n");
    };
    ($($arg:tt)*) => {
        $crate::bootcon_write!("{}\n", format_args!($($arg)*));
    };
}
