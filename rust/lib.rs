// SPDX-License-Identifier: GPL-2.0-or-later
//! Native API declarations live in src/bridge.h. Only ffi.rs dereferences foreign pointers.
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(unsafe_code)]

mod client;
#[allow(unsafe_code)]
mod ffi;
mod policy;
mod wire;
mod worker;

type Result<T> = std::result::Result<T, String>;

#[cfg(test)]
mod tests;
