// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#[cfg(proc_macro)]
use proc_macro::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Expr, Lit};

/// `(target_feature_name, witness_type_name, implied_target_features)`
type Feature = (&'static str, &'static str, &'static [&'static str]);

/// The x86 and x86-64 features.
///
/// Implied features mirror the transitive closure of rustc's own implications
/// (`rustc --print cfg -C target-feature=+avx2`). Soundness does not depend on
/// them: an entry without a matching `Implies` impl in `simd_tokens` fails to
/// compile.
#[rustfmt::skip]
const X86_FEATURES: &[Feature] = &[
    // LINT.IfChange(x86_features)
    // go/keep-sorted start
    ("adx", "Adx", &[]),
    ("aes", "Aes", &["sse", "sse2"]),
    ("avx", "Avx", &["sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx2", "Avx2", &["avx", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512bf16", "Avx512bf16", &["avx", "avx2", "avx512bw", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512bitalg", "Avx512bitalg", &["avx", "avx2", "avx512bw", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512bw", "Avx512bw", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512cd", "Avx512cd", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512dq", "Avx512dq", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512f", "Avx512f", &["avx", "avx2", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512fp16", "Avx512fp16", &["avx", "avx2", "avx512bw", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512ifma", "Avx512ifma", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vbmi", "Avx512vbmi", &["avx", "avx2", "avx512bw", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vbmi2", "Avx512vbmi2", &["avx", "avx2", "avx512bw", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vl", "Avx512vl", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vnni", "Avx512vnni", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vp2intersect", "Avx512vp2intersect", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avx512vpopcntdq", "Avx512vpopcntdq", &["avx", "avx2", "avx512f", "f16c", "fma", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avxifma", "Avxifma", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avxneconvert", "Avxneconvert", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avxvnni", "Avxvnni", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avxvnniint16", "Avxvnniint16", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("avxvnniint8", "Avxvnniint8", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("bmi1", "Bmi1", &[]),
    ("bmi2", "Bmi2", &[]),
    ("cmpxchg16b", "Cmpxchg16b", &[]),
    ("f16c", "F16c", &["avx", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("fma", "Fma", &["avx", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("fxsr", "Fxsr", &[]),
    ("gfni", "Gfni", &["sse", "sse2"]),
    ("kl", "Kl", &["sse", "sse2"]),
    ("lzcnt", "Lzcnt", &[]),
    ("movbe", "Movbe", &[]),
    ("pclmulqdq", "Pclmulqdq", &["sse", "sse2"]),
    ("popcnt", "Popcnt", &[]),
    ("rdrand", "Rdrand", &[]),
    ("rdseed", "Rdseed", &[]),
    ("sha", "Sha", &["sse", "sse2"]),
    ("sha512", "Sha512", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("sm3", "Sm3", &["avx", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("sm4", "Sm4", &["avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("sse", "Sse", &[]),
    ("sse2", "Sse2", &["sse"]),
    ("sse3", "Sse3", &["sse", "sse2"]),
    ("sse4.1", "Sse41", &["sse", "sse2", "sse3", "ssse3"]),
    ("sse4.2", "Sse42", &["sse", "sse2", "sse3", "sse4.1", "ssse3"]),
    ("sse4a", "Sse4a", &["sse", "sse2", "sse3"]),
    ("ssse3", "Ssse3", &["sse", "sse2", "sse3"]),
    ("tbm", "Tbm", &[]),
    ("vaes", "Vaes", &["aes", "avx", "avx2", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("vpclmulqdq", "Vpclmulqdq", &["avx", "pclmulqdq", "sse", "sse2", "sse3", "sse4.1", "sse4.2", "ssse3"]),
    ("widekl", "Widekl", &["kl", "sse", "sse2"]),
    ("xsave", "Xsave", &[]),
    ("xsavec", "Xsavec", &["xsave"]),
    ("xsaveopt", "Xsaveopt", &["xsave"]),
    ("xsaves", "Xsaves", &["xsave"]),
    // go/keep-sorted end
    // LINT.ThenChange(../../simd_tokens/src/features/x86.rs:x86_features)
];

/// The AArch64 features. See [`X86_FEATURES`].
///
/// `aes` and `sm4` exist on both architectures, with the same witness name.
#[rustfmt::skip]
const AARCH64_FEATURES: &[Feature] = &[
    // LINT.IfChange(aarch64_features)
    // go/keep-sorted start
    ("aes", "Aes", &["neon"]),
    ("bf16", "Bf16", &[]),
    ("bti", "Bti", &[]),
    ("crc", "Crc", &[]),
    ("dit", "Dit", &[]),
    ("dotprod", "Dotprod", &["neon"]),
    ("dpb", "Dpb", &[]),
    ("dpb2", "Dpb2", &["dpb"]),
    ("f32mm", "F32mm", &["fp16", "neon", "sve"]),
    ("f64mm", "F64mm", &["fp16", "neon", "sve"]),
    ("fcma", "Fcma", &["neon"]),
    ("fhm", "Fhm", &["fp16", "neon"]),
    ("flagm", "Flagm", &[]),
    ("fp16", "Fp16", &["neon"]),
    ("frintts", "Frintts", &[]),
    ("i8mm", "I8mm", &[]),
    ("jsconv", "Jsconv", &["neon"]),
    ("lse", "Lse", &[]),
    ("mte", "Mte", &[]),
    ("neon", "Neon", &[]),
    ("paca", "Paca", &[]),
    ("pacg", "Pacg", &[]),
    ("rand", "Rand", &[]),
    ("rcpc", "Rcpc", &[]),
    ("rcpc2", "Rcpc2", &["rcpc"]),
    ("rdm", "Rdm", &["neon"]),
    ("sb", "Sb", &[]),
    ("sha2", "Sha2", &["neon"]),
    ("sha3", "Sha3", &["neon", "sha2"]),
    ("sm4", "Sm4", &["neon"]),
    ("ssbs", "Ssbs", &[]),
    ("sve", "Sve", &["fp16", "neon"]),
    ("sve2", "Sve2", &["fp16", "neon", "sve"]),
    ("sve2-aes", "Sve2Aes", &["aes", "fp16", "neon", "sve", "sve2"]),
    ("sve2-bitperm", "Sve2Bitperm", &["fp16", "neon", "sve", "sve2"]),
    ("sve2-sha3", "Sve2Sha3", &["fp16", "neon", "sha2", "sha3", "sve", "sve2"]),
    ("sve2-sm4", "Sve2Sm4", &["fp16", "neon", "sm4", "sve", "sve2"]),
    // go/keep-sorted end
    // LINT.ThenChange(../../simd_tokens/src/features/aarch64.rs:aarch64_features)
];

/// Iterates over the features of all architectures.
fn all_features() -> impl Iterator<Item = &'static Feature> {
    X86_FEATURES.iter().chain(AARCH64_FEATURES)
}

/// Returns the features that `explicit` implies according to `table`, without
/// the ones that `explicit` already lists.
fn implied_features(
    table: &[Feature],
    explicit: &std::collections::BTreeSet<&'static str>,
) -> std::collections::BTreeSet<&'static str> {
    table
        .iter()
        .filter(|(feature, ..)| explicit.contains(feature))
        .flat_map(|(.., implied)| implied.iter().copied())
        .filter(|feature| !explicit.contains(feature))
        .collect()
}

/// Returns the `simd_tokens` module that a token's fields come from, and its
/// features.
///
/// `aes` and `sm4` exist on both architectures and imply different features on
/// each. A token with only such fields needs a qualified path (`x86::Aes`);
/// otherwise this returns `None` and the token proves just the listed features.
fn token_architecture(
    field_tys: &[&syn::Type],
    features: &std::collections::BTreeSet<&'static str>,
) -> Option<(&'static str, &'static [Feature])> {
    let modules = [("x86", X86_FEATURES), ("aarch64", AARCH64_FEATURES)];
    let qualified_with = |ty: &syn::Type, module: &str| {
        let syn::Type::Path(path) = ty else { return false };
        path.path.segments.iter().rev().nth(1).is_some_and(|segment| segment.ident == module)
    };
    let mut candidates = modules.into_iter().filter(|(module, table)| {
        features.iter().all(|feature| table.iter().any(|(f, ..)| f == feature))
            && !modules.iter().any(|(other, _)| {
                other != module && field_tys.iter().any(|ty| qualified_with(ty, other))
            })
    });
    let found = candidates.next()?;
    candidates.next().is_none().then_some(found)
}

/// Derives `SimdToken`, `Has<Feature>`, and `Debug` implementations for a tuple
/// struct of feature witness types (such as `x86::Avx2`, `aarch64::Neon`,
/// `aarch64::Aes`).
///
/// The token also implements `Has<Feature>` for every feature that its fields
/// imply, so `struct MyToken(x86::Avx2)` can be passed to an `sse4.1` kernel.
/// `Aes` and `Sm4` exist on both x86 and AArch64, so a token with only those
/// fields must write them as `x86::Aes` or `aarch64::Aes` to get this.
///
/// Combine with `#[derive(Copy, Clone, SimdToken)]`. Works in
/// `#![forbid(unsafe_code)]` crates.
///
/// # Example
///
/// ```ignore
/// use simd_tokens::aarch64::{Aes, Neon};
/// use simd_tokens::SimdToken;
///
/// #[derive(Copy, Clone, SimdToken)]
/// pub struct FancyNeon(Neon, Aes);
/// ```
#[cfg(proc_macro)]
#[proc_macro_derive(SimdToken)]
pub fn derive_simd_token(input: TokenStream) -> TokenStream {
    derive_simd_token_impl(input.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn resolve_field_feature(ty: &syn::Type) -> Result<&'static str, syn::Error> {
    let syn::Type::Path(syn::TypePath { qself: None, path }) = ty else {
        return Err(syn::Error::new_spanned(
            ty,
            "expected a feature witness type (e.g. `Avx2` or `x86::Avx2`)",
        ));
    };
    let Some(segment) = path.segments.last() else {
        return Err(syn::Error::new_spanned(
            ty,
            "expected a feature witness type (e.g. `Avx2` or `x86::Avx2`)",
        ));
    };
    if !segment.arguments.is_none() {
        return Err(syn::Error::new_spanned(
            ty,
            "expected a feature witness type without generic arguments (e.g. `Avx2` or `x86::Avx2`)",
        ));
    }
    let ident = segment.ident.to_string();
    all_features()
        .find(|(_, witness_name, _)| *witness_name == ident)
        .map(|(feature_str, ..)| *feature_str)
        .ok_or_else(|| {
            syn::Error::new_spanned(
                ty,
                format!(
                    "#[derive(SimdToken)] does not recognize feature witness type `{ident}`; \
                     expected a witness type from `simd_tokens::x86` or `simd_tokens::aarch64`"
                ),
            )
        })
}

fn derive_simd_token_impl(
    input: proc_macro2::TokenStream,
) -> Result<proc_macro2::TokenStream, syn::Error> {
    let input: syn::DeriveInput = syn::parse2(input)?;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "#[derive(SimdToken)] does not support generic parameters",
        ));
    }
    let syn::Data::Struct(syn::DataStruct { fields: syn::Fields::Unnamed(fields), .. }) =
        &input.data
    else {
        return Err(syn::Error::new_spanned(
            &input,
            "#[derive(SimdToken)] requires a tuple struct of feature witness types",
        ));
    };

    let vis = &input.vis;
    let name = &input.ident;
    let field_tys: Vec<&syn::Type> = fields.unnamed.iter().map(|f| &f.ty).collect();
    if field_tys.is_empty() {
        return Err(syn::Error::new_spanned(
            &input,
            "#[derive(SimdToken)] requires at least one feature witness field",
        ));
    }

    let mut seen_features = std::collections::BTreeSet::new();
    let mut feature_impls = Vec::with_capacity(field_tys.len());
    let mut feature_strs = Vec::with_capacity(field_tys.len());
    for (idx, ty) in field_tys.iter().enumerate() {
        let feature_str = resolve_field_feature(ty)?;
        if !seen_features.insert(feature_str) {
            return Err(syn::Error::new_spanned(
                ty,
                format!(
                    "#[derive(SimdToken)] found a duplicate feature witness for target feature \
                     `{feature_str}`; list each feature witness only once"
                ),
            ));
        }
        feature_strs.push(feature_str);
        let index = syn::Index::from(idx);
        // `Has<T>` requires `T: FeatureWitness`, so this impl also rejects a
        // local type that shadows a witness name. The trait path carries the
        // field's span so that the error points at the field type.
        let has_trait = quote_spanned! {ty.span()=> ::simd_tokens::Has<#ty> };
        feature_impls.push(quote! {
            impl #has_trait for #name {
                #[inline(always)]
                fn get(&self) -> #ty {
                    self.#index
                }
            }
        });
    }

    // Features implied by the listed ones. `Implies` is only implemented inside
    // `simd_tokens`, so this needs no `unsafe` here.
    if let Some((module, table)) = token_architecture(&field_tys, &seen_features) {
        let module = format_ident!("{module}");
        for implied in implied_features(table, &seen_features) {
            let field = feature_strs
                .iter()
                .position(|feature| {
                    table.iter().any(|(f, _, implies)| f == feature && implies.contains(&implied))
                })
                .expect("implied features come from one of the listed features");
            let index = syn::Index::from(field);
            let witness = feature_to_witness(implied).expect("implied features are listed too");
            let ty = quote! { ::simd_tokens::#module::#witness };
            // Spanned so that errors point at the field, as for `has_trait` above.
            let implied = quote_spanned! {field_tys[field].span()=>
                ::simd_tokens::features::Implies::<#ty>::implied
            };
            feature_impls.push(quote! {
                impl ::simd_tokens::Has<#ty> for #name {
                    #[inline(always)]
                    fn get(&self) -> #ty {
                        #implied(self.#index)
                    }
                }
            });
        }
    }

    Ok(quote! {
        impl ::simd_tokens::SimdToken for #name {
            #[inline(always)]
            fn try_new() -> ::core::option::Option<Self> {
                #[cfg(all(#(target_feature = #feature_strs),*))]
                {
                    ::core::option::Option::Some(Self(
                        #(<#field_tys>::try_new()?),*
                    ))
                }
                #[cfg(not(all(#(target_feature = #feature_strs),*)))]
                {
                    const SUPPORTED: u8 = 0x00;
                    const NOT_SUPPORTED: u8 = 0x01;
                    const SF_FLAG_SET: u8 = 0x80;
                    const NOT_CHECKED: u8 = 0xFF;
                    static CACHE: ::core::sync::atomic::AtomicU8 =
                        ::core::sync::atomic::AtomicU8::new(NOT_CHECKED);

                    #[cold]
                    #[inline(never)]
                    fn detect() -> bool {
                        let supported = #(<#field_tys>::try_new().is_some())&&*;
                        CACHE.store(
                            if supported { SUPPORTED } else { NOT_SUPPORTED },
                            ::core::sync::atomic::Ordering::Relaxed,
                        );
                        supported
                    }

                    let state = CACHE.load(::core::sync::atomic::Ordering::Relaxed);
                    let supported = if state == SUPPORTED {
                        true
                    } else if state < SF_FLAG_SET {
                        false
                    } else {
                        ::core::hint::cold_path();
                        detect()
                    };
                    if supported {
                        // SAFETY: runtime detection confirmed all required features.
                        ::core::option::Option::Some(Self(
                            #(unsafe { <#field_tys>::new_unchecked() }),*
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
            }

            #[inline(always)]
            fn as_static(self) -> &'static Self {
                Self::as_static(self)
            }
        }

        #[allow(dead_code)]
        impl #name {
            /// Checks CPU features at runtime. Returns `Some(token)` if all
            /// required features are present. The result is cached after the
            /// first call.
            #[inline(always)]
            #vis fn try_new() -> ::core::option::Option<Self> {
                <Self as ::simd_tokens::SimdToken>::try_new()
            }

            /// Returns a `'static` reference to this token, e.g. for use as a
            /// `&'static dyn Trait` in dispatch tables.
            ///
            /// Tokens are zero-sized and stay valid for the lifetime of the
            /// process, so this needs no allocation or synchronization.
            #[inline(always)]
            #vis const fn as_static(self) -> &'static Self {
                const {
                    &Self(
                        // SAFETY: `self` is a token, which proves that all required
                        // features are available.
                        #(unsafe { <#field_tys>::new_unchecked() }),*
                    )
                }
            }
        }

        impl ::core::fmt::Debug for #name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(::core::stringify!(#name))
            }
        }

        #(#feature_impls)*
    })
}

/// Maps a single feature string to its witness struct identifier in `simd_tokens::features`.
fn feature_to_witness(feature: &str) -> Option<syn::Ident> {
    let (_, witness_name, _) = all_features().find(|(f, ..)| *f == feature)?;
    Some(format_ident!("{witness_name}"))
}

/// Extracts all `target_feature` names enabled on the function.
///
/// Parses `#[target_feature(enable = "feature1,feature2,...")]` attributes and
/// returns the sorted set of individual features (empty if there are none).
///
/// Fails closed: any `#[target_feature]` attribute that is not a list of
/// `enable = "..."` items is an error. rustc accepts more than the single
/// `enable = "..."` form (e.g. `#[target_feature(enable = "a", enable = "b")]`
/// or a trailing comma), and silently skipping such an attribute would leave
/// its features unchecked by the safe wrapper.
fn extract_features(
    attrs: &[syn::Attribute],
) -> Result<std::collections::BTreeSet<String>, syn::Error> {
    let mut features = std::collections::BTreeSet::new();
    for attr in attrs {
        if !attr.path().is_ident("target_feature") {
            continue;
        }
        let items = attr.parse_args_with(
            syn::punctuated::Punctuated::<syn::MetaNameValue, syn::Token![,]>::parse_terminated,
        )?;
        for name_value in items {
            if !name_value.path.is_ident("enable") {
                return Err(syn::Error::new_spanned(
                    &name_value.path,
                    "#[simd_entry] expected `enable = \"...\"` in #[target_feature(...)]",
                ));
            }
            let Expr::Lit(syn::ExprLit { lit: Lit::Str(lit_str), .. }) = &name_value.value else {
                return Err(syn::Error::new_spanned(
                    &name_value.value,
                    "#[simd_entry] expected a string literal in #[target_feature(enable = ...)]",
                ));
            };
            features.extend(lit_str.value().split(',').map(|s| s.trim().to_string()));
        }
    }
    Ok(features)
}

/// Parsed attribute options for the `#[simd_entry]` attribute macro.
struct Options {
    /// `expose_raw_variant[= name]`: expose the token-free `#[target_feature]`
    /// function publicly (with the wrapper's visibility).
    ///
    /// `None` means the attribute argument was absent, so the token-free
    /// function stays private and hidden under its `__<fn>_inner` name.
    /// `Some(None)` is the bare flag, which exposes it as `<fn>_raw`.
    /// `Some(Some(name))` overrides that default name.
    expose_raw_variant: Option<Option<syn::Ident>>,
    allow_no_target_features: bool,
    /// `still_unsafe`: keep an `unsafe fn` unsafe to call. `#[simd_entry]`
    /// rejects an `unsafe fn` without this option, and this option on a safe
    /// `fn`. Holds the argument's path (for error spans) if given.
    still_unsafe: Option<syn::Path>,
}

impl Options {
    /// Parses the attribute parameters.
    fn parse(attr: proc_macro2::TokenStream) -> Result<Self, syn::Error> {
        let mut expose_raw_variant = None;
        let mut allow_no_target_features = false;
        let mut still_unsafe = None;

        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("expose_raw_variant") {
                if !meta.input.peek(syn::Token![=]) {
                    // Bare flag: the name defaults to `<fn>_raw`.
                    expose_raw_variant = Some(None);
                    return Ok(());
                }
                let ident = meta
                    .value()?
                    .parse::<syn::Ident>()
                    .map_err(|_| meta.error("expected expose_raw_variant = name"))?;
                expose_raw_variant = Some(Some(ident));
                Ok(())
            } else if meta.path.is_ident("allow_no_target_features") {
                allow_no_target_features = true;
                Ok(())
            } else if meta.path.is_ident("still_unsafe") {
                still_unsafe = Some(meta.path.clone());
                Ok(())
            } else {
                Err(meta.error(
                    "unsupported attribute argument, expected expose_raw_variant[= name], \
                     allow_no_target_features or still_unsafe",
                ))
            }
        });

        use syn::parse::Parser;
        parser.parse2(attr)?;

        Ok(Self { expose_raw_variant, allow_no_target_features, still_unsafe })
    }
}

/// Returns `true` if `bounds` contain a trait bound whose path ends in `SimdToken`.
fn bounds_mention_simd_token<'a>(
    bounds: impl IntoIterator<Item = &'a syn::TypeParamBound>,
) -> bool {
    bounds.into_iter().any(|bound| match bound {
        syn::TypeParamBound::Trait(trait_bound) => {
            trait_bound.path.segments.last().is_some_and(|segment| segment.ident == "SimdToken")
        }
        _ => false,
    })
}

/// Returns the identifier if `ty` is a bare single-segment path (e.g. `T`).
fn single_ident_type(ty: &syn::Type) -> Option<&syn::Ident> {
    let syn::Type::Path(syn::TypePath { qself: None, path }) = ty else {
        return None;
    };
    if path.leading_colon.is_some() || path.segments.len() != 1 {
        return None;
    }
    let segment = &path.segments[0];
    if !segment.arguments.is_none() {
        return None;
    }
    Some(&segment.ident)
}

/// Collects the names of all generic type parameters bounded by `SimdToken`,
/// either inline (`T: SimdToken`) or in the where clause (`where T: SimdToken`).
fn simd_token_generic_params(generics: &syn::Generics) -> Vec<syn::Ident> {
    let mut params = Vec::new();
    for param in &generics.params {
        if let syn::GenericParam::Type(type_param) = param
            && bounds_mention_simd_token(&type_param.bounds)
        {
            params.push(type_param.ident.clone());
        }
    }
    if let Some(where_clause) = &generics.where_clause {
        for predicate in &where_clause.predicates {
            let syn::WherePredicate::Type(predicate_type) = predicate else {
                continue;
            };
            let Some(ident) = single_ident_type(&predicate_type.bounded_ty) else {
                continue;
            };
            if bounds_mention_simd_token(&predicate_type.bounds) && !params.contains(ident) {
                params.push(ident.clone());
            }
        }
    }
    params
}

/// How the token parameter is declared in the user's signature.
#[derive(Debug)]
enum TokenParamKind {
    /// `token: impl SimdToken [+ ...]`
    ImplTrait,
    /// `token: T` where `T: SimdToken` (inline or in a where clause).
    Generic(syn::Ident),
}

/// The token parameter found in the function signature.
#[derive(Debug)]
struct TokenParam {
    /// Index into `sig.inputs`.
    index: usize,
    kind: TokenParamKind,
}

/// Locates the (single) token parameter in the signature.
fn find_token_param(sig: &syn::Signature) -> Result<TokenParam, syn::Error> {
    let generic_token_params = simd_token_generic_params(&sig.generics);

    let mut found: Option<TokenParam> = None;
    for (index, arg) in sig.inputs.iter().enumerate() {
        let syn::FnArg::Typed(pat_type) = arg else {
            continue;
        };
        let kind = match &*pat_type.ty {
            syn::Type::ImplTrait(impl_trait) if bounds_mention_simd_token(&impl_trait.bounds) => {
                TokenParamKind::ImplTrait
            }
            ty => match single_ident_type(ty) {
                Some(ident) if generic_token_params.contains(ident) => {
                    TokenParamKind::Generic(ident.clone())
                }
                _ => continue,
            },
        };
        if found.is_some() {
            return Err(syn::Error::new_spanned(
                pat_type,
                "#[simd_entry] found more than one token parameter; exactly one parameter of \
                 type `impl SimdToken` (or a generic `T: SimdToken`) is expected",
            ));
        }
        found = Some(TokenParam { index, kind });
    }

    found.ok_or_else(|| {
        syn::Error::new_spanned(
            sig,
            "#[simd_entry] expects a token parameter of type `impl SimdToken` \
             (or a generic `T: SimdToken`), e.g. `token: impl SimdToken`",
        )
    })
}

/// Symbol-naming attributes, which `#[simd_entry]` cannot honour.
///
/// The safe wrapper is always generic over the token, and rustc refuses to
/// export a symbol for a generic function. Moving the attribute to the inner
/// function instead would silently export a symbol under a different name, so
/// neither placement does what the user asked for.
const REJECTED_SYMBOL_ATTRS: &[&str] = &["no_mangle", "export_name", "link_section"];

/// Attributes that only make sense on the inner function.
///
/// The wrapper is always `#[inline(always)]`; forwarding a user-provided
/// `#[inline]` would conflict with that.
const INNER_ONLY_ATTRS: &[&str] = &["target_feature", "inline", "simd_entry"];

fn attr_is_any_of(attr: &syn::Attribute, names: &[&str]) -> bool {
    names.iter().any(|name| attr.path().is_ident(name))
}

/// Returns the name of the symbol-naming attribute `attr` applies, if any.
///
/// Edition 2024 requires these to be written `#[unsafe(no_mangle)]`, which syn
/// parses as the path `unsafe` with the real attribute nested in its tokens, so
/// matching on the outer path alone never fires.
fn rejected_symbol_attr(attr: &syn::Attribute) -> Option<&'static str> {
    fn match_path(path: &syn::Path) -> Option<&'static str> {
        REJECTED_SYMBOL_ATTRS.iter().copied().find(|name| path.is_ident(name))
    }

    if let Some(name) = match_path(attr.path()) {
        return Some(name);
    }
    if !attr.path().is_ident("unsafe") {
        return None;
    }
    match_path(attr.parse_args::<syn::Meta>().ok()?.path())
}

/// Returns the span of the first occurrence of `ident` in `tokens` that is not
/// a field access (`.ident`). Used to give a helpful error when the body refers
/// to the token parameter, which is not in scope in the inner function.
fn find_ident_use(
    tokens: proc_macro2::TokenStream,
    ident: &syn::Ident,
) -> Option<proc_macro2::Span> {
    let mut after_dot = false;
    for tt in tokens {
        match &tt {
            proc_macro2::TokenTree::Group(group) => {
                if let Some(span) = find_ident_use(group.stream(), ident) {
                    return Some(span);
                }
                after_dot = false;
            }
            proc_macro2::TokenTree::Ident(candidate) => {
                if !after_dot && candidate == ident {
                    return Some(candidate.span());
                }
                after_dot = false;
            }
            proc_macro2::TokenTree::Punct(punct) => after_dot = punct.as_char() == '.',
            proc_macro2::TokenTree::Literal(_) => after_dot = false,
        }
    }
    None
}

/// Removes the generic type parameter `ident` and any where-predicates that
/// bound it directly (`where T: ...`).
fn remove_generic_param(generics: &mut syn::Generics, ident: &syn::Ident) {
    generics.params = std::mem::take(&mut generics.params)
        .into_iter()
        .filter(|param| !matches!(param, syn::GenericParam::Type(t) if &t.ident == ident))
        .collect();
    if let Some(where_clause) = generics.where_clause.take() {
        let predicates: syn::punctuated::Punctuated<_, _> = where_clause
            .predicates
            .into_iter()
            .filter(|predicate| match predicate {
                syn::WherePredicate::Type(pt) => single_ident_type(&pt.bounded_ty) != Some(ident),
                _ => true,
            })
            .collect();
        if !predicates.is_empty() {
            generics.where_clause =
                Some(syn::WhereClause { where_token: where_clause.where_token, predicates });
        }
    }
}

/// Proc macro attribute that makes a `#[target_feature]` function safe to call
/// in exchange for a capability token parameter.
///
/// The annotated function must take exactly one parameter of type
/// `impl SimdToken` (or a generic `T: SimdToken`); it is an error if it does
/// not. The macro reads the `#[target_feature(enable = "...")]` attribute(s),
/// maps each feature to its corresponding witness struct, and rewrites the
/// function so that the token's bound is tightened to
/// `SimdToken + Has<Avx2> + Has<Fma> + ..` (the `Has` bounds matching the
/// declared features). Before calling the inner function, the wrapper calls
/// `Has::<Feature>::get(&token)` for every required feature to obtain the
/// zero-sized proof witnesses.
///
/// Under the hood the body is compiled as a separate, token-free
/// `#[target_feature]` function (the *inner function*), which the safe wrapper
/// calls via `unsafe`. Consequently the token parameter is **not in scope**
/// inside the body.
///
/// # Options
///
/// * `expose_raw_variant[= name]` — expose the inner function publicly, with the same visibility as
///   the wrapper. It is named `<fn>_raw` by default; `= name` overrides that. Use this to compose
///   kernels: from inside another `#[target_feature]` function that enables the same features, the
///   exposed variant is safe to call and can be inlined. From any other context it requires
///   `unsafe`. Without this option the inner function is private, `#[doc(hidden)]` and named
///   `__<fn>_inner`.
/// * `allow_no_target_features` — accept a function without any `#[target_feature]` attribute. The
///   token is then only bounded by `SimdToken`. Useful for scalar fallbacks that should share the
///   token-taking signature of their SIMD siblings (pass e.g. `ScalarToken`), and for tests.
/// * `still_unsafe` — Use for functions with further safety preconditions (e.g. raw pointer
///   arguments), which callers then still uphold with `unsafe`. It has no effect on `unsafe` blocks
///   inside the body.
///
/// Supported on free functions and on methods with a `self` receiver.
///
/// # Example
/// ```ignore
/// #[simd_entry(expose_raw_variant)]
/// #[target_feature(enable = "avx2,fma")]
/// fn process(data: &[f32; 8], token: impl SimdToken) -> [f32; 8] { /* intrinsics */ }
///
/// let token = Avx2Token::try_new().unwrap();
/// let result = process(&data, token); // safe: no `unsafe` block required
///
/// #[target_feature(enable = "avx2,fma")]
/// fn pipeline(data: &[f32; 8]) -> [f32; 8] {
///     process_raw(data) // safe here: same features are enabled
/// }
/// ```
#[cfg(proc_macro)]
#[proc_macro_attribute]
pub fn simd_entry(attr: TokenStream, item: TokenStream) -> TokenStream {
    simd_entry_impl(attr.into(), item.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn simd_entry_impl(
    attr: proc_macro2::TokenStream,
    item: proc_macro2::TokenStream,
) -> Result<proc_macro2::TokenStream, syn::Error> {
    let (attrs, vis, sig, block) = if let Ok(item_fn) = syn::parse2::<syn::ItemFn>(item.clone()) {
        (item_fn.attrs, item_fn.vis, item_fn.sig, item_fn.block)
    } else if let Ok(impl_fn) = syn::parse2::<syn::ImplItemFn>(item) {
        (impl_fn.attrs, impl_fn.vis, impl_fn.sig, Box::new(impl_fn.block))
    } else {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "#[simd_entry] expected a function or method",
        ));
    };

    let options = Options::parse(attr)?;

    if let Some(constness) = &sig.constness {
        return Err(syn::Error::new_spanned(
            constness,
            "#[simd_entry] does not support `const fn`: capability tokens are runtime proofs",
        ));
    }

    // ── `unsafe fn` requires opting in with `still_unsafe` ───────────────────
    //
    // The token proves the CPU features, which is all a `#[target_feature]`
    // function needs to be safe to call. Keeping the wrapper `unsafe` is only
    // meant for further safety preconditions, so it has to be requested
    // explicitly. This only concerns the signature: `unsafe` blocks in the body
    // are unaffected.

    match (&sig.unsafety, &options.still_unsafe) {
        (Some(unsafety), None) => {
            return Err(syn::Error::new_spanned(
                unsafety,
                "#[simd_entry] on an `unsafe fn`: If the function has further safety preconditions, \
                 use #[simd_entry(still_unsafe)] to keep it unsafe to call. Otherwise, remove \
                 `unsafe` from the signature.",
            ));
        }
        (None, Some(still_unsafe)) => {
            return Err(syn::Error::new_spanned(
                still_unsafe,
                "`still_unsafe` expects an `unsafe fn`: it keeps the function unsafe to call. \
                 It is not needed for `unsafe` blocks inside the body.",
            ));
        }
        _ => {}
    }

    // ── Collect features and split attributes ────────────────────────────────

    let features = extract_features(&attrs)?;

    if features.is_empty() && !options.allow_no_target_features {
        return Err(syn::Error::new_spanned(
            &sig,
            "#[simd_entry] expects at least one #[target_feature(enable = \"...\")] \
             attribute on the function (or inside a cfg_attr). \
             Use #[simd_entry(allow_no_target_features)] if this is intentional.",
        ));
    }

    let mut witness_idents = Vec::new();
    let mut trait_bounds = Vec::new();
    for feature in &features {
        match feature_to_witness(feature) {
            Some(witness_ident) => {
                // Leading `::` so the path resolves from the crate root even
                // inside modules that shadow `simd_tokens` (and in `simd_tokens`
                // itself via `extern crate self as simd_tokens`).
                trait_bounds.push(quote! {
                    ::simd_tokens::Has<::simd_tokens::features::#witness_ident>
                });
                witness_idents.push(witness_ident);
            }
            None => {
                return Err(syn::Error::new_spanned(
                    &sig,
                    format!(
                        "#[simd_entry] does not recognize feature \"{feature}\". \
                         Add a mapping in simd_tokens_macros/src/lib.rs for this feature.",
                    ),
                ));
            }
        }
    }

    if let Some((attr, name)) =
        attrs.iter().find_map(|attr| Some((attr, rejected_symbol_attr(attr)?)))
    {
        return Err(syn::Error::new_spanned(
            attr,
            format!(
                "#[simd_entry] does not support `#[{name}]`: the safe wrapper is generic over \
                 the token, so rustc exports no symbol for it. Put the attribute on a separate \
                 non-generic function that calls this one."
            ),
        ));
    }

    let inner_exposed = options.expose_raw_variant.is_some();

    // `#[deprecated]` belongs on the user-facing items only. Copying it to a
    // hidden inner function makes the wrapper warn about its own call; an
    // exposed raw variant is user-facing, so it keeps the attribute (and the
    // wrapper then has to silence its own call, see `allow_deprecated` below).
    let deprecated_attrs: &[&str] = &["deprecated"];
    let wrapper_attrs: Vec<_> =
        attrs.iter().filter(|attr| !attr_is_any_of(attr, INNER_ONLY_ATTRS)).collect();
    // The user's `#[target_feature]` attributes are not forwarded verbatim:
    // the inner function gets exactly the feature set the wrapper checks, so a
    // feature the macro did not see can never be enabled behind its back.
    let inner_attrs: Vec<_> = attrs
        .iter()
        .filter(|attr| !attr.path().is_ident("target_feature"))
        .filter(|attr| inner_exposed || !attr_is_any_of(attr, deprecated_attrs))
        .collect();
    let checked_features = features.iter().cloned().collect::<Vec<_>>().join(",");
    let inner_target_feature =
        (!features.is_empty()).then(|| quote! { #[target_feature(enable = #checked_features)] });
    let allow_deprecated = (inner_exposed
        && attrs.iter().any(|attr| attr_is_any_of(attr, deprecated_attrs)))
    .then(|| quote! { #[allow(deprecated)] });

    // ── Locate the token parameter ───────────────────────────────────────────

    let token_param = find_token_param(&sig)?;

    // ── The body must not refer to the token ─────────────────────────────────
    //
    // The body is compiled as the inner function, which has no token parameter.
    // Catch references early with a targeted message instead of rustc's
    // confusing "cannot find value" (the parameter *is* declared, after all).

    let token_pat = match &sig.inputs[token_param.index] {
        syn::FnArg::Typed(pat_type) => &*pat_type.pat,
        syn::FnArg::Receiver(_) => unreachable!("token parameter is a typed argument"),
    };
    if let syn::Pat::Ident(pat_ident) = token_pat
        && let Some(span) = find_ident_use(quote! { #block }, &pat_ident.ident)
    {
        return Err(syn::Error::new(
            span,
            format!(
                "the token parameter `{token}` is not in scope inside the body: \
                 #[simd_entry] compiles the body as a token-free `#[target_feature]` \
                 function. To call another #[simd_entry] function from here, expose its \
                 inner function with `#[simd_entry(expose_raw_variant)]` and call that; \
                 it is safe to call from a matching #[target_feature] context.",
                token = pat_ident.ident,
            ),
        ));
    }

    // ── Build both signatures ────────────────────────────────────────────────

    let fn_name = &sig.ident;
    let inner_name = match &options.expose_raw_variant {
        // `expose_raw_variant = name`: explicit name for the exposed variant.
        Some(Some(name)) if name == fn_name => {
            return Err(syn::Error::new_spanned(
                name,
                "expose_raw_variant = ... must differ from the function's own name",
            ));
        }
        Some(Some(name)) => name.clone(),
        // Bare `expose_raw_variant`: the exposed variant is `<fn>_raw`.
        Some(None) => format_ident!("{}_raw", fn_name),
        // Not exposed: private, `#[doc(hidden)]` inner function.
        None => format_ident!("__{}_inner", fn_name),
    };
    let has_self = sig.inputs.iter().any(|arg| matches!(arg, syn::FnArg::Receiver(_)));

    // Wrapper: original signature with the token bound widened, plain-identifier
    // parameter names (nicer rustdoc; synthesized for destructuring patterns).
    let mut wrapper_sig = sig.clone();
    let mut forward_args = Vec::new();
    let mut wrapper_token_ident: Option<syn::Ident> = None;
    for (index, arg) in wrapper_sig.inputs.iter_mut().enumerate() {
        let syn::FnArg::Typed(pat_type) = arg else {
            // `self` receiver: forwarded via method-call syntax below.
            continue;
        };
        let arg_ident = match &*pat_type.pat {
            syn::Pat::Ident(pat_ident)
                if pat_ident.by_ref.is_none() && pat_ident.subpat.is_none() =>
            {
                pat_ident.ident.clone()
            }
            _ => format_ident!("__arg{}", index),
        };
        *pat_type.pat = syn::parse_quote! { #arg_ident };
        // Parameter attributes (e.g. lint attributes) belong with the body.
        pat_type.attrs.clear();

        if index == token_param.index {
            // The token may be unused when `allow_no_target_features` is set.
            pat_type.attrs.push(syn::parse_quote! { #[allow(unused_variables)] });
            wrapper_token_ident = Some(arg_ident);
            if let TokenParamKind::ImplTrait = token_param.kind {
                let syn::Type::ImplTrait(impl_trait) = &mut *pat_type.ty else {
                    unreachable!("token parameter was identified as `impl SimdToken`");
                };
                for bound in &trait_bounds {
                    impl_trait.bounds.push(syn::parse_quote! { #bound });
                }
            }
        } else {
            forward_args.push(arg_ident);
        }
    }
    let wrapper_token_ident = wrapper_token_ident.expect("token parameter index was located");

    if let TokenParamKind::Generic(ident) = &token_param.kind
        && !trait_bounds.is_empty()
    {
        let inline = wrapper_sig
            .generics
            .type_params()
            .any(|type_param| type_param.ident == *ident && !type_param.bounds.is_empty());
        if inline {
            let type_param = wrapper_sig
                .generics
                .type_params_mut()
                .find(|type_param| type_param.ident == *ident)
                .expect("the inline token type parameter was just located");
            for bound in &trait_bounds {
                type_param.bounds.push(syn::parse_quote! { #bound });
            }
        } else {
            wrapper_sig
                .generics
                .make_where_clause()
                .predicates
                .push(syn::parse_quote! { #ident: #(#trait_bounds)+* });
        }
    }

    // Inner function: original signature minus the token parameter (and, for the
    // generic form, minus the token's type parameter).
    let mut inner_sig = sig.clone();
    inner_sig.ident = inner_name.clone();
    inner_sig.inputs = std::mem::take(&mut inner_sig.inputs)
        .into_iter()
        .enumerate()
        .filter(|(index, _)| *index != token_param.index)
        .map(|(_, arg)| arg)
        .collect();
    if let TokenParamKind::Generic(ident) = &token_param.kind {
        remove_generic_param(&mut inner_sig.generics, ident);
    }

    // Turbofish for forwarding explicit generics. Lifetimes are always inferred,
    // and so are any argument-position `impl Trait` parameters: naming the
    // explicit generics of a function that also has `impl Trait` parameters has
    // been legal since Rust 1.63 (`explicit_generic_args_with_impl_trait`).
    let turbofish_args: Vec<&syn::Ident> = inner_sig
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            syn::GenericParam::Type(type_param) => Some(&type_param.ident),
            syn::GenericParam::Const(const_param) => Some(&const_param.ident),
            syn::GenericParam::Lifetime(_) => None,
        })
        .collect();
    let turbofish = (!turbofish_args.is_empty()).then(|| quote! { ::<#(#turbofish_args),*> });

    let call = if has_self {
        quote! { self.#inner_name #turbofish (#(#forward_args),*) }
    } else {
        quote! { #inner_name #turbofish (#(#forward_args),*) }
    };

    // Call `Has::<Feature>::get` on every required feature before entering
    // `unsafe`. Because `<Feature>` witness values can only be constructed
    // inside `simd_tokens` when the CPU feature is supported, all `.get()`
    // calls returning normally proves all enabled target features are
    // available.
    let witness_checks = (!witness_idents.is_empty()).then(|| {
        quote! {
            let _ = (#(::simd_tokens::Has::<::simd_tokens::features::#witness_idents>::get(&#wrapper_token_ident),)*);
        }
    });

    // Without target features the inner call is not actually unsafe.
    let allow_unused_unsafe = features.is_empty().then(|| quote! { #[allow(unused_unsafe)] });

    // ── Assemble ─────────────────────────────────────────────────────────────

    let inner_fn = if inner_exposed {
        let link_target = if has_self { format!("Self::{fn_name}") } else { fn_name.to_string() };
        let inner_doc = if features.is_empty() {
            format!(
                "Raw variant of [`{link_target}`]: the same function without the token parameter."
            )
        } else {
            format!(
                "Raw variant of [`{link_target}`]: the same function without the token parameter.\n\n\
                 This is the underlying `#[target_feature(enable = \"{features}\")]` function. \
                 Calling it is safe from a context where these features are already enabled \
                 (e.g. another `#[target_feature]` function) and requires `unsafe` otherwise.",
                features = features.iter().cloned().collect::<Vec<_>>().join(","),
            )
        };
        quote! {
            #[doc = #inner_doc]
            #[doc = ""]
            #(#inner_attrs)*
            #inner_target_feature
            #vis #inner_sig #block
        }
    } else {
        // Not requested: keep it private and out of the docs. It still needs to
        // be a sibling (not a nested fn) so that methods can refer to `Self`.
        quote! {
            #[doc(hidden)]
            #(#inner_attrs)*
            #inner_target_feature
            #inner_sig #block
        }
    };

    Ok(quote! {
        #inner_fn

        #(#wrapper_attrs)*
        #[inline(always)]
        #allow_unused_unsafe
        #allow_deprecated
        #vis #wrapper_sig {
            #witness_checks
            // SAFETY: every required `Has::<Feature>::get` call above returned
            // its `<Feature>` proof witness, guaranteeing the CPU features are present.
            unsafe { #call }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use syn::Attribute;

    #[gtest]
    fn test_extract_features_empty() {
        let attrs: Vec<Attribute> = vec![];
        let features = extract_features(&attrs).unwrap();
        expect_true!(features.is_empty());
    }

    #[gtest]
    fn test_extract_features_other_attrs() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote! { #[inline] },
            syn::parse_quote! { #[cfg(target_arch = "x86_64")] },
        ];
        let features = extract_features(&attrs).unwrap();
        expect_true!(features.is_empty());
    }

    #[gtest]
    fn test_extract_features_single() {
        let attrs: Vec<Attribute> = vec![syn::parse_quote! { #[target_feature(enable = "avx2")] }];
        let features = extract_features(&attrs).unwrap();
        let expected =
            ["avx2"].iter().map(|s| s.to_string()).collect::<std::collections::BTreeSet<_>>();
        expect_eq!(features, expected);
    }

    #[gtest]
    fn test_extract_features_multiple_comma_separated() {
        let attrs: Vec<Attribute> =
            vec![syn::parse_quote! { #[target_feature(enable = "avx2,fma,sse4.1")] }];
        let features = extract_features(&attrs).unwrap();
        let expected = ["avx2", "fma", "sse4.1"]
            .iter()
            .map(|s| s.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        expect_eq!(features, expected);
    }

    #[gtest]
    fn test_extract_features_multiple_attributes() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote! { #[target_feature(enable = "avx2")] },
            syn::parse_quote! { #[inline] },
            syn::parse_quote! { #[target_feature(enable = "fma,sse2")] },
        ];
        let features = extract_features(&attrs).unwrap();
        let expected = ["avx2", "fma", "sse2"]
            .iter()
            .map(|s| s.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        expect_eq!(features, expected);
    }

    #[gtest]
    fn test_extract_features_malformed_rejected() {
        for attr in [
            quote! { #[target_feature(disable = "avx2")] },
            quote! { #[target_feature(enable = 123)] },
            quote! { #[target_feature = "enable = avx2"] },
            quote! { #[target_feature] },
        ] {
            let attrs: Vec<Attribute> = vec![syn::parse_quote! { #attr }];
            expect_true!(extract_features(&attrs).is_err(), "{attr}");
        }
    }

    // rustc accepts these forms, so they must not be skipped.
    #[gtest]
    fn test_extract_features_multiple_enable_items_and_trailing_comma() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote! { #[target_feature(enable = "sse2")] },
            syn::parse_quote! { #[target_feature(enable = "avx2", enable = "avx512f")] },
            syn::parse_quote! { #[target_feature(enable = "fma",)] },
        ];
        let features = extract_features(&attrs).unwrap();
        let expected = ["avx2", "avx512f", "fma", "sse2"]
            .iter()
            .map(|s| s.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        expect_eq!(features, expected);
    }

    #[gtest]
    fn test_simd_entry_impl_reemits_checked_target_features_only() {
        let item = quote! {
            #[target_feature(enable = "sse2")]
            #[target_feature(enable = "avx2", enable = "avx512f",)]
            fn my_func(token: impl SimdToken) {}
        };
        let result = simd_entry_impl(quote! {}, item).unwrap().to_string();
        expect_that!(
            result,
            contains_substring("# [target_feature (enable = \"avx2,avx512f,sse2\")]")
        );
        expect_that!(result, not(contains_substring("enable = \"sse2\"")));
        expect_that!(result, contains_substring("Has < :: simd_tokens :: features :: Avx512f >"));
    }

    #[gtest]
    fn test_find_token_param_impl_trait() {
        let sig: syn::Signature =
            syn::parse_quote! { fn f(x: i32, token: impl SimdToken, y: u8) -> i32 };
        let token = find_token_param(&sig).unwrap();
        expect_eq!(token.index, 1);
        expect_true!(matches!(token.kind, TokenParamKind::ImplTrait));
    }

    #[gtest]
    fn test_find_token_param_impl_trait_qualified_with_extra_bounds() {
        let sig: syn::Signature =
            syn::parse_quote! { fn f(token: impl simd_tokens::SimdToken + Copy) };
        let token = find_token_param(&sig).unwrap();
        expect_eq!(token.index, 0);
        expect_true!(matches!(token.kind, TokenParamKind::ImplTrait));
    }

    #[gtest]
    fn test_find_token_param_generic_inline_bound() {
        let sig: syn::Signature = syn::parse_quote! { fn f<T: SimdToken>(x: i32, token: T) };
        let token = find_token_param(&sig).unwrap();
        expect_eq!(token.index, 1);
        expect_true!(matches!(&token.kind, TokenParamKind::Generic(ident) if ident == "T"));
    }

    #[gtest]
    fn test_find_token_param_generic_where_bound() {
        let sig: syn::Signature =
            syn::parse_quote! { fn f<Tok>(token: Tok, x: i32) where Tok: SimdToken };
        let token = find_token_param(&sig).unwrap();
        expect_eq!(token.index, 0);
        expect_true!(matches!(&token.kind, TokenParamKind::Generic(ident) if ident == "Tok"));
    }

    #[gtest]
    fn test_find_token_param_missing() {
        let sig: syn::Signature = syn::parse_quote! { fn f(x: i32) -> i32 };
        let err = find_token_param(&sig).unwrap_err();
        expect_that!(err.to_string(), contains_substring("expects a token parameter"));
    }

    #[gtest]
    fn test_find_token_param_multiple() {
        let sig: syn::Signature = syn::parse_quote! { fn f(a: impl SimdToken, b: impl SimdToken) };
        let err = find_token_param(&sig).unwrap_err();
        expect_that!(err.to_string(), contains_substring("more than one token parameter"));
    }

    #[gtest]
    fn test_simd_entry_impl_free_fn() {
        let item = quote! {
            #[target_feature(enable = "avx2,fma")]
            #[must_use]
            pub fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let result = simd_entry_impl(quote! { expose_raw_variant = my_func_raw }, item).unwrap();
        let result_str = result.to_string();

        // The wrapper keeps the original name and gains the feature bounds + `.get()` calls.
        expect_that!(
            result_str,
            contains_substring(
                "pub fn my_func (x : i32 , # [allow (unused_variables)] token : impl SimdToken + \
                 :: simd_tokens :: Has < :: simd_tokens :: features :: Avx2 > + \
                 :: simd_tokens :: Has < :: simd_tokens :: features :: Fma >) -> i32"
            )
        );
        expect_that!(
            result_str,
            contains_substring(
                ":: simd_tokens :: Has :: < :: simd_tokens :: features :: Avx2 > :: get (& token)"
            )
        );
        expect_that!(
            result_str,
            contains_substring(
                ":: simd_tokens :: Has :: < :: simd_tokens :: features :: Fma > :: get (& token)"
            )
        );
        // The inner function keeps the target_feature, drops the token, same visibility.
        expect_that!(result_str, contains_substring("# [target_feature (enable = \"avx2,fma\")]"));
        expect_that!(result_str, contains_substring("pub fn my_func_raw (x : i32) -> i32"));
        expect_that!(result_str, contains_substring("unsafe { my_func_raw (x) }"));
        // `must_use` applies to both public functions.
        expect_eq!(result_str.matches("# [must_use]").count(), 2);
        // Exposed raw variants are documented, not hidden.
        expect_that!(result_str, contains_substring("Raw variant of [`my_func`]"));
        expect_that!(result_str, not(contains_substring("doc (hidden)")));
    }

    #[gtest]
    fn test_simd_entry_impl_inner_hidden_by_default() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            pub fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let result = simd_entry_impl(quote! {}, item).unwrap();
        let result_str = result.to_string();

        // Without `expose_raw_variant` the inner function is private and hidden
        // from docs.
        expect_that!(result_str, contains_substring("# [doc (hidden)]"));
        expect_that!(result_str, contains_substring("fn __my_func_inner (x : i32) -> i32"));
        expect_that!(result_str, not(contains_substring("pub fn __my_func_inner")));
        expect_that!(result_str, contains_substring("unsafe { __my_func_inner (x) }"));
        // The wrapper itself is still public.
        expect_that!(result_str, contains_substring("pub fn my_func (x : i32"));
    }

    #[gtest]
    fn test_simd_entry_impl_expose_raw_variant_defaults_to_fn_raw() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            pub fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        // The bare flag exposes the inner function as `<fn>_raw`.
        let result = simd_entry_impl(quote! { expose_raw_variant }, item).unwrap();
        let result_str = result.to_string();

        expect_that!(result_str, contains_substring("pub fn my_func_raw (x : i32) -> i32"));
        expect_that!(result_str, contains_substring("unsafe { my_func_raw (x) }"));
        expect_that!(result_str, not(contains_substring("doc (hidden)")));
        expect_that!(result_str, not(contains_substring("__my_func_inner")));
    }

    #[gtest]
    fn test_simd_entry_impl_raw_variant_name_must_differ() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let err = simd_entry_impl(quote! { expose_raw_variant = my_func }, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("must differ"));
    }

    #[gtest]
    fn test_simd_entry_impl_method() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            pub(crate) fn process(&self, v: f32, token: impl SimdToken) -> f32 {
                self.offset + v
            }
        };
        let result = simd_entry_impl(quote! { expose_raw_variant = process_raw }, item).unwrap();
        let result_str = result.to_string();

        expect_that!(
            result_str,
            contains_substring("pub (crate) fn process_raw (& self , v : f32) -> f32")
        );
        expect_that!(result_str, contains_substring("unsafe { self . process_raw (v) }"));
        expect_that!(
            result_str,
            contains_substring(
                "pub (crate) fn process (& self , v : f32 , # [allow (unused_variables)] token : \
                 impl SimdToken + :: simd_tokens :: Has < :: simd_tokens :: features :: Avx2 >) -> f32"
            )
        );
        expect_that!(result_str, contains_substring("[`Self::process`]"));
    }

    #[gtest]
    fn test_simd_entry_impl_generic_token_param_is_removed() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn f<T, U: Copy>(x: U, token: T) -> U where T: SimdToken, U: Default {
                x
            }
        };
        let result = simd_entry_impl(quote! { expose_raw_variant = f_raw }, item).unwrap();
        let result_str = result.to_string();

        // Wrapper: token generic gains the feature bound.
        expect_that!(
            result_str,
            contains_substring("T : :: simd_tokens :: Has < :: simd_tokens :: features :: Avx2 >")
        );
        // Inner function: `T` and its where-predicate are gone, `U`'s stays.
        expect_that!(
            result_str,
            contains_substring("fn f_raw < U : Copy > (x : U) -> U where U : Default")
        );
        expect_that!(result_str, contains_substring("unsafe { f_raw :: < U > (x) }"));
    }

    #[gtest]
    fn test_simd_entry_impl_destructured_param_gets_synthetic_name() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn f((a, b): (f32, f32), token: impl SimdToken) -> f32 {
                a + b
            }
        };
        let result = simd_entry_impl(quote! { expose_raw_variant = f_raw }, item).unwrap();
        let result_str = result.to_string();

        expect_that!(result_str, contains_substring("fn f (__arg0 : (f32 , f32)"));
        expect_that!(result_str, contains_substring("unsafe { f_raw (__arg0) }"));
        // The body keeps the destructuring pattern.
        expect_that!(result_str, contains_substring("fn f_raw ((a , b) : (f32 , f32)) -> f32"));
    }

    #[gtest]
    fn test_simd_entry_impl_explicit_generics_with_impl_trait_args() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn f<T: Default, const N: usize>(x: impl Into<f32>, token: impl SimdToken) -> T {
                T::default()
            }
        };
        let result = simd_entry_impl(quote! { expose_raw_variant = f_raw }, item).unwrap();
        let result_str = result.to_string();

        // The raw variant keeps `impl Trait` arguments verbatim: no synthesized
        // generic parameters leak into its public signature.
        expect_that!(
            result_str,
            contains_substring(
                "fn f_raw < T : Default , const N : usize > (x : impl Into < f32 >) -> T"
            )
        );
        // Only the explicit generics are forwarded; `impl Trait` is inferred.
        expect_that!(result_str, contains_substring("unsafe { f_raw :: < T , N > (x) }"));
    }

    #[gtest]
    fn test_simd_entry_impl_unsafe_preserved() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            unsafe fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let result =
            simd_entry_impl(quote! { expose_raw_variant = my_func_raw, still_unsafe }, item)
                .unwrap();
        let result_str = result.to_string();

        expect_that!(result_str, contains_substring("unsafe fn my_func_raw"));
        expect_that!(result_str, contains_substring("unsafe fn my_func ("));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_unsafe_fn_without_still_unsafe() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            unsafe fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let err = simd_entry_impl(quote! {}, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("#[simd_entry(still_unsafe)]"));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_still_unsafe_on_safe_fn() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let err = simd_entry_impl(quote! { still_unsafe }, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("`still_unsafe` expects an `unsafe fn`"));
    }

    #[gtest]
    fn test_simd_entry_impl_allows_unsafe_block_without_still_unsafe() {
        // `still_unsafe` is only about the function's own `unsafe`: a safe
        // function may still contain `unsafe` blocks.
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(p: *const i32, token: impl SimdToken) -> i32 {
                unsafe { *p }
            }
        };
        let result = simd_entry_impl(quote! {}, item).unwrap().to_string();
        expect_that!(result, contains_substring("unsafe { * p }"));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_token_use_in_body() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(x: i32, token: impl SimdToken) -> i32 {
                other(x, token)
            }
        };
        let err = simd_entry_impl(quote! {}, item).unwrap_err();
        expect_that!(
            err.to_string(),
            contains_substring("`token` is not in scope inside the body")
        );
        expect_that!(err.to_string(), contains_substring("expose_raw_variant"));
    }

    #[gtest]
    fn test_simd_entry_impl_allows_field_named_like_token() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(&self, token: impl SimdToken) -> i32 {
                self.token
            }
        };
        expect_true!(simd_entry_impl(quote! {}, item).is_ok());
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_unknown_option() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let err = simd_entry_impl(quote! { entry_name = foo }, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("unsupported attribute argument"));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_expose_raw_variant_string() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let err = simd_entry_impl(quote! { expose_raw_variant = "my_func_raw" }, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("expected expose_raw_variant = name"));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_symbol_attrs() {
        // Both the edition 2024 spelling and the bare one, which syn reports
        // under different paths.
        for attr in [quote! { #[unsafe(no_mangle)] }, quote! { #[no_mangle] }] {
            let item = quote! {
                #attr
                #[target_feature(enable = "avx2")]
                fn my_func(token: impl SimdToken) {}
            };
            let err = simd_entry_impl(quote! {}, item).unwrap_err();
            expect_that!(err.to_string(), contains_substring("does not support `#[no_mangle]`"));
        }
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_export_name() {
        let item = quote! {
            #[unsafe(export_name = "my_symbol")]
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let err = simd_entry_impl(quote! {}, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("does not support `#[export_name]`"));
    }

    #[gtest]
    fn test_simd_entry_impl_deprecated_not_copied_to_hidden_inner() {
        let item = quote! {
            #[deprecated = "use something else"]
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let result = simd_entry_impl(quote! {}, item).unwrap().to_string();

        // Exactly one `#[deprecated]`, on the wrapper: a second one on the
        // hidden inner function would make the wrapper warn about its own call.
        expect_eq!(result.matches("deprecated").count(), 1);
        expect_that!(result, not(contains_substring("allow (deprecated)")));
    }

    #[gtest]
    fn test_simd_entry_impl_deprecated_forwarded_to_exposed_raw_variant() {
        let item = quote! {
            #[deprecated = "use something else"]
            #[target_feature(enable = "avx2")]
            fn my_func(token: impl SimdToken) {}
        };
        let result = simd_entry_impl(quote! { expose_raw_variant }, item).unwrap().to_string();

        // The exposed raw variant is user-facing, so it is deprecated too, and
        // the wrapper has to silence its own call into it.
        expect_that!(result, contains_substring("allow (deprecated)"));
    }

    #[gtest]
    fn test_simd_entry_impl_rejects_const_fn() {
        let item = quote! {
            #[target_feature(enable = "avx2")]
            const fn my_func(x: i32, token: impl SimdToken) -> i32 {
                x
            }
        };
        let err = simd_entry_impl(quote! {}, item).unwrap_err();
        expect_that!(err.to_string(), contains_substring("does not support `const fn`"));
    }

    #[gtest]
    fn test_derive_tuple_struct_emits_has_impls() {
        let input = quote! {
            pub struct FancyNeon(Neon, Aes);
        };
        let out = derive_simd_token_impl(input).unwrap().to_string();
        expect_that!(out, contains_substring("impl :: simd_tokens :: Has < Neon > for FancyNeon"));
        expect_that!(out, contains_substring("impl :: simd_tokens :: Has < Aes > for FancyNeon"));
        expect_that!(out, contains_substring("impl :: core :: fmt :: Debug for FancyNeon"));
        expect_that!(out, contains_substring("const { & Self ("));
    }

    #[gtest]
    fn test_implied_feature_tables_are_closed_and_known() {
        for table in [X86_FEATURES, AARCH64_FEATURES] {
            for (feature, _, implied) in table {
                let explicit = std::collections::BTreeSet::from([*feature]);
                let direct = implied_features(table, &explicit);
                for implied_feature in *implied {
                    expect_true!(table.iter().any(|(f, ..)| f == implied_feature));
                    // Transitive: implications of implications are listed too.
                    for (.., nested) in table.iter().filter(|(f, ..)| f == implied_feature) {
                        expect_true!(nested.iter().all(|f| direct.contains(f)), "{feature}");
                    }
                }
            }
        }
    }

    #[gtest]
    fn test_shared_features_have_same_witness_name() {
        for (feature, witness, _) in X86_FEATURES {
            for (_, other, _) in AARCH64_FEATURES.iter().filter(|(f, ..)| f == feature) {
                expect_eq!(witness, other);
            }
        }
    }

    #[gtest]
    fn test_derive_implied_features_follow_token_architecture() {
        // `aes` exists on both architectures, but `Neon` pins this to AArch64.
        let out = derive_simd_token_impl(quote! { struct Tok(Neon, Aes); }).unwrap().to_string();
        expect_that!(out, not(contains_substring(":: x86 ::")));
        let out = derive_simd_token_impl(quote! { struct Tok(x86::Aes); }).unwrap().to_string();
        expect_that!(out, contains_substring(":: simd_tokens :: x86 :: Sse2"));
        let out = derive_simd_token_impl(quote! { struct Tok(aarch64::Aes); }).unwrap().to_string();
        expect_that!(out, contains_substring(":: simd_tokens :: aarch64 :: Neon"));
        // An unqualified `Aes` on its own is ambiguous, so nothing is implied.
        let out = derive_simd_token_impl(quote! { struct Tok(Aes); }).unwrap().to_string();
        expect_that!(out, not(contains_substring("Implies")));
    }

    #[gtest]
    fn test_derive_emits_implied_features_once() {
        let input = quote! { struct Tok(Avx2, Sse2); };
        let out = derive_simd_token_impl(input).unwrap().to_string();
        expect_that!(out, contains_substring("Has < :: simd_tokens :: x86 :: Sse41 > for Tok"));
        // `Sse2` is listed as a field, so it must not get a second impl.
        expect_that!(out, not(contains_substring("Has < :: simd_tokens :: x86 :: Sse2 > for Tok")));
    }

    #[gtest]
    fn test_derive_qualified_single_aes() {
        let input = quote! {
            struct X86AesOnly(x86::Aes);
        };
        let out = derive_simd_token_impl(input).unwrap().to_string();
        expect_that!(
            out,
            contains_substring("impl :: simd_tokens :: Has < x86 :: Aes > for X86AesOnly")
        );
        expect_that!(out, contains_substring("const { & Self ("));
    }

    #[gtest]
    fn test_derive_rejects_empty_tuple_struct() {
        let input = quote! {
            struct Empty();
        };
        let err = derive_simd_token_impl(input).unwrap_err();
        expect_that!(
            err.to_string(),
            contains_substring("requires at least one feature witness field")
        );
    }

    #[gtest]
    fn test_derive_rejects_generics() {
        let input = quote! {
            struct GenericToken<T>(T);
        };
        let err = derive_simd_token_impl(input).unwrap_err();
        expect_that!(err.to_string(), contains_substring("does not support generic parameters"));
    }

    #[gtest]
    fn test_derive_rejects_duplicate_feature_witness() {
        for input in [
            quote! { struct DupToken(Sse, Sse2, Sse); },
            quote! { struct DupToken(Avx2, x86::Avx2); },
            // Keyed by target feature, so mixing architectures is rejected too
            // (such a token could never be constructed anyway).
            quote! { struct DupToken(x86::Aes, aarch64::Aes); },
        ] {
            let err = derive_simd_token_impl(input).unwrap_err();
            expect_that!(err.to_string(), contains_substring("duplicate feature witness"));
        }
    }

    #[gtest]
    fn test_derive_rejects_generic_args_on_field_type() {
        let input = quote! {
            struct BadToken(Avx2<u32>);
        };
        let err = derive_simd_token_impl(input).unwrap_err();
        expect_that!(err.to_string(), contains_substring("without generic arguments"));
    }

    #[gtest]
    fn test_derive_rejects_non_tuple_struct() {
        for input in [
            quote! { struct UnitToken; },
            quote! { struct NamedToken { avx2: Avx2 } },
            quote! { enum NotAStruct { A } },
        ] {
            let err = derive_simd_token_impl(input).unwrap_err();
            expect_that!(err.to_string(), contains_substring("requires a tuple struct"));
        }
    }

    #[gtest]
    fn test_derive_rejects_unknown_field_type() {
        let input = quote! {
            struct BadToken(u32);
        };
        let err = derive_simd_token_impl(input).unwrap_err();
        expect_that!(
            err.to_string(),
            contains_substring("does not recognize feature witness type `u32`")
        );
    }

    #[gtest]
    fn test_derive_rejects_non_path_field_type() {
        let input = quote! {
            struct BadToken(&'static Avx2);
        };
        let err = derive_simd_token_impl(input).unwrap_err();
        expect_that!(err.to_string(), contains_substring("expected a feature witness type"));
    }
}
