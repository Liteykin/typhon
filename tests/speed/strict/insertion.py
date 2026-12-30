"""Sorts a list by moving each number down to its place."""


def numbers(count: int) -> list[int]:
    state = 42
    out: list[int] = []
    for _ in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out.append(state)
    return out


def insertion_sort(xs: list[int]) -> None:
    for i in range(1, len(xs)):
        x = xs[i]
        j = i
        while j > 0 and xs[j - 1] > x:
            xs[j] = xs[j - 1]
            j -= 1
        xs[j] = x


xs = numbers(12_000)
insertion_sort(xs)
assert len(xs) > 6_000
print(xs[0], xs[6_000], xs[-1])
