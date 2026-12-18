//! Shared container core: verification, permission gate, sandbox helpers and state paths.
//!
//! The Linux binary and the mobile C ABI crate both consume this library; no
//! platform logic is duplicated in the ABI glue.

pub mod permission;
pub mod sandbox;
pub mod state;
pub mod verify;
