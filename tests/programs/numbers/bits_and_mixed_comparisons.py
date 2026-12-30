"""How many bits a sum of numbers has, and comparisons of an `int` with a `float`."""


def bits(number: int) -> int:
    return number.bit_length() + (~number).bit_count() + (1 << number).bit_length()


def is_less(whole: int, other: float) -> bool:
    return whole < other or whole == other or whole > 2**60


print(bits(5), bits(1000), is_less(5, 2.5), is_less(2**70, 1e30), is_less(3, 3.0))
