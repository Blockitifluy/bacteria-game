use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use proc_macro::{Span, TokenStream};
use proc_macro2::Span as Span2;
use quote::quote;
use syn::{LitByteStr, LitStr, parse_macro_input};

fn get_sound_path(base_path: &str) -> Option<PathBuf> {
    let call_file = Span::call_site().local_file()?;
    let call_path = Path::new(&call_file).parent()?;

    let mut sound_path = PathBuf::new();
    sound_path.push(call_path);
    sound_path.push(base_path);
    Some(sound_path)
}

fn get_sound_files(sound_path: &Path) -> Vec<PathBuf> {
    let dir = sound_path.read_dir().unwrap();

    dir.into_iter()
        .filter_map(|sound| {
            let ent = sound.ok()?;

            Some(ent.path())
        })
        .collect()
}

fn gen_sound_pair(path: PathBuf) -> proc_macro2::TokenStream {
    let name = path
        .file_stem()
        .expect("no file stem")
        .to_string_lossy()
        .to_string();

    let mut b = Vec::with_capacity(32);
    let mut f = fs::File::open(&path).expect("couldn't open file");
    f.read_to_end(&mut b).expect("couldn't read file");

    let byte_lit: LitByteStr = LitByteStr::new(&b, Span2::call_site());

    quote! {
        (#name, StaticSoundData::from_cursor(Cursor::new(#byte_lit)).expect("couldn't load sound")),
    }
}

pub fn load_sounds_impl(input: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(input as LitStr);

    let sound_dir = path_lit.value();

    let Some(sound_path) = get_sound_path(&sound_dir) else {
        return quote! {
            fn load_sounds() -> HashMap<&'static str, StaticSoundData> {
                /* compile time */
                unimplemented!()
            }
        }
        .into();
    };

    let sound_pairs = get_sound_files(&sound_path).into_iter().map(gen_sound_pair);

    quote! {
        fn load_sounds() -> HashMap<&'static str, StaticSoundData> {
            let sounds = HashMap::from([
                #(#sound_pairs)*
            ]);
            sounds
        }
    }
    .into()
}
