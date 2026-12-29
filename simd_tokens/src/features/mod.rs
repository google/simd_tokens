// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Feature witness structs and the [`Has`] capability trait for SIMD features.
//!
//! Each CPU feature in [`x86`] and [`aarch64`] is represented by a zero-sized
//! witness struct (such as [`x86::Avx2`] or [`aarch64::Neon`]) with a private
//! field, so it can only be constructed inside `simd_tokens` once compile-time
//! or runtime feature detection has confirmed CPU support.
//!
//! Composite [`SimdToken`](crate::SimdToken)s implement [`Has<T>`] for each
//! feature witness `T` they contain. [`#[simd_entry]`](crate::simd_entry) bounds
//! the token parameter by the required `Has<Feature>` traits and calls
//! [`Has::get`] on every required feature before entering the underlying
//! `#[target_feature]` function. See [`Has`] for why this is sound.

/// Capability trait implemented by [`SimdToken`](crate::SimdToken)s that prove
/// the CPU feature witnessed by `T`.
///
/// # Soundness
///
/// `Has<T>` is a safe trait: a generic bound `Tok: Has<x86::Avx2>` by itself
/// does **not** guarantee that the CPU supports AVX2, because safe code can
/// implement `Has<x86::Avx2>` by panicking or diverging in [`Has::get`].
///
/// Soundness comes from **calling `Has::<T>::get(&token)` and obtaining the
/// witness value `T`** before entering a `#[target_feature]` function, as
/// [`#[simd_entry]`](crate::simd_entry) does automatically. Because `T` can
/// only be constructed inside `simd_tokens` after compile-time or runtime
/// feature detection confirms support, `get` returning normally proves the
/// feature is present.
pub trait Has<T: FeatureWitness> {
    /// Returns the zero-sized witness proving this CPU feature is available.
    fn get(&self) -> T;
}

/// Sealed marker trait implemented exclusively by the CPU feature witness
/// structs in [`x86`] and [`aarch64`]. Not public API.
///
/// [`Has<T>`] requires `T: FeatureWitness`. `#[derive(SimdToken)]` implements
/// `Has<Field>` for every field, so a token whose fields use a local type that
/// shadows a witness name fails to compile.
#[doc(hidden)]
pub trait FeatureWitness: sealed::Sealed {}

/// Implemented by feature witnesses whose CPU feature implies the one witnessed
/// by `T`, as in `Avx2: Implies<Sse41>`. Not public API; used by
/// `#[derive(SimdToken)]`.
#[doc(hidden)]
pub trait Implies<T: FeatureWitness>: FeatureWitness {
    fn implied(self) -> T;
}

mod sealed {
    pub trait Sealed {}
}

macro_rules! __define_features {
    (
        module = $module:ident,
        arch_cfg = $arch_cfg:meta,
        detect_macro = $detect_macro:ident,
        features = [
            $(
                $(#[doc = $doc:expr])*
                $token_name:ident = $feature_str:tt $(implies [$($implied:ident),* $(,)?])?,
            )*
        ]
    ) => {
        $(
            $(#[doc = $doc])*
            ///
            /// # Safety Invariant
            ///
            /// A value of this type may exist at runtime only if the current
            /// machine supports the corresponding CPU target feature and every
            /// feature that it implies. Outside
            /// `simd_tokens`, values can only be obtained via [`Self::try_new`]
            /// or extracted from a composite [`SimdToken`](crate::SimdToken) via
            /// [`Has::get`](crate::Has::get).
            #[derive(Copy, Clone, PartialEq, Eq, Hash)]
            pub struct $token_name(());

            impl ::core::fmt::Debug for $token_name {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.write_str(::core::stringify!($token_name))
                }
            }

            impl $crate::features::sealed::Sealed for $token_name {}

            impl $crate::features::FeatureWitness for $token_name {}

            impl $token_name {
                /// Internal constructor for `#[derive(SimdToken)]`. Do not call directly.
                ///
                /// # Safety
                ///
                /// The corresponding CPU target feature, and every feature that it implies,
                /// must be available on the current machine.
                #[doc(hidden)]
                #[allow(unsafe_code)]
                #[inline(always)]
                pub const unsafe fn new_unchecked() -> Self {
                    Self(())
                }

                /// Checks whether this CPU feature is available on the current CPU, along
                /// with the features that it implies.
                ///
                /// Unlike [`SimdToken::try_new`](crate::SimdToken::try_new), this check is not
                /// cached per token; compose feature witnesses into a `#[derive(SimdToken)]`
                /// struct to cache runtime detection.
                #[inline(always)]
                pub fn try_new() -> ::core::option::Option<Self> {
                    (Self::detected() $($(&& $implied::detected())*)?).then_some(Self(()))
                }

                /// Checks for this feature alone, without the ones that it implies.
                #[inline(always)]
                fn detected() -> bool {
                    #[cfg(all($arch_cfg, target_feature = $feature_str))]
                    {
                        true
                    }
                    #[cfg(all($arch_cfg, not(target_feature = $feature_str)))]
                    {
                        #[cfg(feature = "std")]
                        {
                            ::std::arch::$detect_macro!($feature_str)
                        }
                        #[cfg(not(feature = "std"))]
                        {
                            false
                        }
                    }
                    #[cfg(not($arch_cfg))]
                    {
                        false
                    }
                }
            }

            $($(
                impl $crate::features::Implies<$implied> for $token_name {
                    #[inline(always)]
                    fn implied(self) -> $implied {
                        // Upholds the safety invariant of `$implied`: `self` proves
                        // this feature and every feature that it implies, because
                        // `try_new` detects all of them.
                        $implied(())
                    }
                }
            )*)?
        )*

        // The safety invariant covers *every* implied feature, so a witness must
        // also list what its implied features imply.
        const _: () = {
            enum Index { $($token_name),* }
            const IMPLIED: &[u128] = &[$(0 $($(| (1 << (Index::$implied as u32)))*)?),*];
            let _ = [$(Index::$token_name),*];
            let mut feature = 0;
            while feature < IMPLIED.len() {
                let mut other = 0;
                while other < IMPLIED.len() {
                    assert!(
                        (IMPLIED[feature] >> other) & 1 == 0
                            || IMPLIED[other] & !IMPLIED[feature] == 0,
                        "`implies` lists must be transitive"
                    );
                    other += 1;
                }
                feature += 1;
            }
        };

        // `simd_tokens_macros` has its own copy of the implied features. Deriving a
        // token for every witness checks that the two copies agree.
        #[cfg(test)]
        mod tests {
            use googletest::prelude::*;

            fn assert_has<Token: $crate::Has<T>, T: $crate::features::FeatureWitness>() {}

            #[gtest]
            fn test_derive_proves_exactly_the_implied_features() {
                $({
                    // Does not compile if the macro lists a feature that is missing here.
                    #[derive(Copy, Clone, $crate::SimdToken)]
                    struct Token($crate::features::$module::$token_name);

                    // Does not compile if a feature listed here is missing in the macro.
                    $($(assert_has::<Token, $crate::features::$module::$implied>();)*)?

                    expect_eq!(
                        Token::try_new().is_some(),
                        $crate::features::$module::$token_name::try_new().is_some()
                    );
                })*
            }
        }
    };
}

pub(crate) use __define_features;

pub mod aarch64;
#[cfg(target_arch = "aarch64")]
#[doc(hidden)]
pub use aarch64::*;

pub mod x86;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[doc(hidden)]
pub use x86::*;
