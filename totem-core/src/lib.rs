#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
//! Hardware-free keyboard behaviour shared by both halves.
pub mod action;
pub mod debounce;
pub mod engine;
pub mod geometry;
pub mod hid;
pub mod keycode;
pub mod keymap;
pub mod time;
