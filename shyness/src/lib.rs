#![no_std]

pub use shyness_derive::*;

/// A trait for linking the anonymous structs.
pub trait Anonymous<const CHECKSUM: u64> {
  /// The actually hidden anonymous structs.
  type Type;
}

pub struct AnonymousBridge<T: ?Sized, const CHECKSUM: u64> {
  _phantom: core::marker::PhantomData<T>,
}

// impl<T> Anonymous<100> for AnonymousBridge<T, 100> {
//   type Type = Foo;
// }

pub trait Output {
  type Output;
}

pub struct Checksumed<F: ?Sized, const N: u64> {
  _phantom: core::marker::PhantomData<F>,
}

// impl<F, const N: u64> Anonymous<N> for F
// where
//   F: Fn() -> u64,
//   // T: Output,
// {
//   type Type = u64;
//   // type OutputType = T::Output;
// }

struct Foo {
  name: u64,
  age: u32,
  address: u16,
}

struct Bar;

impl Bar {
  const A: u64 = match 100usize {
    100 => 100,
    _ => 0,
  };
}

#[test]
fn test() {
  
}