use std::{path::PathBuf, rc::Rc};

use quote::quote;
use syn::{
  Attribute, Block, ExprClosure, ItemFn, ItemImpl, Path, ReturnType, Signature, Stmt, Type,
  TypeSlice, Visibility, parse::Parser, parse_quote, parse2, spanned::Spanned,
};

use crate::{DeclareAnonymousStruct, RawDeclareAnonymousStruct, hash};

fn require_structure_macro_on_return_place_err(span: proc_macro2::Span) -> syn::Error {
  syn::Error::new(
    span,
    "`shyness` requires macro `structure!` on return place",
  )
}

trait Anonymous<const CHECKSUM: usize> {
  type Type;
}

struct ItemFnContext {
  attrs: Vec<Attribute>,
  vis: Visibility,
  sig: Signature,
  block: Box<Block>,
  anonymous_struct: Rc<DeclareAnonymousStruct>,
  checksum: u64,
}

impl ItemFnContext {
  fn new(cks: u64, item_fn: ItemFn, anonymous_struct: Rc<DeclareAnonymousStruct>) -> Self {
    Self {
      attrs: item_fn.attrs,
      vis: item_fn.vis,
      sig: item_fn.sig,
      block: item_fn.block,
      anonymous_struct,
      checksum: cks,
    }
  }

  fn derive(&self, path_to_grost: &Path) -> proc_macro2::TokenStream {
    let vis = &self.vis;
    let attrs = &self.attrs;
    let cks = self.checksum;
    let sig = {
      let mut sig = self.sig.clone();
      match &mut sig.output {
        ReturnType::Default => unreachable!("Signature should have been checked before"),
        ReturnType::Type(_, ty) => {
          *ty = Box::new(parse_quote!(
            <Self as #path_to_grost::Anonymous<#cks>>::Type
          ));
        }
      }
      sig
    };

    let anonymous_struct = &self.anonymous_struct;
    let name = anonymous_struct.name();
    let body = &self.block;

    quote! {
      #(#attrs)*
      #vis #sig {

        #anonymous_struct

        impl #path_to_grost::Anonymous<#cks> for Self {
          type Type = #name;
        }

        #body
      }
    }
  }

  const _AAA: AnonymousBridge<Self, 1> = {
    AnonymousBridge {
      _phantom: std::marker::PhantomData,
    }
  };

  // fn foo() -> impl Anonymous<1> {
  //   struct Foo {
  //     name: String,
  //   }

  //   impl Anonymous<1> for AnonymousBridge<Self, 1> {
  //     type Type = Foo;
  //   }

  //   Foo {
  //     name: "Foo".to_string(),
  //   }
  // }

  // fn bar() -> <() as Anonymous<Self, 2>>::Type {
  //   struct Bar {
  //     name: String,
  //   }

  //   impl Anonymous<2> for ItemFnContext {
  //     type Type = Bar;
  //   }

  //   Bar {
  //     name: "Bar".to_string(),
  //   }
  // }
}

struct AnonymousBridge<T, const CHECKSUM: u64> {
  _phantom: std::marker::PhantomData<T>,
}

pub enum Input {
  ItemFn(ItemFnContext),
}

pub struct Context {
  cks: u64,
  input: Input,
  structs: Vec<Rc<DeclareAnonymousStruct>>,
}

impl Context {
  pub fn from_input(input: proc_macro2::TokenStream) -> syn::Result<Self> {
    let cks = hash(&input);

    if let Ok(item_fn) = parse2::<ItemFn>(input.clone()) {
      return Self::from_item_fn(cks, item_fn);
    }

    if let Ok(item_impl) = parse2::<syn::ItemImpl>(input.clone()) {
      return Self::from_item_impl(cks, item_impl);
    }

    // if let Ok(closure) = parse2::<ExprClosure>(input.clone()) {
    //   return Self::from_closure(cks, closure);
    // }

    // if let Ok(stmt) = parse2::<Stmt>(input.clone()) {

    // }

    Err(syn::Error::new(
      input.span(),
      "`shyness` can only be applied to functions, closures, or blocks",
    ))
  }

