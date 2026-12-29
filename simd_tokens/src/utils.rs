// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 <LICENSE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Minimal safe wrappers around `unsafe` performance primitives missing from
//! `core` and `safe_unaligned_simd`, so downstream crates can stay
//! `#![forbid(unsafe_code)]`.

// Shared x86-64 `rep` inline-asm invariants (referenced as "shared `rep` asm
// invariants" below, per the Rust Reference inline-assembly rules and Intel SDM
// Vol. 2B `REP`/`MOVS`/`STOS`):
// - `rep movsb` and `rep stos{b,w,d}` are baseline x86-64 instructions
//   (requiring no extra target features), gated on `target_arch = "x86_64"` and
//   `target_pointer_width = "64"` (excluding x32) so pointer and `usize`
//   operands fill all 64 bits of `rdi`, `rsi`, and `rcx`.
// - When `rcx == 0`, zero iterations run and no pointer operand is dereferenced.
// - `DF` is `0` (forward) on entry per Rust's x86-64 `asm!` contract and is
//   left unchanged (`0`) on exit; no `RFLAGS` or FP status flags are modified
//   (`preserves_flags`), and the stack/red zone are untouched (`nostack`).
// - `nomem`, `readonly`, `pure`, and `noreturn` are omitted because the
//   instructions write memory and fall through after `rcx` finite iterations
//   without branching, calling out, or unwinding.
// - All mutated registers are declared `inout(...) => _` (advancing at most one
//   byte past the slice and discarded, with no pointer retention).
// - Under standard x86-64 target ABIs (`RFLAGS.AC` / `CR0.AM` off), unaligned
//   `rep stosw`/`rep stosd` accesses do not fault.

/// Copies `byte_len` bytes from `src` to `dst` using `rep movsb`.
///
/// # Safety
///
/// For the duration of this call:
/// - `byte_len <= isize::MAX as usize`.
/// - If `byte_len > 0`, `dst` and `src` are non-null, point into single live
///   allocations valid for writes and reads (respectively) of `byte_len`
///   contiguous bytes without wraparound, and do not overlap; no other access
///   reads/writes `dst..dst + byte_len` or writes `src..src + byte_len`.
///   Neither range needs to be initialized, and neither has an alignment
///   requirement.
/// - If `byte_len == 0`, `dst` and `src` may be any pointers.
///
/// On return, `dst..dst + byte_len` holds a bitwise copy of
/// `src..src + byte_len` (initialized wherever `src` was), and neither pointer
/// is retained.
#[cfg(all(target_arch = "x86_64", target_pointer_width = "64", not(miri), not(feature = "msan")))]
#[inline(always)]
#[allow(unsafe_code)]
unsafe fn rep_movsb_bytes(dst: *mut u8, src: *const u8, byte_len: usize) {
    // SAFETY: `asm!("rep movsb")` on `x86_64` satisfies the shared `rep` asm
    // invariants (only `rdi`, `rsi`, `rcx` are modified; all `inout => _`). By
    // `# Safety`, for `byte_len > 0` the ranges are disjoint, valid for
    // write/read of `byte_len <= isize::MAX` bytes without wraparound, and free
    // of conflicting accesses (byte-granular, no alignment needed). Postcondition:
    // `dst..dst + byte_len` receives a bitwise copy of `src..src + byte_len`.
    unsafe {
        core::arch::asm!(
            "rep movsb",
            inout("rdi") dst => _,
            inout("rsi") src => _,
            inout("rcx") byte_len => _,
            options(nostack, preserves_flags),
        );
    }
}

