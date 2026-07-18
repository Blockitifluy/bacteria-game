use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn speed_cont_impl(stream: TokenStream) -> TokenStream {
    let item = parse_macro_input!(stream as DeriveInput);

    let DeriveInput { ident, .. } = item;

    quote! {
        impl SpeedCont for #ident<'_> {
            fn accelerate(&mut self, dir: Vec2, f_delta: f32) {
                self.current_speed = if dir == Vec2::zero() {
                    0f32.max(self.acceleration.mul_add(-f_delta, self.current_speed))
                } else {
                    self.max_speed
                        .min(self.acceleration.mul_add(f_delta, self.current_speed))
                }
            }

            fn current_speed(&self) -> f32 {
                self.current_speed
            }
        }
    }
    .into()
}
