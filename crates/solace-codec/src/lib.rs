//! Solace portable codec. No runtime or storage authority.
#![forbid(unsafe_code)]

mod canonical_writer;
pub mod decode_error;
pub mod encode;
mod strict_json;

pub mod decode;
mod decode_limits;

pub mod opaque_extensions;

pub mod migration;

pub mod import_preview;

pub mod codec_registry;
