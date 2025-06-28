use std::hash::{DefaultHasher, Hasher};

use quote::quote;
use syn::{
  Attribute, Ident, ImplItemFn, Item, ItemFn, ReturnType, Token, TraitItemFn, Type, Visibility,
  braced,
  parse::{Parse, ParseStream, Parser},
  parse_macro_input, parse2,
  spanned::Spanned,
  token::{Brace, Colon},
};

use anonymous::*;

mod anonymous;
mod context;

#[proc_macro_attribute]
pub fn shyness(
  args: proc_macro::TokenStream,
  input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
  let input: proc_macro2::TokenStream = input.into();

  match context::Context::from_input(input) {
    Err(e) => e.into_compile_error().into(),
    Ok(ctx) => match ctx.derive() {
      Err(e) => e.into_compile_error().into(),
      Ok(tokens) => tokens.into(),
    },
  }
}

#[proc_macro]
pub fn structure(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
  Default::default()
}

/// Returns the hash value of the input AST.
fn hash(input: &proc_macro2::TokenStream) -> u64 {
  let mut hasher = DefaultHasher::new();
  hasher.write(input.to_string().as_bytes());
  hasher.finish()
}
