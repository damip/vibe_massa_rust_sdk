//! Proc-macro for exporting Massa smart contract functions.
//!
//! Use `#[massa_export]` on a Rust function that takes `&[u8]` and returns
//! `Vec<u8>`. The macro generates the ABI-compatible wrapper so no manual
//! `extern "C"` or pointer handling is needed.
//!
//! # Function signature
//! ```rust,ignore
//! # extern crate alloc;
//! # use massa_export::massa_export;
//! #[massa_export]
//! pub fn entry(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
//!     // decode using massa_types::Args and return serialized output
//!     alloc::vec::Vec::new()
//! }
//! ```
//!
//! # Example
//! ```rust,ignore
//! extern crate alloc;
//!
//! use massa_export::massa_export;
//! use massa_sc_sdk::Args;
//!
//! #[massa_export]
//! pub fn add(binary_args: &[u8]) -> alloc::vec::Vec<u8> {
//!     let mut args = Args::from_bytes(binary_args.to_vec());
//!     let a = args.next_u64().unwrap();
//!     let b = args.next_u64().unwrap();
//!     let mut out = Args::new();
//!     out.add_u64(a + b);
//!     out.into_bytes()
//! }
//! ```

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, ReturnType, Type, parse_macro_input};

/// Export a Rust function as a Massa ABI entry point.
#[proc_macro_attribute]
/// Generates an ABI wrapper that accepts/returns AS-compatible buffers.
pub fn massa_export(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut func = parse_macro_input!(item as ItemFn);
    let sig = &func.sig;

    let valid_args = sig.inputs.len() == 1 && matches_slice_u8_ref(&sig.inputs[0]);
    if !valid_args {
        return compile_error("massa_export expects a single argument: &[u8]");
    }

    if !matches_vec_u8(&sig.output) {
        return compile_error("massa_export expects return type Vec<u8>");
    }

    let name = sig.ident.clone();
    let inner_name = format_ident!("__massa_internal_{}", name);
    func.sig.ident = inner_name.clone();

    let wrapper = quote! {
        #[unsafe(no_mangle)]
        pub extern "C" fn #name(arg_ptr: i32) -> i32 {
            let input = ::massa_sc_sdk::memory::read_buffer(arg_ptr);
            let output = #inner_name(&input);
            ::massa_sc_sdk::memory::alloc_buffer(&output)
        }
    };

    TokenStream::from(quote! {
        #func
        #wrapper
    })
}

fn matches_slice_u8_ref(arg: &syn::FnArg) -> bool {
    let syn::FnArg::Typed(pat) = arg else {
        return false;
    };
    let Type::Reference(reference) = &*pat.ty else {
        return false;
    };
    let Type::Slice(slice) = &*reference.elem else {
        return false;
    };
    matches_u8(&slice.elem)
}

fn matches_vec_u8(ret: &ReturnType) -> bool {
    let ReturnType::Type(_, ty) = ret else {
        return false;
    };
    let Type::Path(path) = &**ty else {
        return false;
    };
    let last = path.path.segments.last();
    let Some(seg) = last else { return false };
    if seg.ident != "Vec" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else {
        return false;
    };
    if args.args.len() != 1 {
        return false;
    }
    match args.args.first() {
        Some(syn::GenericArgument::Type(ty)) => matches_u8(ty),
        _ => false,
    }
}

fn matches_u8(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if path.path.segments.last().map(|s| s.ident == "u8").unwrap_or(false))
}

fn compile_error(message: &str) -> TokenStream {
    TokenStream::from(quote! { compile_error!(#message); })
}
