"""Sorts a list with Quicksort, written by hand."""


def numbers(count: int) -> list[int]:
    state = 42
    out: list[int] = []
    for _ in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out.append(state)
    return out


def quicksort(xs: list[int], low: int, high: int) -> None:
    if low >= high:
        return
    assert 0 <= low and high < len(xs)
    middle = (low + high) // 2
    assert 0 <= middle < len(xs)
    pivot = xs[middle]
    i = low
    j = high
    while i <= j:
        while i < len(xs) and xs[i] < pivot:
            i += 1
        while j >= 0 and xs[j] > pivot:
            j -= 1
        if i <= j:
            assert 0 <= i and j < len(xs)
            x = xs[i]
            xs[i] = xs[j]
            xs[j] = x
            i += 1
            j -= 1
    quicksort(xs, low, j)
    quicksort(xs, i, high)


xs = numbers(1_000_000)
quicksort(xs, 0, len(xs) - 1)
assert len(xs) > 500_000
print(xs[0], xs[500_000], xs[-1])
