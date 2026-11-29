use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};


#[proc_macro_attribute]
pub fn log_scope(
    _attr: TokenStream,
    item: TokenStream
) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);

    let name = &function.sig.ident;
    let body = &function.block;
    let signature = &function.sig;
    let visibility = &function.vis;
    let attributes = &function.attrs;

    quote! {
        #(#attributes)*
        #visibility #signature {
            let _log_scope = ::logger::LogScope::new(
                file!(),
                stringify!(#name)
            );

            #body
        }
    }.into()
}