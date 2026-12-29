// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Feature witness structs for x86/x86_64 target features.

super::__define_features!(
    module = x86,
    arch_cfg = any(target_arch = "x86", target_arch = "x86_64"),
    detect_macro = is_x86_feature_detected,
    features = [
        // LINT.IfChange(x86_features)
        // go/keep-sorted start
        /// ADX (Multi-Precision Add-Carry Instruction Extensions) support.
        Adx = "adx",
        /// AES encryption instructions (AES-NI).
        Aes = "aes" implies [
            Sse, Sse2,
        ],
        /// AVX support.
        Avx = "avx" implies [
            Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX2 support (256-bit integer SIMD).
        Avx2 = "avx2" implies [
            Avx, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 BFloat16 support.
        Avx512bf16 = "avx512bf16" implies [
            Avx, Avx2, Avx512bw, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Bit Algorithms support.
        Avx512bitalg = "avx512bitalg" implies [
            Avx, Avx2, Avx512bw, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Byte and Word support.
        Avx512bw = "avx512bw" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Conflict Detection support.
        Avx512cd = "avx512cd" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Doubleword and Quadword support.
        Avx512dq = "avx512dq" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Foundation support.
        Avx512f = "avx512f" implies [
            Avx, Avx2, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 FP16 support.
        Avx512fp16 = "avx512fp16" implies [
            Avx, Avx2, Avx512bw, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Integer Fused Multiply-Add support.
        Avx512ifma = "avx512ifma" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Byte Manipulation Instructions support.
        Avx512vbmi = "avx512vbmi" implies [
            Avx, Avx2, Avx512bw, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Byte Manipulation Instructions 2 support.
        Avx512vbmi2 = "avx512vbmi2" implies [
            Avx, Avx2, Avx512bw, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Length support.
        Avx512vl = "avx512vl" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Neural Network Instructions support.
        Avx512vnni = "avx512vnni" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Pair Intersection to a Pair of Mask Registers support.
        Avx512vp2intersect = "avx512vp2intersect" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-512 Vector Population Count Doubleword and Quadword support.
        Avx512vpopcntdq = "avx512vpopcntdq" implies [
            Avx, Avx2, Avx512f, F16c, Fma, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-IFMA support (VEX-encoded Integer Fused Multiply-Add).
        Avxifma = "avxifma" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-NE-CONVERT support (No-Exception Floating-Point Conversions).
        Avxneconvert = "avxneconvert" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-VNNI support (VEX-encoded Vector Neural Network Instructions).
        Avxvnni = "avxvnni" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-VNNI-INT16 support (VEX-encoded VNNI with 16-bit integers).
        Avxvnniint16 = "avxvnniint16" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// AVX-VNNI-INT8 support (VEX-encoded VNNI with 8-bit integers).
        Avxvnniint8 = "avxvnniint8" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// BMI1 support.
        Bmi1 = "bmi1",
        /// BMI2 support.
        Bmi2 = "bmi2",
        /// CMPXCHG16B support.
        Cmpxchg16b = "cmpxchg16b",
        /// F16C support.
        F16c = "f16c" implies [
            Avx, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// FMA (fused multiply-add) support.
        Fma = "fma" implies [
            Avx, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// FXSR (FXSAVE and FXRSTOR) support.
        Fxsr = "fxsr",
        /// GFNI support.
        Gfni = "gfni" implies [
            Sse, Sse2,
        ],
        /// Intel Key Locker support.
        Kl = "kl" implies [
            Sse, Sse2,
        ],
        /// LZCNT support.
        Lzcnt = "lzcnt",
        /// MOVBE support.
        Movbe = "movbe",
        /// PCLMULQDQ support.
        Pclmulqdq = "pclmulqdq" implies [
            Sse, Sse2,
        ],
        /// POPCNT support.
        Popcnt = "popcnt",
        /// RDRAND support.
        Rdrand = "rdrand",
        /// RDSEED support.
        Rdseed = "rdseed",
        /// SHA (SHA-1 and SHA-256) instructions support.
        Sha = "sha" implies [
            Sse, Sse2,
        ],
        /// SHA-512 instructions support.
        Sha512 = "sha512" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// SM3 hash instructions.
        Sm3 = "sm3" implies [
            Avx, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// SM4 cipher instructions.
        Sm4 = "sm4" implies [
            Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// SSE support.
        Sse = "sse",
        /// SSE2 support.
        Sse2 = "sse2" implies [
            Sse,
        ],
        /// SSE3 support.
        Sse3 = "sse3" implies [
            Sse, Sse2,
        ],
        /// SSE4.1 support.
        Sse41 = "sse4.1" implies [
            Sse, Sse2, Sse3, Ssse3,
        ],
        /// SSE4.2 support.
        Sse42 = "sse4.2" implies [
            Sse, Sse2, Sse3, Sse41, Ssse3,
        ],
        /// SSE4a support.
        Sse4a = "sse4a" implies [
            Sse, Sse2, Sse3,
        ],
        /// SSSE3 support.
        Ssse3 = "ssse3" implies [
            Sse, Sse2, Sse3,
        ],
        /// TBM (Trailing Bit Manipulation) support.
        Tbm = "tbm",
        /// VAES support.
        Vaes = "vaes" implies [
            Aes, Avx, Avx2, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// VPCLMULQDQ support.
        Vpclmulqdq = "vpclmulqdq" implies [
            Avx, Pclmulqdq, Sse, Sse2, Sse3, Sse41, Sse42, Ssse3,
        ],
        /// Intel Key Locker Wide support.
        Widekl = "widekl" implies [
            Kl, Sse, Sse2,
        ],
        /// XSAVE support (save/restore processor extended states).
        Xsave = "xsave",
        /// XSAVEC support (compacted XSAVE).
        Xsavec = "xsavec" implies [
            Xsave,
        ],
        /// XSAVEOPT support (optimized XSAVE).
        Xsaveopt = "xsaveopt" implies [
            Xsave,
        ],
        /// XSAVES support (supervisor XSAVE).
        Xsaves = "xsaves" implies [
            Xsave,
        ],
        // go/keep-sorted end
        // LINT.ThenChange(../../../simd_tokens_macros/src/lib.rs:x86_features)
    ]
);