/// Copies all bytes from `src` into `dst` using `rep movsb` on x86-64.
///
/// Unlike [`slice::copy_from_slice`], which LLVM typically lowers to `memcpy`
/// for runtime lengths, this emits a single inline `rep movsb` without touching
/// vector registers.
///
/// Not gated on `#[target_feature(enable = "ermsb")]` because
/// `ermsb_target_feature` is still unstable in `rustc` (`rust-lang/rust#150249`).
/// `rep movsb` is a baseline x86-64 instruction; ERMSB only affects speed
/// (Intel Ivy Bridge 2012+, Goldmont Atom 2016+, AMD Zen 3 2020+). Check
/// `std::arch::is_x86_feature_detected!("ermsb")` if targeting older CPUs.
///
/// Falls back to [`slice::copy_from_slice`] on 32-bit-pointer x86 targets
/// (32-bit x86 and x32), under Miri, and with the `msan` feature (inline
/// assembly does not update MemorySanitizer shadow state for uninitialized
/// destination buffers).
///
/// # Panics
///
/// Panics if `dst.len() != src.len()`, matching [`slice::copy_from_slice`].
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_movsb(dst: &mut [u8], src: &[u8]) {
    assert_eq!(dst.len(), src.len(), "source and destination slice lengths must match");

    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        let byte_len = core::mem::size_of_val(dst);
        // SAFETY: `rep_movsb_bytes` contract: `byte_len <= isize::MAX` (slice
        // layout) and equals `size_of_val(src)` by `assert_eq!` above. `&mut [u8]`
        // and `&[u8]` (no `UnsafeCell`) are live, non-null, single-allocation,
        // disjoint, and valid for exclusive writes / shared reads of `byte_len`
        // bytes for this call. `u8` is `Copy` with all bit patterns valid.
        #[allow(unsafe_code)]
        unsafe {
            rep_movsb_bytes(dst.as_mut_ptr(), src.as_ptr(), byte_len);
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.copy_from_slice(src);
    }
}

/// Copies all `u16` elements from `src` into `dst` using `rep movsb` over
/// `dst.len() * 2` bytes on x86-64.
///
/// Uses `rep movsb` rather than `rep movsw` because ERMSB and FSRM only
/// accelerate byte-granular `rep movsb`. See [`rep_movsb`] for ERMSB status and
/// fallback details.
///
/// # Panics
///
/// Panics if `dst.len() != src.len()`, matching [`slice::copy_from_slice`].
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_movsb_u16(dst: &mut [u16], src: &[u16]) {
    assert_eq!(dst.len(), src.len(), "source and destination slice lengths must match");

    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        let byte_len = core::mem::size_of_val(dst);
        // SAFETY: `rep_movsb_bytes` contract: `byte_len = dst.len() * 2 <=
        // isize::MAX` (slice layout, no overflow) and equals `size_of_val(src)`
        // by `assert_eq!`. `.cast::<u8>()` preserves address and provenance;
        // `&mut [u16]` and `&[u16]` (no `UnsafeCell`) are live, non-null,
        // single-allocation, disjoint, and valid for exclusive writes / shared
        // reads of `byte_len` bytes. `u16` is `Copy`, unpadded, and valid for
        // all bit patterns, so `dst` remains valid `u16`s.
        #[allow(unsafe_code)]
        unsafe {
            rep_movsb_bytes(dst.as_mut_ptr().cast::<u8>(), src.as_ptr().cast::<u8>(), byte_len);
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.copy_from_slice(src);
    }
}

/// Copies all `u32` elements from `src` into `dst` using `rep movsb` over
/// `dst.len() * 4` bytes on x86-64.
///
/// Uses `rep movsb` rather than `rep movsd` because ERMSB and FSRM only
/// accelerate byte-granular `rep movsb`. See [`rep_movsb`] for ERMSB status and
/// fallback details.
///
/// # Panics
///
/// Panics if `dst.len() != src.len()`, matching [`slice::copy_from_slice`].
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_movsb_u32(dst: &mut [u32], src: &[u32]) {
    assert_eq!(dst.len(), src.len(), "source and destination slice lengths must match");

    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        let byte_len = core::mem::size_of_val(dst);
        // SAFETY: `rep_movsb_bytes` contract: `byte_len = dst.len() * 4 <=
        // isize::MAX` (slice layout, no overflow) and equals `size_of_val(src)`
        // by `assert_eq!`. `.cast::<u8>()` preserves address and provenance;
        // `&mut [u32]` and `&[u32]` (no `UnsafeCell`) are live, non-null,
        // single-allocation, disjoint, and valid for exclusive writes / shared
        // reads of `byte_len` bytes. `u32` is `Copy`, unpadded, and valid for
        // all bit patterns, so `dst` remains valid `u32`s.
        #[allow(unsafe_code)]
        unsafe {
            rep_movsb_bytes(dst.as_mut_ptr().cast::<u8>(), src.as_ptr().cast::<u8>(), byte_len);
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.copy_from_slice(src);
    }
}

