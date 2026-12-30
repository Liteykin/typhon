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
    pivot = xs[(low + high) // 2]
    i = low
    j = high
    while i <= j:
        while xs[i] < pivot:
            i += 1
        while xs[j] > pivot:
            j -= 1
        if i <= j:
            x = xs[i]
            xs[i] = xs[j]
            xs[j] = x
            i += 1
            j -= 1
    quicksort(xs, low, j)
    quicksort(xs, i, high)


xs = numbers(1_000_000)
quicksort(xs, 0, len(xs) - 1)
print(xs[0], xs[500_000], xs[-1])
