// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Feature witness structs for 32-bit Arm target features.
//!
//! These are detected at compile time only, because
//! `std::arch::is_arm_feature_detected!` is unstable. `try_new()` succeeds when
//! the target enables the feature (for example `thumbv7neon-linux-androideabi`)
//! and the compiler exposes it to `cfg`, which currently needs nightly Rust. On
//! stable Rust `try_new()` returns `None`, so callers use their fallback.
//!
//! Kernels need nightly Rust too: `#[target_feature]` and the NEON intrinsics on
//! 32-bit Arm are behind the `arm_target_feature` and
//! `stdarch_arm_neon_intrinsics` features in the crate that defines the kernel.

super::__define_features!(
    arch_cfg = target_arch = "arm",
    detect_macro = compile_time_only,
    features = [
        // LINT.IfChange(arm_features)
        // go/keep-sorted start
        /// Dot product instructions (FEAT_DotProd).
        Dotprod = "dotprod",
        /// Int8 matrix multiply (FEAT_I8MM).
        I8mm = "i8mm",
        /// NEON support (Advanced SIMD).
        Neon = "neon",
        /// Armv7 architecture baseline, which the NEON intrinsics also require.
        V7 = "v7",
        /// Armv8 architecture baseline (AArch32 state).
        V8 = "v8",
        // go/keep-sorted end
        // LINT.ThenChange(../../../simd_tokens_macros/src/lib.rs:arm_features)
    ]
);
