// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Integration tests for the `#[simd_entry]` and `#[derive(SimdToken)]` macros.
#![allow(clippy::undocumented_unsafe_blocks)]

use googletest::prelude::*;
use simd_tokens::{simd_entry, ScalarToken, SimdToken};

// ---------------------------------------------------------------------------
// FeatureToken: A token implementing two features for testing bounds.
// ---------------------------------------------------------------------------
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[derive(Copy, Clone, SimdToken)]
struct FeatureToken(simd_tokens::x86::Sse, simd_tokens::x86::Sse2);
#[cfg(target_arch = "aarch64")]
#[derive(Copy, Clone, SimdToken)]
struct FeatureToken(simd_tokens::aarch64::Neon, simd_tokens::aarch64::Aes);

// ---------------------------------------------------------------------------
// Tests verifying feature trait bounds mapping
// ---------------------------------------------------------------------------

#[simd_entry(expose_raw_variant)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn feature_gated(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_feature_gated() {
    let token = FeatureToken::try_new().unwrap();
    let result = feature_gated(1.0, 2.0, token);
    expect_eq!(result, 3.0);
}

#[simd_entry(expose_raw_variant = multi_feature_gated_kernel)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse,sse2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon,aes"))]
fn multi_feature_gated(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_multi_feature_gated() {
    let token = FeatureToken::try_new().unwrap();
    let result = multi_feature_gated(1.0, 2.0, token);
    expect_eq!(result, 3.0);
}

// rustc accepts several `enable` items in one `#[target_feature]` attribute, as
// well as a trailing comma. `#[simd_entry]` requires (and enables) all of them.
#[simd_entry]
#[cfg_attr(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature(enable = "sse", enable = "sse2",)
)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon", enable = "aes",))]
fn multiple_enable_items(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_multiple_enable_items() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(multiple_enable_items(1.0, 2.0, token), 3.0);
}

// Wildcard pattern (`_: impl SimdToken`) still receives witness extraction.
#[simd_entry]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn wildcard_token_param(a: f32, _: impl SimdToken) -> f32 {
    a * 2.0
}

#[gtest]
fn test_wildcard_token_param() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(wildcard_token_param(3.0, token), 6.0);
}

// Token as a named generic parameter (inline bound).
#[simd_entry(expose_raw_variant)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn generic_token_inline<T: SimdToken>(a: f32, b: f32, token: T) -> f32 {
    a + b
}

#[gtest]
fn test_generic_token_inline() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(generic_token_inline(1.0, 2.0, token), 3.0);
}

// Token as a named generic parameter (where-clause bound), not in last position.
#[simd_entry(expose_raw_variant)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn generic_token_where<Tok>(token: Tok, a: f32, b: f32) -> f32
where
    Tok: SimdToken,
{
    a + b
}

#[gtest]
fn test_generic_token_where() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(generic_token_where(token, 1.0, 2.0), 3.0);
}

// Calling another entry from inside the body: use its exposed raw variant,
// which is safe here because this function enables the same features.
#[simd_entry]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn calls_other_entry(a: f32, b: f32, token: impl SimdToken) -> f32 {
    feature_gated_raw(a, b) * 2.0
}

#[gtest]
fn test_calls_other_entry() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(calls_other_entry(1.0, 2.0, token), 6.0);
}

// The raw variant is the underlying #[target_feature] function: callable with
// `unsafe` (or from a matching #[target_feature] context), and it has no token
// parameter.
#[gtest]
fn test_raw_variant() {
    FeatureToken::try_new().expect("FeatureToken features (sse+sse2 / neon+aes) must be available");
    let result = unsafe { feature_gated_raw(1.0, 2.0) };
    expect_eq!(result, 3.0);
    let result = unsafe { multi_feature_gated_kernel(1.0, 2.0) };
    expect_eq!(result, 3.0);
}

// The raw variant of the generic form drops the token's type parameter entirely.
#[gtest]
fn test_generic_raw_variant() {
    FeatureToken::try_new().expect("FeatureToken features (sse+sse2 / neon+aes) must be available");
    let result = unsafe { generic_token_inline_raw(1.0, 2.0) };
    expect_eq!(result, 3.0);
    let result = unsafe { generic_token_where_raw(1.0, 2.0) };
    expect_eq!(result, 3.0);
}

// A bare `expose_raw_variant` (no `= name`) exposes the raw variant as
// `<fn>_raw`. This test only compiles if that default name is generated;
// `multi_feature_gated_kernel` above covers the explicit override.
#[simd_entry(expose_raw_variant)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn default_named(a: f32, token: impl SimdToken) -> f32 {
    a * 3.0
}

