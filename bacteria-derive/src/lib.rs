//! Derive macros for `bacreria-game`

#![warn(
    clippy::complexity,
    clippy::correctness,
    clippy::suspicious,
    clippy::nursery,
    clippy::pedantic,
    clippy::style,
    clippy::todo,
    missing_docs
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::struct_excessive_bools,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

use proc_macro::TokenStream;

use crate::{
    load_sounds::load_sounds_impl, load_textures::load_textures_impl, speed_cont::speed_cont_impl,
};

mod load_sounds;
mod load_textures;
mod speed_cont;
mod common {
    pub mod file;
}

/// Creates the `load_textures` function; to be ran at `main`.
/// # Example
/// ```rust norun
/// use bacteria_derive::load_textures_macro;
///
/// load_textures_macro!("path/to/textures");
///
/// fn main() {
///     let texture_map = load_textures();
///
///     let test_texture = &texture_map["test"];
/// }
/// ```
#[proc_macro]
pub fn load_textures_macro(stream: TokenStream) -> TokenStream {
    load_textures_impl(stream)
}

/// Adds the `SpeedCont` trait to controllers.
#[proc_macro_derive(SpeedCont, attributes())]
pub fn speed_cont(stream: TokenStream) -> TokenStream {
    speed_cont_impl(stream)
}

/// Creates the `load_sounds` function; to be ran at `main`.
/// # Example
/// ```rust norun
/// use bacteria_derive::load_textures_macro;
///
/// load_sounds_macro!("path/to/sounds");
///
/// fn main() {
///     let sound_map = load_sounds();
///
///     let test_sound = &sound_map["test"];
/// }
/// ```
#[proc_macro]
pub fn load_sounds_macro(stream: TokenStream) -> TokenStream {
    load_sounds_impl(stream)
}
