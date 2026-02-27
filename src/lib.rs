#![allow(incomplete_features)]
#![feature(type_info)]
#![feature(const_trait_impl)]
#![allow(unused)]
#![feature(const_cmp)]
#![feature(min_generic_const_args)]

use core::any::TypeId;
use core::mem::type_info::{Field, Type, TypeKind};
use tuple_index::*;


pub const trait TupleType{
    fn get_index<T: 'static>() -> usize{
        const{
            let type_info = Type::of::<Self>();
            let TypeKind::Tuple(tuple) = type_info.kind else { panic!("not a tuple") };
            let field = tuple.fields;
            let mut index = 0;
            let len = field.len();
            loop {
                if index == len {
                    panic!("not found");
                }
                if field[index].ty == TypeId::of::<T>() {
                    break;
                }
                index += 1;
            }
            index
        }
    }
    // fn get<T>(&self) -> &T;
}


#[macro_export]
macro_rules! tuple_get {
    ($t:ty where $d:ty : $i:expr) => {
        TupleIndex::<const{ <$t as TupleType>::get_index::<$d>() }, $t>::index($i)
    };
}

#[macro_export]
macro_rules! tuple_swap {
    ($t:ty where $d:ty : $i:expr) => {
        TupleIndex::<const{ <$t as TupleType>::get_index::<$d>() }, $t>::swap_with_first($i)
    };
}



pub struct TupleIndex<const N: usize, T>{
    a: core::marker::PhantomData<[T; N]>
}


tuple_type_impl!(1);
tuple_type_impl!(2);
tuple_type_impl!(3);
tuple_type_impl!(4);
tuple_type_impl!(5);
tuple_type_impl!(6);
tuple_type_impl!(7);
tuple_type_impl!(8);
tuple_type_impl!(9);
tuple_type_impl!(10);
tuple_type_impl!(11);
tuple_type_impl!(12);
tuple_type_impl!(13);
tuple_type_impl!(14);
tuple_type_impl!(15);
tuple_type_impl!(16);
tuple_type_impl!(17);
tuple_type_impl!(18);
tuple_type_impl!(19);
tuple_type_impl!(20);
tuple_type_impl!(21);
tuple_type_impl!(22);
tuple_type_impl!(23);
tuple_type_impl!(24);
tuple_type_impl!(25);
tuple_type_impl!(26);
tuple_type_impl!(27);
tuple_type_impl!(28);
tuple_type_impl!(29);
tuple_type_impl!(30);
tuple_type_impl!(31);
tuple_type_impl!(32);
tuple_type_impl!(33);
tuple_type_impl!(34);
tuple_type_impl!(35);
tuple_type_impl!(36);
tuple_type_impl!(37);
tuple_type_impl!(38);
tuple_type_impl!(39);
tuple_type_impl!(40);


#[cfg(test)]
mod test{
    use core::any::TypeId;

    use super::*;
    
    #[test]
    fn test_type_id() {
    
        let a: (i32, f64, &str, bool) = (1i32, 3.0f64, "a", true);
        
        // let b = TupleIndex::<const{ <(i32, f64, &str, bool) as TupleType>::get_index::<&str>() }>::index(a);
        let b = tuple_get!((i32, f64, &str, bool) where f64 : a);

        // let t = <(i32, f64, &str, bool) as TupleType>::get_field();
        println!("type: {:?}", b);
        
    }
}