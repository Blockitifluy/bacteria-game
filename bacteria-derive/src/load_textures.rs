use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use proc_macro::{Span, TokenStream};
use quote::quote;
use syn::{LitByteStr, LitStr, parse_macro_input};

struct Texture {
    pub name: String,
    pub path: String,
}

pub fn load_textures_impl(input: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(input as LitStr);

    let path_str = path_lit.value();

    let call_file = Span::call_site().local_file().unwrap();
    let call_path = Path::new(&call_file).parent().unwrap();
    let mut texture_path = PathBuf::new();
    texture_path.push(call_path);
    texture_path.push(&path_str);
    let dir = texture_path.read_dir().unwrap();

    let textures: Vec<_> = dir
        .into_iter()
        .filter_map(|texture| texture.ok())
        .filter_map(|ent| {
            let name = ent.path().file_stem()?.to_string_lossy().to_string();

            let path = ent.path().to_string_lossy().to_string();

            Some(Texture { name, path })
        })
        .collect();

    let path_doc = textures
        .iter()
        .map(|t| format!("- {}", t.name))
        .collect::<Vec<_>>()
        .join(",\n");

    let texture_quote = textures.iter().map(|t| {
        let name = t.name.as_str();
        let path = t.path.as_str();

        let mut b = Vec::with_capacity(32);
        let mut f = fs::File::open(path).expect("couldn't open file");
        f.read_to_end(&mut b).expect("couldn't read file");

        let lit: LitByteStr = LitByteStr::new(&b, proc_macro2::Span::call_site());

        quote! {
            (#name, Texture::from_bytes(#lit, false).expect("couldn't load textures")),
        }
    });

    let texture_docs = format!(
        "Loads all textures at `{}`.

includes the texture's,
{}

# Returns
Returns a HashMap, with the keys `&str` and values [`Texture`].",
        path_str, path_doc
    );

    quote! {
        #[doc = #texture_docs]
        fn load_textures() -> HashMap<&'static str, Texture> {
            let textures = HashMap::from([
                #(#texture_quote)*
            ]);
            textures
        }
    }
    .into()
}
