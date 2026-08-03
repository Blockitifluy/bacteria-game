use std::{fs, io::Read, path::PathBuf};

use proc_macro::TokenStream;
use proc_macro2::Span as Span2;
use quote::quote;
use syn::{LitByteStr, LitStr, parse_macro_input};

use crate::common::file::{get_dir_path, get_files_from_dir};

fn gen_docs(path_str: &str) -> String {
    format!(
        "Loads all sounds at `{path_str}`.
# Returns
Returns a [`HashMap`], with the keys `&str` and values [`Texture`]."
    )
}

fn gen_sound_pair(path: &PathBuf) -> proc_macro2::TokenStream {
    let name = path
        .file_stem()
        .expect("no file stem")
        .to_string_lossy()
        .to_string();

    let mut b = Vec::with_capacity(32);
    let mut f = fs::File::open(path).expect("couldn't open file");
    f.read_to_end(&mut b).expect("couldn't read file");

    let byte_lit: LitByteStr = LitByteStr::new(&b, Span2::call_site());

    quote! {
        (#name, StaticSoundData::from_cursor(Cursor::new(#byte_lit)).expect("couldn't load sound")),
    }
}

pub fn load_sounds_impl(input: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(input as LitStr);

    let sound_dir = path_lit.value();

    let sound_docs = gen_docs(&sound_dir);

    let Some(sound_path) = get_dir_path(&sound_dir) else {
        return quote! {
            #[doc = #sound_docs]
            fn load_sounds() -> HashMap<&'static str, StaticSoundData> {
                /* compile time */
                unimplemented!()
            }
        }
        .into();
    };

    let sound_pairs = get_files_from_dir(&sound_path)
        .unwrap()
        .into_iter()
        .map(|b| gen_sound_pair(&b));

    quote! {
        #[doc = #sound_docs]
        fn load_sounds() -> HashMap<&'static str, StaticSoundData> {
            let sounds = HashMap::from([
                #(#sound_pairs)*
            ]);
            sounds
        }
    }
    .into()
}