#[gtest]
fn test_raw_variant_default_name() {
    let token = FeatureToken::try_new().unwrap();
    expect_eq!(default_named(2.0, token), 6.0);
    expect_eq!(unsafe { default_named_raw(2.0) }, 6.0);
}

// ---------------------------------------------------------------------------
// Tests verifying macro features
// ---------------------------------------------------------------------------

// Basic free function
#[simd_entry(allow_no_target_features)]
fn basic_add(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_basic_function() {
    let token = ScalarToken::try_new().unwrap();
    let result = basic_add(1.0, 2.0, token);
    expect_eq!(result, 3.0);
}

// Generic function
#[simd_entry(allow_no_target_features)]
fn add_generic<T>(a: T, b: T, token: impl SimdToken) -> T
where
    T: std::ops::Add<Output = T>,
{
    a + b
}

#[gtest]
fn test_generic_function() {
    let token = ScalarToken::try_new().unwrap();
    let result = add_generic(10i32, 20i32, token);
    expect_eq!(result, 30);
    let result_f = add_generic(1.5f64, 2.5f64, token);
    expect_eq!(result_f, 4.0);
}

// Lifetime generics. The lifetime is spelled out deliberately: eliding it would
// stop exercising the macro's handling of explicit lifetime parameters.
#[simd_entry(allow_no_target_features)]
#[allow(clippy::needless_lifetimes)]
fn first_element<'a, T>(data: &'a [T], token: impl SimdToken) -> &'a T {
    &data[0]
}

#[gtest]
fn test_lifetime_generics() {
    let token = ScalarToken::try_new().unwrap();
    let data = [42u32, 1, 2, 3];
    let result = first_element(&data, token);
    expect_eq!(*result, 42);
}

// Const generics
#[simd_entry(allow_no_target_features)]
fn array_len<const N: usize>(_data: [u8; N], token: impl SimdToken) -> usize {
    N
}

#[gtest]
fn test_const_generics() {
    let token = ScalarToken::try_new().unwrap();
    expect_eq!(array_len([0u8; 5], token), 5);
}

// Explicit type + const generics alongside a non-token `impl Trait` argument.
// `Unit` appears in no argument or return type, so the wrapper must forward it
// by turbofish while `impl Into<f32>` is inferred.
trait Unit {
    const SCALE: f32;
}
struct Metres;
impl Unit for Metres {
    const SCALE: f32 = 1.0;
}
struct Kilometres;
impl Unit for Kilometres {
    const SCALE: f32 = 1000.0;
}

#[simd_entry(allow_no_target_features, expose_raw_variant)]
fn scaled_sum<U: Unit, const N: usize>(
    xs: [f32; N],
    extra: impl Into<f32>,
    token: impl SimdToken,
) -> f32 {
    (xs.iter().sum::<f32>() + extra.into()) * U::SCALE
}

#[gtest]
fn test_explicit_generics_with_impl_trait_args() {
    let token = ScalarToken::try_new().unwrap();
    expect_eq!(scaled_sum::<Metres, 2>([1.0, 2.0], 3u8, token), 6.0);
    expect_eq!(scaled_sum::<Kilometres, 2>([1.0, 2.0], 3u8, token), 6000.0);
    // The raw variant has the same generics minus the token.
    expect_eq!(scaled_sum_raw::<Kilometres, 1>([1.0], 1.5f32), 2500.0);
}

