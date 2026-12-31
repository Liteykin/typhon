# The functions and constants of `enum` and `abc`.

from enum import StrEnum

class EnumCheck(StrEnum):
    CONTINUOUS = "no skipped integer values"
    NAMED_FLAGS = "multi-flag aliases may not contain unnamed flags"
    UNIQUE = "one name per value"

CONTINUOUS = EnumCheck.CONTINUOUS
NAMED_FLAGS = EnumCheck.NAMED_FLAGS
UNIQUE = EnumCheck.UNIQUE

# The sign stands before the bits, as in `0b1 011` for -5.
def bin(num: int, max_bits: int | None = None) -> str:
    size = num.bit_length()
    digits = f"{num if num >= 0 else num + (1 << size):0{size}b}" if size else ""
    sign = "0" if num >= 0 else "1"
    if max_bits is not None and len(digits) < max_bits:
        digits = (sign * max_bits + digits)[-max_bits:]
    return f"0b{sign} {digits}"

def show_flag_values(value: int) -> list[int]:
    if value < 0:
        raise ValueError(f"{value} is not a positive integer")
    return [1 << bit for bit in range(value.bit_length()) if value >> bit & 1]

def show_flag_values[F](value: F) -> list[int]:
    return show_flag_values(value.value)

# No class can get other methods later, so nothing ever changes.
def get_cache_token() -> int:
    return 0
