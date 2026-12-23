#![no_std]
#![deny(unsafe_code)]
#![warn(missing_docs)]

//! `fxdsp` — digital signal processing algorithms for effects processors.

pub mod mute;

pub use mute::Mute;
