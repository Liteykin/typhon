//! Decimal digits, eight at a time.

const ZEROS: u64 = 0x3030_3030_3030_3030;

/// The eight digits of a number below 10**8, one per byte, with the first one in the lowest byte.
/// The number is split in halves three times, each time in all parts at once.
#[inline(always)]
fn eight(value: u32) -> u64 {
    let value = value as u64;
    let halves = (value / 10_000) | ((value % 10_000) << 32);
    let hundreds = ((halves * 10_486) >> 20) & 0x7F_0000_007F;
    let pairs = hundreds | ((halves - 100 * hundreds) << 16);
    let tens = ((pairs * 103) >> 10) & 0x000F_000F_000F_000F;
    tens | ((pairs - 10 * tens) << 8)
}

/// Writes a whole number without leading zeros, and returns its size, which is at most 20.
#[inline(always)]
pub fn write_whole(out: &mut [u8; 24], value: u64) -> usize {
    const E8: u64 = 100_000_000;
    if value < E8 {
        return write_first(out, value as u32);
    }
    let (rest, low) = (value / E8, (value % E8) as u32);
    let size = if rest < E8 {
        write_first(out, rest as u32)
    } else {
        let size = write_first(out, (rest / E8) as u32);
        write_eight(&mut out[size..], (rest % E8) as u32);
        size + 8
    };
    write_eight(&mut out[size..], low);
    size + 8
}

#[inline(always)]
fn write_eight(out: &mut [u8], value: u32) {
    out[..8].copy_from_slice(&(eight(value) | ZEROS).to_le_bytes());
}

/// Writes up to eight digits without leading zeros.
#[inline(always)]
fn write_first(out: &mut [u8; 24], value: u32) -> usize {
    if value < 10 {
        out[0] = b'0' + value as u8;
        return 1;
    }
    let digits = eight(value);
    let skip = digits.trailing_zeros() / 8;
    out[..8].copy_from_slice(&((digits | ZEROS) >> (8 * skip)).to_le_bytes());
    8 - skip as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn matches_the_standard_library() {
        let powers = (0..20).map(|p| 10u64.pow(p));
        let mut state = 1u64;
        let random = (0..200_000).map(|i| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            state >> (i % 64)
        });
        for value in powers.flat_map(|p| [p - 1, p, p + 1]).chain([u64::MAX]).chain(random).chain(0..20_000) {
            let mut out = [0; 24];
            let size = write_whole(&mut out, value);
            assert_eq!(core::str::from_utf8(&out[..size]).unwrap(), value.to_string());
        }
    }
}