// Destructured arguments
#[simd_entry(allow_no_target_features)]
fn add_destructured((a, b): (f32, f32), token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_destructured_args() {
    let token = ScalarToken::try_new().unwrap();
    let result = add_destructured((3.0, 4.0), token);
    expect_eq!(result, 7.0);
}

// `mut` binding in the original signature
#[simd_entry(allow_no_target_features)]
fn mutable_binding(mut a: f32, token: impl SimdToken) -> f32 {
    a += 1.0;
    a
}

#[gtest]
fn test_mutable_binding() {
    let token = ScalarToken::try_new().unwrap();
    expect_eq!(mutable_binding(1.0, token), 2.0);
}

// Method with &self receiver
struct Processor {
    offset: f32,
}

impl Processor {
    #[simd_entry(allow_no_target_features, expose_raw_variant)]
    fn process(&self, value: f32, token: impl SimdToken) -> f32 {
        self.offset + value
    }
}

#[gtest]
fn test_method_with_self() {
    let token = ScalarToken::try_new().unwrap();
    let p = Processor { offset: 10.0 };
    let result = p.process(5.0, token);
    expect_eq!(result, 15.0);
    // No target features on this one, so the inner function is an ordinary safe method.
    expect_eq!(p.process_raw(5.0), 15.0);
}

// Method with &mut self receiver
struct Accumulator {
    total: f32,
}

impl Accumulator {
    #[simd_entry(allow_no_target_features)]
    fn accumulate(&mut self, value: f32, token: impl SimdToken) {
        self.total += value;
    }
}

#[gtest]
fn test_method_with_mut_self() {
    let token = ScalarToken::try_new().unwrap();
    let mut acc = Accumulator { total: 0.0 };
    acc.accumulate(3.0, token);
    acc.accumulate(7.0, token);
    expect_eq!(acc.total, 10.0);
}

// Generic method
struct Scaler {
    scale: f32,
}

impl Scaler {
    #[simd_entry(allow_no_target_features)]
    fn scale_into<T: Into<f32>>(&self, v: T, token: impl SimdToken) -> f32 {
        self.scale * v.into()
    }
}

#[gtest]
fn test_generic_method() {
    let token = ScalarToken::try_new().unwrap();
    let s = Scaler { scale: 3.0 };
    expect_eq!(s.scale_into(5u8, token), 15.0);
}

// Unsafe function: `still_unsafe` keeps it unsafe to call.
#[simd_entry(allow_no_target_features, still_unsafe)]
unsafe fn raw_add(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[allow(unsafe_op_in_unsafe_fn)]
#[deny(unused_unsafe)]
#[simd_entry(still_unsafe)]
#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), target_feature(enable = "sse"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn raw_feature_add(a: f32, b: f32, token: impl SimdToken) -> f32 {
    a + b
}

#[gtest]
fn test_unsafe_function() {
    let token = ScalarToken::try_new().unwrap();
    let result = unsafe { raw_add(1.0, 2.0, token) };
    expect_eq!(result, 3.0);

    let feature_token = FeatureToken::try_new().unwrap();
    let feature_result = unsafe { raw_feature_add(1.0, 2.0, feature_token) };
    expect_eq!(feature_result, 3.0);
}

// No return type (unit function)
#[simd_entry(allow_no_target_features)]
fn side_effect(out: &mut f32, value: f32, token: impl SimdToken) {
    *out = value;
}

#[gtest]
fn test_unit_return() {
    let token = ScalarToken::try_new().unwrap();
    let mut x = 0.0f32;
    side_effect(&mut x, 42.0, token);
    expect_eq!(x, 42.0);
}

// Multiple generic type parameters
#[simd_entry(allow_no_target_features)]
fn convert_pair<A: Into<f64>, B: Into<f64>>(a: A, b: B, token: impl SimdToken) -> f64 {
    a.into() + b.into()
}

#[gtest]
fn test_multiple_generics() {
    let token = ScalarToken::try_new().unwrap();
    let result = convert_pair(1i32, 2.0f32, token);
    expect_eq!(result, 3.0);
}

// Fully-qualified trait path for the token parameter
#[simd_entry(allow_no_target_features)]
fn qualified_token(a: f32, token: impl simd_tokens::SimdToken) -> f32 {
    a
}

#[gtest]
fn test_qualified_token() {
    let token = ScalarToken::try_new().unwrap();
    expect_eq!(qualified_token(1.0, token), 1.0);
}

// ---------------------------------------------------------------------------
// Tests verifying `as_static()`
// ---------------------------------------------------------------------------

// The architecture's baseline SIMD token, which `feature_gated` accepts.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
type BaselineToken = simd_tokens::Sse2Token;
#[cfg(target_arch = "aarch64")]
type BaselineToken = simd_tokens::NeonToken;

trait SimdBackend {
    fn compute(&self, a: f32, b: f32) -> f32;
}

impl SimdBackend for BaselineToken {
    fn compute(&self, a: f32, b: f32) -> f32 {
        feature_gated(a, b, *self)
    }
}

impl SimdBackend for simd_tokens::ScalarToken {
    fn compute(&self, a: f32, b: f32) -> f32 {
        basic_add(a, b, *self)
    }
}

// Tokens that implement the dispatch trait directly can be returned as
// `&'static dyn` without `Box::leak` or `OnceLock`.
#[gtest]
fn test_as_static_dyn_dispatch() {
    fn select_backend() -> &'static dyn SimdBackend {
        if let Some(token) = BaselineToken::try_new() {
            return token.as_static();
        }
        simd_tokens::ScalarToken.as_static()
    }

    expect_eq!(select_backend().compute(2.0, 3.0), 5.0);
}

