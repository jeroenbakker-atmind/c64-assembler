//! Validate the consistency of an application.
//!
//! ```
//! use c64_assembler_macro::application;
//! use c64_assembler::validator::Validator;
//!
//! let application = application!(
//!     name="Set black border"
//!     include_vic2_defines
//!     module!(
//!         name="main"
//!         instructions!(
//!         include_basic_header
//!         main_entry_point:
//!             "Load black color into accumulator"
//!             lda #$00
//!             sta VIC2_BORDER_COLOR
//!             rts
//!         )
//!     )
//! ).unwrap();
//! assert!(application.validate().is_ok());
//! ```
use address_names_exists::validate_address_names_exists;
use address_names_unique::validate_address_names_unique;
use relative_addressing::validate_relative_addressing;

use crate::Application;

mod address_names_exists;
mod address_names_unique;
mod relative_addressing;

pub trait Validator {
    fn validate(&self) -> AssemblerResult<()>;
}

pub type AssemblerResult<T> = Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    /// An address is reference by name, but the name isn't known.
    AddressNameUnknown(String),
    /// An address with the same name has been defined multiple times.
    AddressNameNotUnique(String),
    /// Assembler did take a branch that it could not recover from.
    InternalCompilerError,
    /// A relative branch target is outside the signed 8-bit offset range.
    RelativeAddressOutOfRange(String),
}

impl Validator for Application {
    fn validate(&self) -> AssemblerResult<()> {
        validate_address_names_exists(self)?;
        validate_address_names_unique(self)?;
        validate_relative_addressing(self)?;
        Ok(())
    }
}
