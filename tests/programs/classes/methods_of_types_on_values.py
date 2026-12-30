"""These methods belong to the type. On a value, they leave it alone."""

import sys


def opposite(strand: str) -> str:
    return strand.translate(strand.maketrans("ATCG", "TAGC"))


def digits(number: int) -> int:
    total = 0
    for digit in str(number * 2):
        total += int(digit)
    return total + number % 10


data = b"ab" * len(sys.argv)
changing = bytearray(data)
number = len(sys.argv)
print(
    opposite("GCTA" * number), "a-b".translate("".maketrans({"-": "+"})), "abc".translate("".maketrans("a", "b", "c"))
)
print(data.fromhex("00ff10"), data.maketrans(b"a", b"b")[96:100], changing.fromhex("0102"))
print(number.from_bytes(b"\x01\x02", "big"), (5).from_bytes(b"\x01\x02", byteorder="little"))
# The digits of large numbers, where a zero needs no memory at all.
print([digits(number + 2**62 + i * 10**15) for i in range(20)], digits(10**30 * number))
print(sum(sum(int(x) for x in str(base**power)) for base in range(9 + number) for power in range(80)))
