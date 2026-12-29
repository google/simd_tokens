// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Feature witness structs for AArch64 target features.

// Omitted stable AArch64 target features:
// - `lor`, `pan`, `pmuv3`, `ras`, `spe`, `vh`: not supported by
//   `std::arch::is_aarch64_feature_detected!`.
// - `tme`: withdrawn by Arm, removed from LLVM 22, and never detected at runtime by `std`.

super::__define_features!(
    module = aarch64,
    arch_cfg = target_arch = "aarch64",
    detect_macro = is_aarch64_feature_detected,
    features = [
        // LINT.IfChange(aarch64_features)
        // go/keep-sorted start
        /// AES and PMULL instructions (FEAT_AES and FEAT_PMULL).
        Aes = "aes" implies [
            Neon,
        ],
        /// BFloat16 instructions (FEAT_BF16).
        Bf16 = "bf16",
        /// Branch Target Identification (FEAT_BTI).
        Bti = "bti",
        /// CRC32 instructions (FEAT_CRC32).
        Crc = "crc",
        /// Data Independent Timing instructions (FEAT_DIT).
        Dit = "dit",
        /// Dot product instructions (FEAT_DotProd).
        Dotprod = "dotprod" implies [
            Neon,
        ],
        /// Data cache clean to point of persistence (FEAT_DPB).
        Dpb = "dpb",
        /// Data cache clean to point of deep persistence (FEAT_DPB2).
        Dpb2 = "dpb2" implies [
            Dpb,
        ],
        /// Single-precision SVE matrix multiplication (FEAT_F32MM).
        F32mm = "f32mm" implies [
            Fp16, Neon, Sve,
        ],
        /// Double-precision SVE matrix multiplication (FEAT_F64MM).
        F64mm = "f64mm" implies [
            Fp16, Neon, Sve,
        ],
        /// Floating-point complex multiply-add (FEAT_FCMA).
        Fcma = "fcma" implies [
            Neon,
        ],
        /// FP16 fused multiply-add (FEAT_FHM).
        Fhm = "fhm" implies [
            Fp16, Neon,
        ],
        /// Flag manipulation instructions (FEAT_FlagM).
        Flagm = "flagm",
        /// Half-precision (FP16) floating point (FEAT_FP16).
        Fp16 = "fp16" implies [
            Neon,
        ],
        /// Floating-point to integer rounding instructions (FEAT_FRINTTS).
        Frintts = "frintts",
        /// Int8 matrix multiply (FEAT_I8MM).
        I8mm = "i8mm",
        /// JavaScript floating-point conversion instructions (FEAT_JSCVT).
        Jsconv = "jsconv" implies [
            Neon,
        ],
        /// Large System Extensions atomics (FEAT_LSE).
        Lse = "lse",
        /// Memory Tagging Extension (FEAT_MTE and FEAT_MTE2).
        Mte = "mte",
        /// NEON support (Advanced SIMD, FEAT_AdvSIMD).
        Neon = "neon",
        /// Pointer authentication address instructions (FEAT_PAuth).
        ///
        /// Note: `rustc` requires enabling `paca` and `pacg` together in `#[target_feature]`.
        Paca = "paca",
        /// Pointer authentication generic instructions (FEAT_PAuth).
        ///
        /// Note: `rustc` requires enabling `paca` and `pacg` together in `#[target_feature]`.
        Pacg = "pacg",
        /// Random number generator instructions (FEAT_RNG).
        Rand = "rand",
        /// Release consistent Processor consistent instructions (FEAT_LRCPC).
        Rcpc = "rcpc",
        /// RCPC instructions with immediate offsets (FEAT_LRCPC2).
        Rcpc2 = "rcpc2" implies [
            Rcpc,
        ],
        /// NEON Rounding Double Multiply (FEAT_RDM).
        Rdm = "rdm" implies [
            Neon,
        ],
        /// Speculation Barrier instruction (FEAT_SB).
        Sb = "sb",
        /// SHA-1 and SHA-256 instructions (FEAT_SHA1 and FEAT_SHA256).
        Sha2 = "sha2" implies [
            Neon,
        ],
        /// SHA-512 and SHA-3 instructions (FEAT_SHA512 and FEAT_SHA3).
        Sha3 = "sha3" implies [
            Neon, Sha2,
        ],
        /// SM3 and SM4 instructions (FEAT_SM3 and FEAT_SM4).
        Sm4 = "sm4" implies [
            Neon,
        ],
        /// Speculative Store Bypass Safe (FEAT_SSBS and FEAT_SSBS2).
        Ssbs = "ssbs",
        /// Scalable Vector Extension (FEAT_SVE).
        Sve = "sve" implies [
            Fp16, Neon,
        ],
        /// Scalable Vector Extension 2 (FEAT_SVE2).
        Sve2 = "sve2" implies [
            Fp16, Neon, Sve,
        ],
        /// SVE2 AES and PMULL128 instructions (FEAT_SVE_AES and FEAT_SVE_PMULL128).
        Sve2Aes = "sve2-aes" implies [
            Aes, Fp16, Neon, Sve, Sve2,
        ],
        /// SVE2 bit permutation instructions (FEAT_SVE_BitPerm).
        Sve2Bitperm = "sve2-bitperm" implies [
            Fp16, Neon, Sve, Sve2,
        ],
        /// SVE2 SHA-3 instructions (FEAT_SVE_SHA3).
        Sve2Sha3 = "sve2-sha3" implies [
            Fp16, Neon, Sha2, Sha3, Sve, Sve2,
        ],
        /// SVE2 SM4 instructions (FEAT_SVE_SM4).
        Sve2Sm4 = "sve2-sm4" implies [
            Fp16, Neon, Sm4, Sve, Sve2,
        ],
        // go/keep-sorted end
        // LINT.ThenChange(../../../simd_tokens_macros/src/lib.rs:aarch64_features)
    ]
);