#[gtest]
fn test_as_static_generic() {
    fn promote_generic<T: SimdToken>(token: T) -> &'static T {
        token.as_static()
    }

    let token = BaselineToken::try_new().unwrap();
    expect_eq!(promote_generic(token).compute(2.0, 3.0), 5.0);
    expect_eq!(promote_generic(simd_tokens::ScalarToken).compute(2.0, 3.0), 5.0);
}

// ---------------------------------------------------------------------------
// Tests verifying `#[derive(SimdToken)]`, feature witnesses, and runtime
// rejection of forged safe trait impls under `#[forbid(unsafe_code)]`
// ---------------------------------------------------------------------------

#[forbid(unsafe_code)]
#[deny(unreachable_pub, missing_docs)]
mod custom_tokens {
    use core::sync::atomic::{AtomicBool, Ordering};
    use googletest::prelude::*;
    use simd_tokens::aarch64::{Aes, Neon, Sha2};
    use simd_tokens::x86::{
        Avx2, Avx512bitalg, Avx512bw, Avx512f, Avx512vbmi, Avx512vbmi2, Avx512vl, Avx512vnni,
        Avx512vpopcntdq, Avxvnni, Fma, Gfni, Sse, Sse2, Vaes, Vpclmulqdq,
    };
    use simd_tokens::{aarch64, simd_entry, x86, Has, SimdToken};

    // Private custom tuple struct token with baseline x86 features.
    #[derive(Copy, Clone, PartialEq, Eq, SimdToken)]
    struct PrivateSse2Token(Sse, Sse2);

    // Crate-visible custom token with extra features not on any built-in token
    // (`vaes`, `vpclmulqdq`, `gfni`, `avx512vbmi`, `avx512vnni`).
    /// Custom Ice Lake AVX-512 token.
    #[derive(Copy, Clone, SimdToken)]
    pub(crate) struct IcelakeAvx512Token(
        Avx2,
        Vaes,
        Vpclmulqdq,
        Gfni,
        Avx512f,
        Avx512bw,
        Avx512vl,
        Avx512vbmi,
        Avx512vbmi2,
        Avx512vnni,
        Avx512bitalg,
        Avx512vpopcntdq,
    );

    // Parent-visible custom AArch64 token using `Aes` alongside `Neon` and `Sha2`.
    /// Custom Armv8.0-A Crypto token.
    #[derive(Copy, Clone, SimdToken)]
    pub(super) struct NeonCryptoToken(Neon, Aes, Sha2);

    // Standalone qualified single-feature `Aes` tokens for both architectures.
    #[derive(Copy, Clone, SimdToken)]
    struct StandaloneX86Aes(x86::Aes);

    #[derive(Copy, Clone, SimdToken)]
    struct StandaloneArmAes(aarch64::Aes);

    #[derive(Copy, Clone, SimdToken)]
    struct Avx2VaesToken(Avx2, Fma, Vaes, Vpclmulqdq);

    #[derive(Copy, Clone, SimdToken)]
    struct Avx2VnniToken(Avx2, Avxvnni);

    mod imported_aes {
        use simd_tokens::x86::Aes;
        use simd_tokens::SimdToken;

