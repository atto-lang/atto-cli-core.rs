//! Pure/shared CLI contracts. No process spawning, network, installation,
//! guest permissions, or compiler behavior is implemented here.
#![forbid(unsafe_code)]

pub mod manifest;
pub mod dispatch;

pub mod check;

pub mod component_identity;
