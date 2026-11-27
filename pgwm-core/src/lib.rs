#![deny(unsafe_code)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(
    clippy::too_many_arguments,
    clippy::used_underscore_items,
    clippy::used_underscore_binding,
    clippy::too_many_lines,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::needless_pass_by_value,
    // X11 uses inconsistent integer types fairly interchangeably
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::struct_field_names,
)]
#![cfg_attr(not(test), no_std)]
extern crate alloc;

pub mod colors;
pub mod config;
pub mod error;
pub mod geometry;
pub mod render;
pub mod state;
#[cfg(feature = "status-bar")]
pub mod status;
pub mod util;
