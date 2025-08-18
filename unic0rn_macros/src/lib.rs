use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, parse::Parse, parse::ParseStream, ItemFn, Lit, Token};

// Custom parser for the macro attributes
struct Unic0rnArgs {
    name: Option<String>,
    author: Option<String>,
    contact: Option<String>,
    version: Option<String>,
    description: Option<String>,
}

impl Parse for Unic0rnArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut args = Unic0rnArgs {
            name: None,
            author: None,
            contact: None,
            version: None,
            description: None,
        };
        
        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            let value: Lit = input.parse()?;
            
            if let Lit::Str(lit_str) = value {
                match ident.to_string().as_str() {
                    "name" => args.name = Some(lit_str.value()),
                    "author" => args.author = Some(lit_str.value()),
                    "contact" => args.contact = Some(lit_str.value()),
                    "version" => args.version = Some(lit_str.value()),
                    "description" => args.description = Some(lit_str.value()),
                    _ => {}
                }
            }
            
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        
        Ok(args)
    }
}

/// The #[unic0rn] attribute macro for WASI applications
/// 
/// Usage:
/// ```rust
/// #[unic0rn(
///     name = "My App",
///     author = "Author Name",
///     contact = "author@example.com",
///     version = "1.0.0",
///     description = "My awesome WASI app"
/// )]
/// fn main() {
///     println!("Hello from my app!");
/// }
/// ```
#[proc_macro_attribute]
pub fn unic0rn(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as Unic0rnArgs);
    let input_fn = parse_macro_input!(input as ItemFn);
    
    // Default values
    let name = args.name.unwrap_or_else(|| "Unic0rn App".to_string());
    let author = args.author.unwrap_or_else(|| "Unknown".to_string());
    let contact = args.contact.unwrap_or_else(|| "No contact".to_string());
    let version = args.version.unwrap_or_else(|| "0.1.0".to_string());
    let description = args.description.unwrap_or_else(|| "A Unic0rn WASI application".to_string());
    
    // Extract the original function body
    let fn_block = &input_fn.block;
    
    // Rename the user's function to app_main internally
    let app_main = quote::format_ident!("app_main");
    
    // Generate the wrapped main function
    let output = quote! {
        fn #app_main() {
            #fn_block
        }
        
        fn main() {
            use unic0rn_sdk::{get_stage, Stage, AppManifest};
            
            match get_stage() {
                Stage::Manifest => {
                    let manifest = AppManifest::new(
                        #name,
                        #author,
                        #contact,
                        #version,
                        #description
                    );
                    manifest.output();
                }
                Stage::Main => {
                    #app_main();
                }
            }
        }
    };
    
    TokenStream::from(output)
}
