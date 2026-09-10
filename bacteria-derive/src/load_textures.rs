use std::{ffi::OsStr, fs, io::Read, path::PathBuf};

use proc_macro::TokenStream;
use proc_macro2::Span as Span2;
use quote::quote;
use syn::{LitBool, LitByteStr, LitStr, parse_macro_input};

use crate::common::file::{get_dir_path, get_files_from_dir};

fn gen_docs(path_str: &str) -> String {
    format!(
        "Loads all textures at `{path_str}`.
# Returns
Returns a [`HashMap`], with the keys `&str` and values [`Texture`]."
    )
}

fn filp_based_on_name(file_name: Option<&OsStr>) -> bool {
    const DONT_FILP: [&str; 2] = ["ship_atlas.png", "ship_atlas_transparency.png"];

    let Some(file_name) = file_name.and_then(|x| x.to_str()) else {
        eprintln!("no name");
        return false;
    };

    DONT_FILP.iter().any(|x| *x == file_name)
}

fn gen_texture_pair(path: &PathBuf) -> proc_macro2::TokenStream {
    let name = path
        .file_stem()
        .expect("no file stem")
        .to_string_lossy()
        .to_string();

    let mut b = Vec::with_capacity(32);
    let mut f = fs::File::open(path).expect("couldn't open file");
    f.read_to_end(&mut b).expect("couldn't read file");

    let flip = LitBool::new(filp_based_on_name(path.file_name()), Span2::call_site());

    let byte_lit: LitByteStr = LitByteStr::new(&b, Span2::call_site());

    quote! {
        (#name, std::sync::Arc::new(Texture::from_bytes(#byte_lit, #flip).expect("couldn't load textures"))),
    }
}

pub fn load_textures_impl(input: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(input as LitStr);

    let texture_dir = path_lit.value();

    let texture_docs = gen_docs(&texture_dir);

    let Some(texture_path) = get_dir_path(&texture_dir) else {
        return quote! {
            #[doc = #texture_docs]
            fn load_textures() -> HashMap<&'static str, std::sync::Arc<Texture>> {
                /* compile time */
                unimplemented!()
            }
        }
        .into();
    };

    let texture_pairs = get_files_from_dir(&texture_path)
        .unwrap()
        .into_iter()
        .map(|b| gen_texture_pair(&b));

    quote! {
        #[doc = #texture_docs]
        fn load_textures() -> HashMap<&'static str, std::sync::Arc<Texture>> {
            let textures = HashMap::from([
                #(#texture_pairs)*
            ]);
            textures
        }
    }
    .into()
}
