use std::{
    ffi::OsStr,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use proc_macro::{Span, TokenStream};
use proc_macro2::Span as Span2;
use quote::quote;
use syn::{LitBool, LitByteStr, LitStr, parse_macro_input};

fn get_texture_path(base_path: &str) -> Option<PathBuf> {
    let call_file = Span::call_site().local_file()?;
    let call_path = Path::new(&call_file).parent()?;

    let mut texture_path = PathBuf::new();
    texture_path.push(call_path);
    texture_path.push(base_path);
    Some(texture_path)
}

fn get_texture_files(texture_path: &Path) -> Vec<PathBuf> {
    let dir = texture_path.read_dir().unwrap();

    dir.into_iter()
        .filter_map(|texture| {
            let ent = texture.ok()?;

            Some(ent.path())
        })
        .collect()
}

fn gen_docs(path_str: &str) -> String {
    format!(
        "Loads all textures at `{path_str}`.
# Returns
Returns a [`HashMap`], with the keys `&str` and values [`Texture`]."
    )
}

pub fn gen_texture_pair(path: PathBuf) -> proc_macro2::TokenStream {
    let name = path
        .file_stem()
        .expect("no file stem")
        .to_string_lossy()
        .to_string();

    let mut b = Vec::with_capacity(32);
    let mut f = fs::File::open(&path).expect("couldn't open file");
    f.read_to_end(&mut b).expect("couldn't read file");

    let flip = if path.file_name() == Some(OsStr::new("ship_atlas.png")) {
        LitBool::new(true, Span2::call_site())
    } else {
        LitBool::new(false, Span2::call_site())
    };

    let byte_lit: LitByteStr = LitByteStr::new(&b, Span2::call_site());

    quote! {
        (#name, std::sync::Arc::new(Texture::from_bytes(#byte_lit, #flip).expect("couldn't load textures"))),
    }
}

pub fn load_textures_impl(input: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(input as LitStr);

    let texture_dir = path_lit.value();

    let texture_docs = gen_docs(&texture_dir);

    let Some(texture_path) = get_texture_path(&texture_dir) else {
        return quote! {
            #[doc = #texture_docs]
            fn load_textures() -> HashMap<&'static str, std::sync::Arc<Texture>> {
                /* compile time */
                unimplemented!()
            }
        }
        .into();
    };

    let texture_pairs = get_texture_files(&texture_path)
        .into_iter()
        .map(gen_texture_pair);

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
