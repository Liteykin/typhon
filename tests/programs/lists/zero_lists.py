"""Lists filled with zeros: small, large, negative, signed zero, references, and caught OOM."""

import math
import sys

one = len(sys.argv)


def local_small(k: int) -> int:
    # Stays in the frame via `here.rs`, both fixed-size and growing.
    fixed = [0] * 6
    fixed[k % 6] = 7
    growing = [0] * 4
    growing.append(k)
    return sum(fixed) + sum(growing) + len(growing)


def optional_refs(n: int) -> list[str | None]:
    items: list[str | None] = [None] * n
    if n > 0:
        items[0] = "ok"
    return items


def optional_ints(n: int) -> list[int | None]:
    items: list[int | None] = [None] * n
    if n > 0:
        items[0] = 42
    return items


for n in (-3 * one, 0 * one, one, 4 * one, 1000 * one):
    ints = [0] * n
    bools = [False] * n
    pos_zeros = [0.0] * n
    neg_zeros = [-0.0] * n
    print(
        len(ints),
        sum(ints),
        len(bools),
        any(bools),
        len(pos_zeros),
        [math.copysign(1.0, x) for x in pos_zeros[:2]],
        [math.copysign(1.0, x) for x in neg_zeros[:2]],
    )

print(local_small(3 * one), optional_refs(3 * one), optional_ints(3 * one))
print(optional_refs(-1 * one), optional_ints(0 * one))

# Very large allocation raises MemoryError cleanly without crashing or mis-narrowing.
huge = one << 50
try:
    _ = [0] * huge
    print("unexpected")
except MemoryError:
    print("oom", huge == (1 << 50))
