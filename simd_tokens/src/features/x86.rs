// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Feature witness structs for x86/x86_64 target features.

super::__define_features!(
    arch_cfg = any(target_arch = "x86", target_arch = "x86_64"),
    detect_macro = is_x86_feature_detected,
    features = [
        // LINT.IfChange(x86_features)
        // go/keep-sorted start
        /// ADX (Multi-Precision Add-Carry Instruction Extensions) support.
        Adx = "adx",
        /// AES encryption instructions (AES-NI).
        Aes = "aes",
        /// AVX support.
        Avx = "avx",
        /// AVX2 support (256-bit integer SIMD).
        Avx2 = "avx2",
        /// AVX-512 BFloat16 support.
        Avx512bf16 = "avx512bf16",
        /// AVX-512 Bit Algorithms support.
        Avx512bitalg = "avx512bitalg",
        /// AVX-512 Byte and Word support.
        Avx512bw = "avx512bw",
        /// AVX-512 Conflict Detection support.
        Avx512cd = "avx512cd",
        /// AVX-512 Doubleword and Quadword support.
        Avx512dq = "avx512dq",
        /// AVX-512 Foundation support.
        Avx512f = "avx512f",
        /// AVX-512 FP16 support.
        Avx512fp16 = "avx512fp16",
        /// AVX-512 Integer Fused Multiply-Add support.
        Avx512ifma = "avx512ifma",
        /// AVX-512 Vector Byte Manipulation Instructions support.
        Avx512vbmi = "avx512vbmi",
        /// AVX-512 Vector Byte Manipulation Instructions 2 support.
        Avx512vbmi2 = "avx512vbmi2",
        /// AVX-512 Vector Length support.
        Avx512vl = "avx512vl",
        /// AVX-512 Vector Neural Network Instructions support.
        Avx512vnni = "avx512vnni",
        /// AVX-512 Vector Pair Intersection to a Pair of Mask Registers support.
        Avx512vp2intersect = "avx512vp2intersect",
        /// AVX-512 Vector Population Count Doubleword and Quadword support.
        Avx512vpopcntdq = "avx512vpopcntdq",
        /// AVX-IFMA support (VEX-encoded Integer Fused Multiply-Add).
        Avxifma = "avxifma",
        /// AVX-NE-CONVERT support (No-Exception Floating-Point Conversions).
        Avxneconvert = "avxneconvert",
        /// AVX-VNNI support (VEX-encoded Vector Neural Network Instructions).
        Avxvnni = "avxvnni",
        /// AVX-VNNI-INT16 support (VEX-encoded VNNI with 16-bit integers).
        Avxvnniint16 = "avxvnniint16",
        /// AVX-VNNI-INT8 support (VEX-encoded VNNI with 8-bit integers).
        Avxvnniint8 = "avxvnniint8",
        /// BMI1 support.
        Bmi1 = "bmi1",
        /// BMI2 support.
        Bmi2 = "bmi2",
        /// CMPXCHG16B support.
        Cmpxchg16b = "cmpxchg16b",
        /// F16C support.
        F16c = "f16c",
        /// FMA (fused multiply-add) support.
        Fma = "fma",
        /// FXSR (FXSAVE and FXRSTOR) support.
        Fxsr = "fxsr",
        /// GFNI support.
        Gfni = "gfni",
        /// Intel Key Locker support.
        Kl = "kl",
        /// LZCNT support.
        Lzcnt = "lzcnt",
        /// MOVBE support.
        Movbe = "movbe",
        /// PCLMULQDQ support.
        Pclmulqdq = "pclmulqdq",
        /// POPCNT support.
        Popcnt = "popcnt",
        /// RDRAND support.
        Rdrand = "rdrand",
        /// RDSEED support.
        Rdseed = "rdseed",
        /// SHA (SHA-1 and SHA-256) instructions support.
        Sha = "sha",
        /// SHA-512 instructions support.
        Sha512 = "sha512",
        /// SM3 hash instructions.
        Sm3 = "sm3",
        /// SM4 cipher instructions.
        Sm4 = "sm4",
        /// SSE support.
        Sse = "sse",
        /// SSE2 support.
        Sse2 = "sse2",
        /// SSE3 support.
        Sse3 = "sse3",
        /// SSE4.1 support.
        Sse41 = "sse4.1",
        /// SSE4.2 support.
        Sse42 = "sse4.2",
        /// SSE4a support.
        Sse4a = "sse4a",
        /// SSSE3 support.
        Ssse3 = "ssse3",
        /// TBM (Trailing Bit Manipulation) support.
        Tbm = "tbm",
        /// VAES support.
        Vaes = "vaes",
        /// VPCLMULQDQ support.
        Vpclmulqdq = "vpclmulqdq",
        /// Intel Key Locker Wide support.
        Widekl = "widekl",
        /// XSAVE support (save/restore processor extended states).
        Xsave = "xsave",
        /// XSAVEC support (compacted XSAVE).
        Xsavec = "xsavec",
        /// XSAVEOPT support (optimized XSAVE).
        Xsaveopt = "xsaveopt",
        /// XSAVES support (supervisor XSAVE).
        Xsaves = "xsaves",
        // go/keep-sorted end
        // LINT.ThenChange(../../../simd_tokens_macros/src/lib.rs:x86_features)
    ]
);
