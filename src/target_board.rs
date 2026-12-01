//! Codes depend on target board
//!
//! e.g.
//! - kernel image
//! - device tree

#[cfg(all(feature = "qemu", feature = "megrez", feature = "jupiter2"))]
compile_error!("features `qemu` and `megrez` and `jupiter2` are mutually exclusive");
#[cfg(not(any(feature = "qemu", feature = "megrez", feature = "jupiter2")))]
compile_error!("either `qemu` or `megrez` or `jupiter2` feature must be enabled");

#[cfg(feature = "qemu")]
mod qemu;

#[cfg(feature = "qemu")]
pub use qemu::*;

#[cfg(feature = "megrez")]
mod megrez;

#[cfg(feature = "megrez")]
pub use megrez::*;

#[cfg(feature = "jupiter2")]
mod jupiter2;

#[cfg(feature = "jupiter2")]
pub use jupiter2::*;