        #[derive(Copy, Clone, SimdToken)]
        pub(super) struct ImportedX86AesToken(Aes);
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[simd_entry]
    #[target_feature(enable = "sse,sse2")]
    fn add_sse2(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a + b
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[simd_entry]
    #[target_feature(enable = "avx2,fma,vaes,vpclmulqdq")]
    fn avx2_vaes_kernel(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a + b
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[simd_entry]
    #[target_feature(enable = "avx2,avxvnni")]
    fn avx2_vnni_kernel(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a + b
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[simd_entry]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi,avx512vnni,vaes,vpclmulqdq,gfni")]
    fn icelake_kernel(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a * b
    }

    #[cfg(target_arch = "aarch64")]
    #[simd_entry]
    #[target_feature(enable = "neon")]
    fn add_neon(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a + b
    }

    #[cfg(target_arch = "aarch64")]
    #[simd_entry]
    #[target_feature(enable = "neon,aes,sha2")]
    fn neon_crypto_kernel(a: f32, b: f32, token: impl SimdToken) -> f32 {
        a * b
    }

    #[gtest]
    fn test_custom_tokens_forbid_unsafe() {
        expect_eq!(core::mem::size_of::<PrivateSse2Token>(), 0);
        expect_eq!(core::mem::size_of::<IcelakeAvx512Token>(), 0);
        expect_eq!(core::mem::size_of::<NeonCryptoToken>(), 0);
        expect_eq!(core::mem::size_of::<StandaloneX86Aes>(), 0);
        expect_eq!(core::mem::size_of::<StandaloneArmAes>(), 0);
        expect_eq!(core::mem::size_of::<Avx2VaesToken>(), 0);
        expect_eq!(core::mem::size_of::<Avx2VnniToken>(), 0);
        expect_eq!(core::mem::size_of::<imported_aes::ImportedX86AesToken>(), 0);

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            let token = PrivateSse2Token::try_new().expect("SSE2 is baseline on x86_64");
            expect_eq!(format!("{token:?}"), "PrivateSse2Token");
            expect_eq!(format!("{:?}", Sse::try_new().unwrap()), "Sse");
            if let Some(avx2) = simd_tokens::Avx2Token::try_new() {
                expect_eq!(format!("{avx2:?}"), "Avx2Token");
            }
            let static_ref: &'static PrivateSse2Token = token.as_static();
            expect_eq!(add_sse2(4.0, 5.0, *static_ref), 9.0);
            expect_that!(NeonCryptoToken::try_new(), none());
            expect_that!(StandaloneArmAes::try_new(), none());
            expect_eq!(
                imported_aes::ImportedX86AesToken::try_new().is_some(),
                StandaloneX86Aes::try_new().is_some(),
            );

            if let Some(vaes_tok) = Avx2VaesToken::try_new() {
                expect_eq!(avx2_vaes_kernel(3.0, 4.0, vaes_tok), 7.0);
            }
            if let Some(vnni_tok) = Avx2VnniToken::try_new() {
                expect_eq!(avx2_vnni_kernel(3.0, 4.0, vnni_tok), 7.0);
            }
            if let Some(icelake) = IcelakeAvx512Token::try_new() {
                expect_eq!(icelake_kernel(3.0, 7.0, icelake), 21.0);
            }
        }

        #[cfg(target_arch = "aarch64")]
        {
            #[derive(Copy, Clone, SimdToken)]
            struct PrivateNeonToken(Neon);

            let neon = PrivateNeonToken::try_new().expect("NEON is baseline on aarch64");
            expect_eq!(format!("{neon:?}"), "PrivateNeonToken");
            expect_eq!(format!("{:?}", Neon::try_new().unwrap()), "Neon");
            if let Some(neon_tok) = simd_tokens::NeonToken::try_new() {
                expect_eq!(format!("{neon_tok:?}"), "NeonToken");
            }
            let static_ref: &'static PrivateNeonToken = neon.as_static();
            expect_eq!(add_neon(4.0, 5.0, *static_ref), 9.0);
            expect_that!(PrivateSse2Token::try_new(), none());
            expect_that!(StandaloneX86Aes::try_new(), none());
            expect_that!(imported_aes::ImportedX86AesToken::try_new(), none());

            if let Some(crypto) = NeonCryptoToken::try_new() {
                expect_eq!(neon_crypto_kernel(3.0, 7.0, crypto), 21.0);
            }
        }
    }

    // These features are usually not enabled at compile time, so `try_new()`
    // takes the runtime path: the first call runs detection, the second one
    // reads the cached result. Both must agree with std's detection.
    #[gtest]
    fn test_custom_tokens_runtime_detection() {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use std::arch::is_x86_feature_detected;

            #[derive(Copy, Clone, SimdToken)]
            struct LocalAvx2VnniToken(Avx2, Avxvnni);

            #[derive(Copy, Clone, SimdToken)]
            struct VbmiToken(Avx512f, Avx512vbmi, Avx512vbmi2);

            let avx2 = is_x86_feature_detected!("avx2");
            expect_eq!(Avx2::try_new().is_some(), avx2);
            expect_eq!(Avx2::try_new().is_some(), avx2);

            let avxvnni = is_x86_feature_detected!("avxvnni");
            expect_eq!(Avxvnni::try_new().is_some(), avxvnni);
            expect_eq!(Avxvnni::try_new().is_some(), avxvnni);

            let avx_vnni = avx2 && avxvnni;
            expect_eq!(LocalAvx2VnniToken::try_new().is_some(), avx_vnni);
            expect_eq!(LocalAvx2VnniToken::try_new().is_some(), avx_vnni);

            let vbmi = is_x86_feature_detected!("avx512f")
                && is_x86_feature_detected!("avx512vbmi")
                && is_x86_feature_detected!("avx512vbmi2");
            expect_eq!(VbmiToken::try_new().is_some(), vbmi);
            expect_eq!(VbmiToken::try_new().is_some(), vbmi);
        }

        #[cfg(target_arch = "aarch64")]
        {
            use std::arch::is_aarch64_feature_detected;

            #[derive(Copy, Clone, SimdToken)]
            struct Sha3Token(Neon, simd_tokens::aarch64::Sha3);

            let sha3 = is_aarch64_feature_detected!("neon") && is_aarch64_feature_detected!("sha3");
            expect_eq!(Sha3Token::try_new().is_some(), sha3);
            expect_eq!(Sha3Token::try_new().is_some(), sha3);
        }
    }

    // Soundness check: in safe code, an adversarial `Has<Feature>::get(&self)`
    // impl can only panic or diverge because `<Feature>` has no public
    // constructor. Calling `.get()` inside `#[simd_entry]` before entering
    // `unsafe` guarantees the inner `#[target_feature]` function is never
    // reached.
    #[gtest]
    fn test_forged_safe_trait_impl_never_reaches_inner_fn() {
        static INNER_RAN: AtomicBool = AtomicBool::new(false);

        #[derive(Copy, Clone, Debug)]
        struct AdversarialToken;

        impl SimdToken for AdversarialToken {
            fn try_new() -> Option<Self> {
                Some(Self)
            }

            fn as_static(self) -> &'static Self {
                &Self
            }
        }

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        impl Has<x86::Avx512fp16> for AdversarialToken {
            fn get(&self) -> x86::Avx512fp16 {
                panic!("cannot construct Avx512fp16 in safe code");
            }
        }

        #[cfg(target_arch = "aarch64")]
        impl Has<aarch64::Bf16> for AdversarialToken {
            fn get(&self) -> aarch64::Bf16 {
                panic!("cannot construct Bf16 in safe code");
            }
        }

        #[simd_entry]
        #[cfg_attr(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature(enable = "avx512fp16")
        )]
        #[cfg_attr(target_arch = "aarch64", target_feature(enable = "bf16"))]
        fn guarded_kernel(token: impl SimdToken) {
            INNER_RAN.store(true, Ordering::SeqCst);
        }