  fn from_item_fn(cks: u64, item_fn: ItemFn) -> syn::Result<Self> {
    println!("{:?}", item_fn.sig.span().source_text());
    match &item_fn.sig.output {
      ReturnType::Default => Err(require_structure_macro_on_return_place_err(
        item_fn.sig.output.span(),
      )),
      ReturnType::Type(rarrow, ty) => {
        match &**ty {
          Type::Macro(type_macro) => {
            // Check if it's the macro
            if !type_macro.mac.path.is_ident("structure") {
              return Err(syn::Error::new(
                type_macro.mac.path.span(),
                "`shyness` requires macro `structure!` on return place",
              ));
            }

            let anonymous_struct = Rc::new(
              parse2::<RawDeclareAnonymousStruct>(type_macro.mac.tokens.clone())
                .and_then(|raw| DeclareAnonymousStruct::from_raw(cks, raw))?,
            );
            // TODO: handle fn body context

            // item_fn.sig.output =
            //   ReturnType::Type(rarrow, Box::new(anonymous_struct.return_type().clone()));

            Ok(Self {
              cks,
              structs: vec![anonymous_struct.clone()],
              input: Input::ItemFn(ItemFnContext::new(cks, item_fn, anonymous_struct)),
            })
          }
          _ => {
            // if return type is not a macro, nothing to do
            Err(require_structure_macro_on_return_place_err(
              item_fn.sig.output.span(),
            ))
          }
        }
      }
    }
  }

  const A: fn() -> u64 = || unsafe { 1 };

  fn from_item_impl(cks: u64, mut item_impl: syn::ItemImpl) -> syn::Result<Self> {
    let mut structs = Vec::new();
    let mut new_item_impl = ItemImpl {
      attrs: item_impl.attrs,
      defaultness: item_impl.defaultness,
      unsafety: item_impl.unsafety,
      impl_token: item_impl.impl_token,
      generics: item_impl.generics,
      trait_: item_impl.trait_,
      self_ty: item_impl.self_ty,
      brace_token: item_impl.brace_token,
      items: Vec::new(),
    };

    for item in item_impl.items {
      match item {
        syn::ImplItem::Const(impl_item_const) => {
          if let Type::Macro(type_macro) = impl_item_const.ty {
            // Check if it's the macro
            if !type_macro.mac.path.is_ident("structure") {
              return Err(syn::Error::new(
                type_macro.mac.path.span(),
                "`shyness` requires macro `structure!` on return place",
              ));
            }

            let anonymous_struct = Rc::new(
              parse2::<RawDeclareAnonymousStruct>(type_macro.mac.tokens.clone())
                .and_then(|raw| DeclareAnonymousStruct::from_raw(cks, raw))?,
            );
            structs.push(anonymous_struct.clone());
          } else {
            new_item_impl
              .items
              .push(syn::ImplItem::Const(impl_item_const));
            continue;
          }

          // match impl_item_const.expr {
          //   syn::Expr::Block(expr_block) => todo!(),
          //   syn::Expr::Call(expr_call) => todo!(),
          //   syn::Expr::Closure(expr_closure) => todo!(),
          //   syn::Expr::Const(expr_const) => todo!(),
          //   syn::Expr::Continue(expr_continue) => todo!(),
          //   syn::Expr::Field(expr_field) => todo!(),
          //   syn::Expr::ForLoop(expr_for_loop) => todo!(),
          //   syn::Expr::Group(expr_group) => todo!(),
          //   syn::Expr::If(expr_if) => todo!(),
          //   syn::Expr::Index(expr_index) => todo!(),
          //   syn::Expr::Infer(expr_infer) => todo!(),
          //   syn::Expr::Let(expr_let) => todo!(),
          //   syn::Expr::Lit(expr_lit) => todo!(),
          //   syn::Expr::Loop(expr_loop) => todo!(),
          //   syn::Expr::Macro(expr_macro) => todo!(),
          //   syn::Expr::Match(expr_match) => todo!(),
          //   syn::Expr::MethodCall(expr_method_call) => todo!(),
          //   syn::Expr::Paren(expr_paren) => todo!(),
          //   syn::Expr::Path(expr_path) => todo!(),
          //   syn::Expr::Range(expr_range) => todo!(),
          //   syn::Expr::RawAddr(expr_raw_addr) => todo!(),
          //   syn::Expr::Reference(expr_reference) => todo!(),
          //   syn::Expr::Repeat(expr_repeat) => todo!(),
          //   syn::Expr::Return(expr_return) => todo!(),
          //   syn::Expr::Struct(expr_struct) => todo!(),
          //   syn::Expr::Try(expr_try) => todo!(),
          //   syn::Expr::TryBlock(expr_try_block) => todo!(),
          //   syn::Expr::Tuple(expr_tuple) => todo!(),
          //   syn::Expr::Unary(expr_unary) => todo!(),
          //   syn::Expr::Unsafe(expr_unsafe) => todo!(),
          //   syn::Expr::Verbatim(token_stream) => todo!(),
          //   syn::Expr::While(expr_while) => todo!(),
          //   syn::Expr::Yield(expr_yield) => todo!(),
          //   _ => todo!(),
          // }
        }
        syn::ImplItem::Fn(impl_item_fn) => todo!(),
        _ => new_item_impl.items.push(item),
      }
    }
    Err(syn::Error::new(
      new_item_impl.span(),
      "`shyness` cannot be applied to `impl` blocks",
    ))
  }

