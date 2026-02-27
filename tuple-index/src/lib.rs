

use proc_macro::TokenStream;


#[proc_macro]
pub fn tuple_type_impl(input: TokenStream) -> TokenStream {
    let l = syn::parse_macro_input!(input as syn::LitInt);
    

    let n = l.base10_parse::<usize>().unwrap();
    
    // 生成泛型参数列表 (T1, T2, T3, ...)
    let generics = (1..=n).map(|i| {
        let ident = syn::Ident::new(&format!("T{i}"), proc_macro2::Span::call_site());
        quote::quote! { #ident }
    }).collect::<Vec<_>>();
    let tuple_type = if generics.len() == 1{
        quote::quote! { ( #(#generics),*, ) }
    }else{
        quote::quote! { ( #(#generics),* ) }
    };
    


    let impl_blocks = (0..n).map(|idx| {
        // 计算当前索引对应的泛型参数 (0->T1, 1->T2, ...)
        let type_idx = idx + 1;
        let return_type = syn::Ident::new(&format!("T{type_idx}"), proc_macro2::Span::call_site());
        let idxi = syn::LitInt::new(&format!("{idx}"), proc_macro2::Span::call_site());
        
        let (swapped_generics, new_tuple_type) = if idx == 0 {
            // 索引0和自己交换，类型不变
            let generics = quote::quote! { #(#generics),* };
            let tuple = quote::quote! { ( #generics, ) };
            (generics, tuple)
        } else {
            // 交换索引0和idx的泛型类型，生成新的泛型列表和元组类型
            let mut swapped = generics.clone();
            swapped.swap(0, idx); // 交换第0位和目标索引位的泛型
            
            // 拼接交换后的泛型参数（如 T3, T2, T1）
            let generics = quote::quote! { #(#swapped),* };
            // 拼接交换后的元组类型（如 (T3, T2, T1)）
            let tuple = quote::quote! { ( #generics, ) };
            (generics, tuple)
        };

        let tuple_elements = (0..n).map(|pos| {
            if pos == 0 {
                // 第0位放目标索引的元素
                let idx = syn::LitInt::new(&format!("{idx}"), proc_macro2::Span::call_site());
                quote::quote! { input.#idx }
            } else if pos == idx {
                // 目标索引位放原第0位元素
                quote::quote! { input.0 }
            } else {
                // 其他位置保持不变
                let pos = syn::LitInt::new(&format!("{pos}"), proc_macro2::Span::call_site());
                quote::quote! { input.#pos }
            }
        }).collect::<Vec<_>>();
        let new_tuple = if tuple_elements.len() == 1 {
            quote::quote! { ( #(#tuple_elements),*, ) }
        } else {
            quote::quote! { ( #(#tuple_elements),* ) }
        };

        let tuple_elements = (0..n).map(|i|{
            let i = syn::LitInt::new(&format!("{i}"), proc_macro2::Span::call_site());
            quote::quote! { input.#i }
        }).collect::<Vec<_>>();;

        quote::quote! {
            impl<#(#generics),*> TupleIndex<#idxi, #tuple_type> {
                pub fn index(input: #tuple_type) -> #return_type {
                    input.#idxi
                }

                pub fn swap_with_first(input: #tuple_type) -> #new_tuple_type {
                    #new_tuple
                }

            }

            

        }
    }).collect::<Vec<_>>();

    quote::quote!{
        const impl< #(#generics),* > TupleType for #tuple_type {}

        #(#impl_blocks)*
    }.into()
}



/*

这个例子中 输入的数字是 “4” 

因此泛型参数有 “4” 个，组成一个元组
重复 “4” 次，分别生成获取这个元组从0~3的元素的函数

当宏输入是5时，应该生成 5 个泛型参数
重复5次生成获取这个元组第0~4个元素的函数

impl TupleIndex<0>{
    pub fn index<T1, T2, T3, T4>(input: (T1, T2, T3, T4)) -> T1{
        input.0
    }
}

impl TupleIndex<1>{
    pub fn index<T1, T2, T3, T4>(input: (T1, T2, T3, T4)) -> T2{
        input.1
    }
}

impl TupleIndex<2>{
    pub fn index<T1, T2, T3, T4>(input: (T1, T2, T3, T4)) -> T3{
        input.2
    }
}

impl TupleIndex<3>{
    pub fn index<T1, T2, T3, T4>(input: (T1, T2, T3, T4)) -> T4{
        input.3
    }
}


*/