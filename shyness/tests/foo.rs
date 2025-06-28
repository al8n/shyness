use shyness::{Anonymous, AnonymousBridge, Checksumed};

use shyness::shyness;

#[shyness]
pub fn foo() -> structure! {
     name: String,
     age: u32,
     address: String,
   } {
  100
}

#[test]
fn test() {}

// struct Foo {

// }

// impl Anonymous<100> for Checksumed<fn(Foo) -> u64, 100> {
//     type Type;
// }

// fn foo() -> <fn() -> u64 as Anonymous<100>>::Type {
//   0
// }