/// Fills every byte of `dst` with `value` using `rep stosb` on x86-64.
///
/// See [`rep_movsb`] for ERMSB feature status and fallback details (falls back
/// to [`slice::fill`] instead of [`slice::copy_from_slice`]).
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_stosb(dst: &mut [u8], value: u8) {
    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        // SAFETY: `asm!("rep stosb")` on `x86_64` satisfies the shared `rep` asm
        // invariants (mutates only `rdi`/`rcx`, both `inout => _`; reads 8-bit
        // `al`). `dst: &mut [u8]` is exclusively borrowed, non-null, and valid
        // for writes of `dst.len() <= isize::MAX` bytes without wraparound. `u8`
        // is `Copy` with all bit patterns valid; all elements are set to `value`.
        #[allow(unsafe_code)]
        unsafe {
            core::arch::asm!(
                "rep stosb",
                inout("rdi") dst.as_mut_ptr() => _,
                inout("rcx") dst.len() => _,
                in("al") value,
                options(nostack, preserves_flags),
            );
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.fill(value);
    }
}

/// Fills every 2-byte element of `dst` with `value` (native/little-endian)
/// using `rep stosw` on x86-64.
///
/// Accepts `&mut [[u8; 2]]` so callers with byte slices can pass
/// `dst.as_chunks_mut::<2>().0` without `unsafe` or 2-byte alignment. Uses x86
/// fast-strings microcode (not covered by ERMSB; fastest when aligned). See
/// [`rep_movsb`] for ERMSB status and fallback details.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_stosw(dst: &mut [[u8; 2]], value: u16) {
    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        // SAFETY: `asm!("rep stosw")` on `x86_64` satisfies the shared `rep` asm
        // invariants (mutates only `rdi`/`rcx`, both `inout => _`; reads 16-bit
        // `ax`; unaligned writes allowed). `dst: &mut [[u8; 2]]` is exclusively
        // borrowed, non-null, and valid for writes of `dst.len() * 2 <=
        // isize::MAX` bytes (no overflow, matching `rcx` 16-bit words) without
        // wraparound. `[u8; 2]` is `Copy` and unpadded; all elements are set to
        // `value.to_le_bytes()`.
        #[allow(unsafe_code)]
        unsafe {
            core::arch::asm!(
                "rep stosw",
                inout("rdi") dst.as_mut_ptr() => _,
                inout("rcx") dst.len() => _,
                in("ax") value,
                options(nostack, preserves_flags),
            );
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.fill(value.to_ne_bytes());
    }
}

/// Fills every 4-byte element of `dst` with `value` (native/little-endian)
/// using `rep stosd` on x86-64.
///
/// Accepts `&mut [[u8; 4]]` so callers with byte slices can pass
/// `dst.as_chunks_mut::<4>().0` without `unsafe` or 4-byte alignment. Uses x86
/// fast-strings microcode (not covered by ERMSB; fastest when aligned). See
/// [`rep_movsb`] for ERMSB status and fallback details.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
pub fn rep_stosd(dst: &mut [[u8; 4]], value: u32) {
    #[cfg(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    ))]
    {
        // SAFETY: `asm!("rep stosd")` on `x86_64` satisfies the shared `rep` asm
        // invariants (mutates only `rdi`/`rcx`, both `inout => _`; reads 32-bit
        // `eax`; unaligned writes allowed). `dst: &mut [[u8; 4]]` is exclusively
        // borrowed, non-null, and valid for writes of `dst.len() * 4 <=
        // isize::MAX` bytes (no overflow, matching `rcx` 32-bit dwords) without
        // wraparound. `[u8; 4]` is `Copy` and unpadded; all elements are set to
        // `value.to_le_bytes()`.
        #[allow(unsafe_code)]
        unsafe {
            core::arch::asm!(
                "rep stosd",
                inout("rdi") dst.as_mut_ptr() => _,
                inout("rcx") dst.len() => _,
                in("eax") value,
                options(nostack, preserves_flags),
            );
        }
    }

    #[cfg(not(all(
        target_arch = "x86_64",
        target_pointer_width = "64",
        not(miri),
        not(feature = "msan")
    )))]
    {
        dst.fill(value.to_ne_bytes());
    }
}
