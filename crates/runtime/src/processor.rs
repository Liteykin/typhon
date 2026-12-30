//! What this processor can do that not all of its kind can.

#[derive(Clone, Copy)]
pub enum Ability {
    /// SHA-1 and SHA-256.
    Sha2 = 1,
    /// SHA-512.
    #[cfg(target_arch = "aarch64")]
    Sha512 = 2,
    /// Products of polynomials, for checksums.
    Polynomials = 4,
}

pub fn has(ability: Ability) -> bool {
    all() & ability as u32 != 0
}

/// Every Mac with an ARM processor has all of them.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
fn all() -> u32 {
    7
}

#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
fn all() -> u32 {
    use core::sync::atomic::{AtomicU32, Ordering};
    // Asking is slow where the computer is a virtual one. The highest bit says that it is done.
    static KNOWN: AtomicU32 = AtomicU32::new(0);
    match KNOWN.load(Ordering::Relaxed) {
        0 => {
            let all = asked() | 1 << 31;
            KNOWN.store(all, Ordering::Relaxed);
            all
        }
        known => known,
    }
}

#[cfg(target_arch = "x86_64")]
fn asked() -> u32 {
    use core::arch::x86_64::{__cpuid, __cpuid_count};
    let (count, basic) = (__cpuid(0).eax, __cpuid(1).ecx);
    let has = |bit: u32| basic >> bit & 1 != 0;
    // All of them come with SSE4.1 as well.
    let sha = count >= 7 && has(19) && __cpuid_count(7, 0).ebx >> 29 & 1 != 0;
    u32::from(sha) | u32::from(has(1) && has(19)) << 2
}

#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
fn asked() -> u32 {
    let has = |bit: u32| (crate::os::processor() >> bit & 1) as u32;
    // SHA-512 needs the instructions of SHA-3, too, which have a bit of their own.
    has(6) & has(5) | (has(21) & has(17)) << 1 | has(4) << 2
}

/// Nobody knows how to ask here, and there are ways without them.
#[cfg(not(any(target_arch = "x86_64", target_vendor = "apple", target_os = "linux")))]
fn asked() -> u32 {
    0
}