        let outcome = std::panic::catch_unwind(|| guarded_kernel(AdversarialToken));
        expect_true!(outcome.is_err());
        expect_false!(INNER_RAN.load(Ordering::SeqCst));
    }

    // Soundness check: aliasing a non-baseline witness type to a baseline
    // witness identifier (`Sse2` / `Neon`) must still check runtime support for
    // the actual underlying witness type rather than trusting the syntactic name.
    #[gtest]
    fn test_aliased_witness_checks_actual_type() {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use simd_tokens::x86::Avx512fp16 as Sse2;

            #[derive(Copy, Clone, SimdToken)]
            struct AliasedToken(Sse2);

            expect_eq!(AliasedToken::try_new().is_some(), x86::Avx512fp16::try_new().is_some());
        }

        #[cfg(target_arch = "aarch64")]
        {
            use simd_tokens::aarch64::Bf16 as Neon;

            #[derive(Copy, Clone, SimdToken)]
            struct AliasedToken(Neon);

            expect_eq!(AliasedToken::try_new().is_some(), aarch64::Bf16::try_new().is_some());
        }
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[forbid(unsafe_code)]
mod utils_tests {
    use googletest::prelude::*;
    use simd_tokens::utils;

    const LENGTHS: &[usize] = &[0, 1, 2, 3, 7, 15, 16, 17, 31, 32, 63, 64, 65, 255, 257, 4099];
    const OFFSETS: &[usize] = &[0, 1, 2, 3, 5, 7];

    #[gtest]
    fn test_rep_movsb_sizes_and_offsets() {
        utils::rep_movsb(&mut [], &[]);

        const GUARD: usize = 8;
        const SENTINEL: u8 = 0xA5;
        for &len in LENGTHS {
            let src_buf: Vec<u8> =
                (0..len + GUARD + 8).map(|i| ((i * 131 + 17) & 0xFF) as u8).collect();
            for &src_off in OFFSETS {
                for &dst_off in OFFSETS {
                    let mut dst_buf = vec![SENTINEL; GUARD + dst_off + len + GUARD];
                    let src = &src_buf[src_off..src_off + len];
                    let dst = &mut dst_buf[GUARD + dst_off..GUARD + dst_off + len];
                    utils::rep_movsb(dst, src);

                    expect_that!(&dst_buf[..GUARD + dst_off], each(eq(&SENTINEL)));
                    expect_eq!(&dst_buf[GUARD + dst_off..GUARD + dst_off + len], src);
                    expect_that!(&dst_buf[GUARD + dst_off + len..], each(eq(&SENTINEL)));
                }
            }
        }
    }