  pub fn derive(self) -> syn::Result<proc_macro2::TokenStream> {
    Ok(quote! {})
  }
}

fn extract_declare_anonymous_struct(ty: Type) -> syn::Result<ParsedType> {
  Ok(match ty {
    Type::Macro(type_macro) => {
      if !is_shyness_structure(&type_macro.mac.path) {
        ParsedType::PassThrough(Type::Macro(type_macro))
      } else {
        let anonymous_struct = DeclareAnonymousStruct::parse_type_macro(type_macro)?;
        ParsedType::Structure {
          ty: anonymous_struct.return_type().clone(),
          structs: vec![Rc::new(anonymous_struct)],
        }
      }
    }
    Type::Path(type_path) => {
      let mut new_path = type_path.clone();
      let mut all_structs = Vec::new();
      let mut has_structure = false;

      // Process each segment's generic arguments
      for segment in &mut new_path.path.segments {
        if let syn::PathArguments::AngleBracketed(ref mut args) = segment.arguments {
          for arg in &mut args.args {
            if let syn::GenericArgument::Type(inner_ty) = arg {
              let parsed = extract_declare_anonymous_struct(inner_ty.clone())?;
              match parsed {
                ParsedType::Structure {
                  ty: new_ty,
                  structs,
                } => {
                  *inner_ty = new_ty;
                  all_structs.extend(structs);
                  has_structure = true;
                }
                ParsedType::PassThrough(pass_ty) => {
                  *inner_ty = pass_ty;
                }
              }
            }
          }
        }
      }

      if has_structure {
        ParsedType::Structure {
          ty: Type::Path(new_path),
          structs: all_structs,
        }
      } else {
        ParsedType::PassThrough(Type::Path(type_path))
      }
    }
    Type::BareFn(type_bare_fn) => {
      let mut new_bare_fn = type_bare_fn.clone();
      let mut all_structs = Vec::new();
      let mut has_structure = false;

      // Process input parameters
      for input in &mut new_bare_fn.inputs {
        if has_structure_macro(&input.ty) {
          return Err(syn::Error::new(
            input.ty.span(),
            "`structure!` cannot be used on input parameters",
          ));
        }
      }

      // Process return type
      if let syn::ReturnType::Type(_, ref mut return_ty) = new_bare_fn.output {
        let parsed = extract_declare_anonymous_struct((**return_ty).clone())?;
        match parsed {
          ParsedType::Structure {
            ty: new_ty,
            structs,
          } => {
            **return_ty = new_ty;
            all_structs.extend(structs);
            has_structure = true;
          }
          ParsedType::PassThrough(pass_ty) => {
            **return_ty = pass_ty;
          }
        }
      }

      if has_structure {
        ParsedType::Structure {
          ty: Type::BareFn(new_bare_fn),
          structs: all_structs,
        }
      } else {
        ParsedType::PassThrough(Type::BareFn(type_bare_fn))
      }
    }
    Type::ImplTrait(type_impl_trait) => {
      let mut new_impl_trait = type_impl_trait.clone();
      let mut all_structs = Vec::new();
      let mut has_structure = false;

      // Process bounds
      for bound in &mut new_impl_trait.bounds {
        if let syn::TypeParamBound::Trait(trait_bound) = bound {
          // Process associated types in trait bounds
          for segment in &mut trait_bound.path.segments {
            if let syn::PathArguments::AngleBracketed(ref mut args) = segment.arguments {
              for arg in &mut args.args {
                if let syn::GenericArgument::Type(inner_ty) = arg {
                  let parsed = extract_declare_anonymous_struct(inner_ty.clone())?;
                  match parsed {
                    ParsedType::Structure {
                      ty: new_ty,
                      structs,
                    } => {
                      *inner_ty = new_ty;
                      all_structs.extend(structs);
                      has_structure = true;
                    }
                    ParsedType::PassThrough(pass_ty) => {
                      *inner_ty = pass_ty;
                    }
                  }
                }
              }
            }
          }
        }
      }

      if has_structure {
        ParsedType::Structure {
          ty: Type::ImplTrait(new_impl_trait),
          structs: all_structs,
        }
      } else {
        ParsedType::PassThrough(Type::ImplTrait(type_impl_trait))
      }
    }
    Type::TraitObject(type_trait_object) => {
      let mut new_trait_object = type_trait_object.clone();
      let mut all_structs = Vec::new();
      let mut has_structure = false;

      // Process bounds similar to ImplTrait
      for bound in &mut new_trait_object.bounds {
        if let syn::TypeParamBound::Trait(trait_bound) = bound {
          for segment in &mut trait_bound.path.segments {
            if let syn::PathArguments::AngleBracketed(ref mut args) = segment.arguments {
              for arg in &mut args.args {
                if let syn::GenericArgument::Type(inner_ty) = arg {
                  let parsed = extract_declare_anonymous_struct(inner_ty.clone())?;
                  match parsed {
                    ParsedType::Structure {
                      ty: new_ty,
                      structs,
                    } => {
                      *inner_ty = new_ty;
                      all_structs.extend(structs);
                      has_structure = true;
                    }
                    ParsedType::PassThrough(pass_ty) => {
                      *inner_ty = pass_ty;
                    }
                  }
                }
              }
            }
          }
        }
      }

      if has_structure {
        ParsedType::Structure {
          ty: Type::TraitObject(new_trait_object),
          structs: all_structs,
        }
      } else {
        ParsedType::PassThrough(Type::TraitObject(type_trait_object))
      }
    }
    Type::Tuple(type_tuple) => {
      let mut structs = Vec::new();
      let mut types = Vec::new();
      for elem in type_tuple.elems.iter() {
        match extract_declare_anonymous_struct(elem.clone())? {
          ParsedType::PassThrough(ty) => {
            types.push(ty);
          }
          ParsedType::Structure { ty, structs: s } => {
            structs.extend(s);
            types.push(ty);
          }
        }
      }

      if structs.is_empty() {
        ParsedType::PassThrough(Type::Tuple(type_tuple))
      } else {
        ParsedType::Structure {
          ty: Type::Tuple(syn::TypeTuple {
            paren_token: type_tuple.paren_token,
            elems: types.into_iter().collect(),
          }),
          structs,
        }
      }
    }
    Type::Array(type_array) => {
      return extract_declare_anonymous_struct(*type_array.elem).map(|parsed| match parsed {
        ParsedType::PassThrough(ty) => ParsedType::PassThrough(ty),
        ParsedType::Structure { ty, structs } => ParsedType::Structure {
          ty: Type::Array(syn::TypeArray {
            bracket_token: type_array.bracket_token,
            elem: Box::new(ty),
            semi_token: type_array.semi_token,
            len: type_array.len,
          }),
          structs,
        },
      });
    }
    Type::Slice(type_slice) => {
      return extract_declare_anonymous_struct(*type_slice.elem).map(|parsed| match parsed {
        ParsedType::PassThrough(ty) => ParsedType::PassThrough(ty),
        ParsedType::Structure { ty, structs } => ParsedType::Structure {
          ty: Type::Slice(TypeSlice {
            bracket_token: type_slice.bracket_token,
            elem: Box::new(ty),
          }),
          structs,
        },
      });
    }
    Type::Paren(type_paren) => return extract_declare_anonymous_struct(*type_paren.elem),
    Type::Ptr(type_ptr) => {
      return extract_declare_anonymous_struct(*type_ptr.elem).map(|parsed| match parsed {
        ParsedType::PassThrough(ty) => ParsedType::PassThrough(ty),
        ParsedType::Structure { ty, structs } => ParsedType::Structure {
          ty: Type::Ptr(syn::TypePtr {
            elem: Box::new(ty),
            mutability: type_ptr.mutability,
            star_token: type_ptr.star_token,
            const_token: type_ptr.const_token,
          }),
          structs,
        },
      });
    }
    Type::Reference(type_reference) => {
      return extract_declare_anonymous_struct(*type_reference.elem).map(|parsed| match parsed {
        ParsedType::PassThrough(ty) => ParsedType::PassThrough(ty),
        ParsedType::Structure { ty, structs } => ParsedType::Structure {
          ty: Type::Reference(syn::TypeReference {
            elem: Box::new(ty),
            mutability: type_reference.mutability,
            and_token: type_reference.and_token,
            lifetime: type_reference.lifetime,
          }),
          structs,
        },
      });
    }
    _ => ParsedType::PassThrough(ty),
  })
}

enum ParsedType {
  PassThrough(Type),
  Structure {
    ty: Type,
    structs: Vec<Rc<DeclareAnonymousStruct>>,
  },
}

fn is_shyness_structure(path: &Path) -> bool {
  if path.is_ident("structure") {
    return true;
  }

  let mut iter = path.segments.iter().rev();
  if let Some(l) = iter.next() {
    if l.ident.eq("structure")
      && let Some(p) = iter.next()
      && p.ident.eq("shyness")
    {
      return true;
    }

    false
  } else {
    false
  }
}

fn has_structure_macro(ty: &Type) -> bool {
  match ty {
    Type::Macro(type_macro) => is_shyness_structure(&type_macro.mac.path),
    _ => false,
  }
}

// #[test]
// fn t() {
//   let foo = ItemFnContext::foo();
//   println!("{}", foo.name);

//   // let bar = ItemFnContext::bar();
//   // println!("{}", bar.name);
// }
