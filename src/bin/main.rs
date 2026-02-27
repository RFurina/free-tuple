#![allow(incomplete_features)]
#![feature(type_info)]
#![feature(const_trait_impl)]
#![allow(unused)]
#![feature(const_cmp)]
#![feature(min_generic_const_args)]


use core::any::TypeId;

use free_tuple::*;

fn main() {
    let a = (1,3.5, TypeId::of::<i32>(), String::from("Hello, world!"));
    let b = tuple_swap!((i32, f64, TypeId, String) where String : a);
    println!("{:?}", b);
}