    #[gtest]
    fn test_rep_movsb_u16() {
        utils::rep_movsb_u16(&mut [], &[]);

        const GUARD: usize = 4;
        const SENTINEL: u16 = 0xA55A;
        for &len in LENGTHS {
            let src: Vec<u16> = (0..len).map(|i| ((i * 0x1337 + 0x42) & 0xFFFF) as u16).collect();
            let mut dst_buf = vec![SENTINEL; GUARD + len + GUARD];
            utils::rep_movsb_u16(&mut dst_buf[GUARD..GUARD + len], &src);

            expect_that!(&dst_buf[..GUARD], each(eq(&SENTINEL)));
            expect_eq!(&dst_buf[GUARD..GUARD + len], src.as_slice());
            expect_that!(&dst_buf[GUARD + len..], each(eq(&SENTINEL)));
        }
    }

    #[gtest]
    fn test_rep_movsb_u32() {
        utils::rep_movsb_u32(&mut [], &[]);

        const GUARD: usize = 4;
        const SENTINEL: u32 = 0xDEAD_BEEF;
        for &len in LENGTHS {
            let src: Vec<u32> =
                (0..len).map(|i| (i as u32).wrapping_mul(0x9E37_79B9) ^ 0x1234_5678).collect();
            let mut dst_buf = vec![SENTINEL; GUARD + len + GUARD];
            utils::rep_movsb_u32(&mut dst_buf[GUARD..GUARD + len], &src);

            expect_that!(&dst_buf[..GUARD], each(eq(&SENTINEL)));
            expect_eq!(&dst_buf[GUARD..GUARD + len], src.as_slice());
            expect_that!(&dst_buf[GUARD + len..], each(eq(&SENTINEL)));
        }
    }

    #[gtest]
    fn test_rep_stosb() {
        utils::rep_stosb(&mut [], 0x7E);

        const GUARD: usize = 8;
        const SENTINEL: u8 = 0xA5;
        for &len in LENGTHS {
            for &off in OFFSETS {
                let mut buf = vec![SENTINEL; GUARD + off + len + GUARD];
                utils::rep_stosb(&mut buf[GUARD + off..GUARD + off + len], 0x3C);

                expect_that!(&buf[..GUARD + off], each(eq(&SENTINEL)));
                expect_that!(&buf[GUARD + off..GUARD + off + len], each(eq(&0x3C)));
                expect_that!(&buf[GUARD + off + len..], each(eq(&SENTINEL)));
            }
        }
    }

    #[gtest]
    fn test_rep_stosw_aligned_and_unaligned() {
        utils::rep_stosw(&mut [], 0x1234);

        const GUARD: usize = 8;
        const SENTINEL: u8 = 0xA5;
        let value: u16 = 0x1234;
        let expected_bytes = value.to_ne_bytes();
        for &len in LENGTHS {
            for off in 0..4 {
                let mut buf = vec![SENTINEL; GUARD + off + len * 2 + GUARD];
                let (chunks, rem) = buf[GUARD + off..GUARD + off + len * 2].as_chunks_mut::<2>();
                expect_eq!(rem.len(), 0);
                utils::rep_stosw(chunks, value);

                expect_that!(&buf[..GUARD + off], each(eq(&SENTINEL)));
                for chunk in buf[GUARD + off..GUARD + off + len * 2].as_chunks::<2>().0 {
                    expect_eq!(chunk, &expected_bytes);
                }
                expect_that!(&buf[GUARD + off + len * 2..], each(eq(&SENTINEL)));
            }
        }
    }

    #[gtest]
    fn test_rep_stosd_aligned_and_unaligned() {
        utils::rep_stosd(&mut [], 0x1234_5678);

        const GUARD: usize = 8;
        const SENTINEL: u8 = 0xA5;
        let value: u32 = 0x1234_5678;
        let expected_bytes = value.to_ne_bytes();
        for &len in LENGTHS {
            for off in 0..8 {
                let mut buf = vec![SENTINEL; GUARD + off + len * 4 + GUARD];
                let (chunks, rem) = buf[GUARD + off..GUARD + off + len * 4].as_chunks_mut::<4>();
                expect_eq!(rem.len(), 0);
                utils::rep_stosd(chunks, value);

                expect_that!(&buf[..GUARD + off], each(eq(&SENTINEL)));
                for chunk in buf[GUARD + off..GUARD + off + len * 4].as_chunks::<4>().0 {
                    expect_eq!(chunk, &expected_bytes);
                }
                expect_that!(&buf[GUARD + off + len * 4..], each(eq(&SENTINEL)));
            }
        }
    }

