use proc_macro::TokenStream;
use quote::format_ident;
use quote::quote;
use syn::parse_macro_input;
use syn::DeriveInput;
use syn::Lifetime;
use syn::WhereClause;

#[proc_macro_derive(CapacityDisplay)]
pub fn capacity_display_derive(input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as DeriveInput);
  let name = &input.ident;
  let (impl_generics, ty_generics, where_clause) =
    input.generics.split_for_impl();

  let has_type_params = input.generics.type_params().next().is_some();
  let where_clause = if has_type_params {
    let mut clause = where_clause.cloned().unwrap_or_else(|| WhereClause {
      where_token: Default::default(),
      predicates: Default::default(),
    });
    let lifetime = find_unique_lifetime(&input.generics, "__cb");
    clause.predicates.push(syn::parse_quote!(
      for<#lifetime> &#lifetime Self: ::capacity_builder::StringAppendable<#lifetime>
    ));
    Some(clause)
  } else {
    where_clause.cloned()
  };

  let string_ty_param = find_unique_type_param(&input.generics, "TString");

  let expanded = quote! {
    impl #impl_generics #name #ty_generics #where_clause {
      #[allow(clippy::inherent_to_string_shadow_display)]
      pub fn to_string(&self) -> ::std::string::String {
        ::capacity_builder::StringBuilder::<::std::string::String>::build(|builder| {
          builder.append(self)
        }).unwrap()
      }

      pub fn to_custom_string<#string_ty_param: ::capacity_builder::StringType>(&self) -> #string_ty_param {
        ::capacity_builder::StringBuilder::<#string_ty_param>::build(|builder| {
          builder.append(self)
        }).unwrap()
      }
    }

    impl #impl_generics ::std::fmt::Display for #name #ty_generics #where_clause {
      fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        ::capacity_builder::StringBuilder::<::std::string::String>::fmt(f, |builder| {
          builder.append(self)
        })
      }
    }
  };

  // Return the modified implementation
  TokenStream::from(expanded)
}

fn find_unique_type_param(
  generics: &syn::Generics,
  preferred: &str,
) -> syn::Ident {
  let mut candidate = preferred.to_string();
  while generics.type_params().any(|tp| tp.ident == candidate)
    || generics.const_params().any(|cp| cp.ident == candidate)
  {
    candidate = format!("__{}", candidate);
  }
  format_ident!("{}", candidate)
}

fn find_unique_lifetime(generics: &syn::Generics, preferred: &str) -> Lifetime {
  let mut candidate = preferred.to_string();
  while generics
    .lifetimes()
    .any(|lt| lt.lifetime.ident == candidate)
  {
    candidate = format!("__{}", candidate);
  }
  syn::parse_str(&format!("'{}", candidate)).unwrap()
}
