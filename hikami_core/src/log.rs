//! Print macros for logging

use core::fmt::{self, Write};
use sbi_rt::Physical;

/// Writer for print macro.
struct Writer;
impl core::fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // On RV64, `base_addr_lo` holds the whole address and `base_addr_hi` must be 0.
        // Splitting it into 32-bit halves makes OpenSBI reject buffers above 4 GiB.
        sbi_rt::console_write(Physical::new(s.len(), s.as_ptr() as usize, 0));
        Ok(())
    }
}

/// Print function calling from print macro
///
/// # Panics
/// It will panic if formatting is failed.
pub fn print_for_macro(args: fmt::Arguments) {
    let mut writer = Writer;
    writer.write_fmt(args).unwrap();
}

/// Print debug message to standard output.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(feature = "debug_log")]
        $crate::log::print_for_macro(format_args!($($arg)*))
    };
}

/// Print debug message with linebreak to standard output.
#[macro_export]
macro_rules! debugln {
    ($fmt:expr) => ($crate::debug!(concat!($fmt, "\n")));
    ($fmt:expr, $($arg:tt)*) => ($crate::debug!(concat!($fmt, "\n"), $($arg)*));
}
/// Print to standard output.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::log::print_for_macro(format_args!($($arg)*)));
}

/// Print with linebreak to standard output.
#[macro_export]
macro_rules! println {
    ($fmt:expr) => ($crate::print!(concat!($fmt, "\n")));
    ($fmt:expr, $($arg:tt)*) => ($crate::print!(concat!($fmt, "\n"), $($arg)*));
}