    #[gtest]
    fn test_rep_movsb_length_mismatch_panics() {
        expect_true!(std::panic::catch_unwind(|| {
            let mut dst = [0u8; 4];
            utils::rep_movsb(&mut dst, &[1u8; 3]);
        })
        .is_err());
        expect_true!(std::panic::catch_unwind(|| {
            let mut dst = [0u16; 4];
            utils::rep_movsb_u16(&mut dst, &[1u16; 5]);
        })
        .is_err());
        expect_true!(std::panic::catch_unwind(|| {
            let mut dst = [0u32; 2];
            utils::rep_movsb_u32(&mut dst, &[1u32; 3]);
        })
        .is_err());
    }
}

// ---------------------------------------------------------------------------
// Minimal predefined tokens
// ---------------------------------------------------------------------------

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[gtest]
fn test_minimal_x86_tokens() {
    use simd_tokens::{
        Avx2MinimalToken, Avx2Token, NeonDotprodMinimalToken, Sse41Token, Ssse3Token,
    };
    use std::arch::is_x86_feature_detected as detected;

    #[simd_entry]
    #[target_feature(enable = "sse,sse2,sse3,ssse3")]
    fn needs_ssse3(token: impl SimdToken) -> bool {
        true
    }
    #[simd_entry]
    #[target_feature(enable = "sse,sse2,sse3,ssse3,sse4.1")]
    fn needs_sse41(token: impl SimdToken) -> bool {
        true
    }
    #[simd_entry]
    #[target_feature(enable = "sse,sse2,sse3,ssse3,sse4.1,sse4.2,avx,avx2")]
    fn needs_avx2(token: impl SimdToken) -> bool {
        true
    }

    // Check every feature, as a VM may mask an older one and still report AVX2.
    let ssse3 = detected!("sse") && detected!("sse2") && detected!("sse3") && detected!("ssse3");
    let sse41 = ssse3 && detected!("sse4.1");
    let avx2 = sse41 && detected!("sse4.2") && detected!("avx") && detected!("avx2");
    expect_eq!(Ssse3Token::try_new().is_some(), ssse3);
    expect_eq!(Sse41Token::try_new().is_some(), sse41);
    expect_eq!(Avx2MinimalToken::try_new().is_some(), avx2);
    expect_true!(NeonDotprodMinimalToken::try_new().is_none());

    // Any CPU that satisfies the full level also satisfies the minimal token.
    if Avx2Token::try_new().is_some() {
        expect_true!(Avx2MinimalToken::try_new().is_some());
    }
    // Wider tokens are accepted by narrower kernels.
    if let Some(token) = Ssse3Token::try_new() {
        expect_true!(needs_ssse3(token));
    }
    if let Some(token) = Sse41Token::try_new() {
        expect_true!(needs_ssse3(token) && needs_sse41(token));
    }
    if let Some(token) = Avx2MinimalToken::try_new() {
        expect_true!(needs_ssse3(token) && needs_sse41(token) && needs_avx2(token));
    }
}

#[cfg(target_arch = "aarch64")]
#[gtest]
fn test_minimal_aarch64_tokens() {
    use simd_tokens::{
        Avx2MinimalToken, NeonDotprodMinimalToken, NeonDotprodToken, NeonI8mmMinimalToken,
        NeonI8mmToken,
    };
    use std::arch::is_aarch64_feature_detected as detected;

    #[simd_entry]
    #[target_feature(enable = "neon,dotprod")]
    fn needs_dotprod(token: impl SimdToken) -> bool {
        true
    }
    #[simd_entry]
    #[target_feature(enable = "neon,dotprod,i8mm")]
    fn needs_i8mm(token: impl SimdToken) -> bool {
        true
    }

    let dotprod = detected!("neon") && detected!("dotprod");
    let i8mm = dotprod && detected!("i8mm");
    expect_eq!(NeonDotprodMinimalToken::try_new().is_some(), dotprod);
    expect_eq!(NeonI8mmMinimalToken::try_new().is_some(), i8mm);
    expect_true!(Avx2MinimalToken::try_new().is_none());

    // Any CPU that satisfies the full level also satisfies the minimal token.
    if NeonDotprodToken::try_new().is_some() {
        expect_true!(NeonDotprodMinimalToken::try_new().is_some());
    }
    if NeonI8mmToken::try_new().is_some() {
        expect_true!(NeonI8mmMinimalToken::try_new().is_some());
    }
    // Wider tokens are accepted by narrower kernels.
    if let Some(token) = NeonDotprodMinimalToken::try_new() {
        expect_true!(needs_dotprod(token));
    }
    if let Some(token) = NeonI8mmMinimalToken::try_new() {
        expect_true!(needs_dotprod(token) && needs_i8mm(token));
    }
}
