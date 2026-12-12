//! Binary persistence for Serde-compatible types with schema identifiers, versioned headers, and checksum verification.
//!
//! # Example
//!
//! ```
//! use bezotcorp_binary::{BinaryDecode, BinaryEncode};
//!
//! let mut bytes = Vec::new();
//!
//! 42_u32.encode_binary(&mut bytes).unwrap();
//!
//! let value = u32::decode_binary(&bytes).unwrap();
//!
//! assert_eq!(value, 42);
//! ```

mod deserializer;
mod error;
mod header;
mod io;
mod options;
mod serializer;
mod traits;

pub use error::BinaryError;
pub use io::{read_binary, write_binary};
pub use options::BinaryOptions;
pub use traits::{BinaryDecode, BinaryEncode};

#[cfg(test)]
mod tests;
