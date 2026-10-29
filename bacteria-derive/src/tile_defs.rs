use proc_macro::TokenStream;
use syn::{
    Expr, FieldValue, Ident, Lit, LitInt, LitStr, Member, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
};

fn parse_connective(call: &syn::ExprCall) -> Result<Option<u32>, syn::Error> {
    let syn::ExprCall { func, args, .. } = call;

    let Expr::Path(func_path) = &**func else {
        return Err(syn::Error::new(func.span(), "func is not a path"));
    };
    let last = func_path
        .path
        .segments
        .last()
        .ok_or_else(|| syn::Error::new(func_path.path.span(), "no last segment"))?;

    match last.ident.to_string().as_str() {
        "None" => Ok(None),
        "Some" => {
            let Expr::Lit(value) = args
                .first()
                .ok_or_else(|| syn::Error::new(args.span(), "no value"))?
            else {
                return Err(syn::Error::new(args.span(), "value is not a liiteral"));
            };

            let Lit::Int(ref int) = value.lit else {
                return Err(syn::Error::new(value.span(), "value is not a integer"));
            };

            let num: u32 = int.base10_parse()?;

            Ok(Some(num))
        }
        _ => Err(syn::Error::new(
            last.ident.span(),
            "invalid value expected Option<u32>",
        )),
    }
}

struct DefIdent {
    name: Ident,
    doc: String,
    is_collidable: bool,
    is_transparent: bool,
    cost: i32,
    tile_sound: Ident,
    connective: Option<u32>,
}

impl Parse for DefIdent {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        let content;
        syn::braced!(content in input);

        let mut doc = String::new();
        let mut is_collidable = false;
        let mut is_transparent = true;
        let mut cost = 1;
        let mut tile_sound = Ident::new("Silent", input.span());
        let mut connective = None;

        for fv in Punctuated::<FieldValue, Token![,]>::parse_terminated(&content)? {
            let Member::Named(field) = &fv.member else {
                return Err(syn::Error::new(fv.span(), "field needs to be named"));
            };

            match (field.to_string().as_str(), &fv.expr) {
                ("is_collidable", Expr::Lit(b)) if let Lit::Bool(ref b) = b.lit => {
                    is_collidable = b.value;
                }
                ("is_transparent", Expr::Lit(b)) if let Lit::Bool(ref b) = b.lit => {
                    is_transparent = b.value;
                }
                ("cost", Expr::Lit(i)) if let Lit::Int(ref i) = i.lit => {
                    cost = i.base10_parse::<i32>()?;
                }
                ("tile_sound", Expr::Path(p)) => {
                    let last = p
                        .path
                        .segments
                        .last()
                        .ok_or_else(|| syn::Error::new(p.span(), "no segment"))?;
                    tile_sound = last.ident.clone();
                }
                ("connective", Expr::Call(call)) => {
                    connective = parse_connective(call)?;
                }
                ("doc", Expr::Lit(doc_lit)) => {
                    let Lit::Str(ref doc_str) = doc_lit.lit else {
                        return Err(syn::Error::new(doc.span(), "expected str"));
                    };

                    doc = doc_str.value();
                }
                _ => return Err(syn::Error::new(fv.span(), "invalid name or type")),
            }
        }

        Ok(Self {
            name,
            doc,
            is_collidable,
            is_transparent,
            cost,
            tile_sound,
            connective,
        })
    }
}

struct DefIdentList(pub Punctuated<DefIdent, Token![,]>);

impl Parse for DefIdentList {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self(Punctuated::parse_terminated(input)?))
    }
}

pub fn add_defs_impl(stream: TokenStream) -> TokenStream {
    const CONNECTIVE_WIDTH: i32 = 16;
    let parse = syn::parse_macro_input!(stream as DefIdentList);

    let mut atlas_index = 0;
    let defs: Vec<proc_macro2::TokenStream> = parse
        .0
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let DefIdent {
                name,
                is_collidable,
                is_transparent,
                cost,
                tile_sound,
                connective,
                ..
            } = e;

            let name_str = LitStr::new(name.to_string().as_str(), name.span());

            let connective_token = match connective {
                Some(c) => quote::quote! { Some(#c) },
                None => quote::quote! { None },
            };

            let collidable = syn::LitBool::new(*is_collidable, name.span());
            let transparent = syn::LitBool::new(*is_transparent, name.span());

            let i = LitInt::new(&i.to_string(), i.span());

            let tokens = quote::quote! {
                (#i, TileDef {
                    atlas_index: #atlas_index,
                    name: #name_str,
                    is_collidable: #collidable,
                    is_transparent: #transparent,
                    cost: #cost,
                    tile_sound: StepSound::#tile_sound,
                    connective: #connective_token
                })
            };

            if e.connective.is_none() {
                atlas_index += 1
            } else {
                atlas_index += CONNECTIVE_WIDTH;
            }

            tokens
        })
        .collect();

    let constants: Vec<proc_macro2::TokenStream> = parse
        .0
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let DefIdent { name, doc, .. } = e;

            let i = LitInt::new(&i.to_string(), i.span());

            quote::quote! {
                #[doc = #doc]
                pub const #name: super::TileID = #i;
            }
        })
        .collect();

    quote::quote! {
        /// Creates a atlas from the parameter `atlas_texture`.
        /// # Parameters
        /// - `atlas_texture`: the atlas texture
        /// # Returns
        /// The atlas texture
        #[must_use]
        pub fn load_atlas(atlas_texture: Arc<Texture>, transparency: Arc<Texture>) -> Atlas {
            let def = HashMap::from([
                #(#defs),*
            ]);

            Atlas::new(atlas_texture, transparency, def)
        }

        /// Has every type of tile.
        pub mod types {
            #(#constants)*
        }
    }
    .into()
}
