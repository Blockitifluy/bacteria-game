use proc_macro::TokenStream;

use crate::{load_textures::load_textures_impl, speed_cont::speed_cont_impl};

mod load_textures;
mod speed_cont;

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

#[proc_macro_derive(SpeedCont, attributes())]
pub fn speed_cont(stream: TokenStream) -> TokenStream {
    speed_cont_impl(stream)
}
