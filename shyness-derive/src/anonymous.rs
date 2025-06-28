use quote::{ToTokens, format_ident, quote};
use syn::{
  Attribute, Ident, Token, Type, TypeMacro, Visibility, braced,
  parse::{Parse, ParseStream, Parser},
  parse2,
  spanned::Spanned,
  token::{Brace, Colon},
};

pub(super) struct RawAnonymousField {
  attrs: Vec<Attribute>,
  vis: Visibility,
  name: Ident,
  ty: Type,
}

impl Parse for RawAnonymousField {
  fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
    // Parse attributes first (e.g., #[serde(..)])
    let attrs = input.call(Attribute::parse_outer)?;
    let vis = input.parse::<Visibility>()?;

    if !(input.peek(Ident) && input.peek2(Colon)) {
      return Err(syn::Error::new(
        input.span(),
        "Expected a field name followed by a colon and type",
      ));
    }

    let name = input.parse::<Ident>()?;
    input.parse::<Colon>()?;
    if input.is_empty() {
      return Err(syn::Error::new(
        input.span(),
        "Expected a type after the colon",
      ));
    }

    let ty = input.parse::<Type>()?;

    Ok(Self {
      attrs,
      vis,
      name,
      ty,
    })
  }
}

pub(super) struct RawDeclareAnonymousStruct {
  attrs: Vec<Attribute>,
  vis: Visibility,
  fields: Vec<RawAnonymousField>,
}

impl Parse for RawDeclareAnonymousStruct {
  fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
    let attrs = input.call(Attribute::parse_outer)?;

    let vis = input.parse::<Visibility>()?;
    let fields = if input.peek(Brace) {
      let content;
      braced!(content in input);
      content
        .parse_terminated(RawAnonymousField::parse, Token![,])?
        .into_iter()
        .collect()
    } else {
      if !attrs.is_empty() {
        return Err(syn::Error::new(
          input.span(),
          "Expected a brace-enclosed list of fields when there are attributes",
        ));
      }

      input
        .parse_terminated(RawAnonymousField::parse, Token![,])?
        .into_iter()
        .collect()
    };

    Ok(Self { attrs, vis, fields })
  }
}

pub struct AnonymousField {
  attrs: Vec<Attribute>,
  vis: Visibility,
  name: Ident,
  ty: Type,
}

pub struct DeclareAnonymousStruct {
  name: Ident,
  attrs: Vec<Attribute>,
  vis: Visibility,
  fields: Vec<AnonymousField>,
  ty: Type,
}

impl DeclareAnonymousStruct {
  pub fn parse_type_macro(type_macro: TypeMacro) -> syn::Result<Self> {
    let cks = super::hash(&type_macro.mac.tokens);
    parse2::<RawDeclareAnonymousStruct>(type_macro.mac.tokens.clone())
      .and_then(|raw| DeclareAnonymousStruct::from_raw(cks, raw))
  }

  pub fn from_raw(hash: u64, raw: RawDeclareAnonymousStruct) -> syn::Result<Self> {
    let name = format_ident!("__DeclareAnonymousStruct{hash}__");
    let fields = raw
      .fields
      .into_iter()
      .map(|f| {
        syn::Result::Ok(AnonymousField {
          attrs: f.attrs,
          vis: f.vis,
          name: f.name,
          ty: f.ty,
        })
      })
      .collect::<Result<Vec<_>, _>>()?;

    Ok(Self {
      ty: syn::parse2(quote! {
        #name
      })?,
      name,
      attrs: raw.attrs,
      vis: raw.vis,
      fields,
    })
  }

  pub fn name(&self) -> &Ident {
    &self.name
  }

  pub fn return_type(&self) -> &Type {
    &self.ty
  }
}

impl ToTokens for DeclareAnonymousStruct {
  fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
    let vis = &self.vis;
    let name = &self.name;
    let attrs = &self.attrs;

    let fields = self.fields.iter().map(|f| {
      let attrs = &f.attrs;
      let vis = &f.vis;
      let name = &f.name;
      let ty = &f.ty;

      quote! {
        #(#attrs)*
        #vis #name: #ty
      }
    });

    tokens.extend(quote! {
      #(#attrs)*
      #vis struct #name {
        #(#fields),*
      }
    });
  }
}
