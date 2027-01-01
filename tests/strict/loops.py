"""Loops over lists where every index and every sum is proven, as strict mode asks for it."""


def best(weights: list[int], values: list[int], room: int) -> int:
    assert len(weights) == len(values) and 0 <= room <= 1_000_000
    table = [0] * (room + 1)
    for i in range(len(weights)):
        weight = weights[i]
        value = values[i]
        assert 0 <= weight <= 1_000_000 and 0 <= value <= 1_000_000
        for left in range(room, weight - 1, -1):
            other = table[left - weight]
            assert other < 1_000_000_000_000
            table[left] = max(table[left], other + value)
    return table[room]


def matrix(size: int, seed: float) -> list[list[float]]:
    assert size <= 1_000_000
    return [[seed + float(row * column) for column in range(size)] for row in range(size)]


def multiply(a: list[list[float]], b: list[list[float]], size: int) -> list[list[float]]:
    assert len(a) == size and len(b) == size
    result: list[list[float]] = []
    for i in range(size):
        row = a[i]
        assert len(row) == size
        out = [0.0] * size
        for j in range(size):
            x = row[j]
            other = b[j]
            assert len(other) == size
            for k in range(size):
                out[k] += x * other[k]
        result.append(out)
    return result


def trace(m: list[list[float]]) -> float:
    total = 0.0
    for i, row in enumerate(m):
        if i < len(row):
            total += row[i]
    return total


def quicksort(xs: list[int], low: int, high: int) -> None:
    assert 0 <= low and high < len(xs)
    if low >= high:
        return
    pivot = xs[(low + high) // 2]
    i = low
    j = high
    while i <= j:
        while i < high and xs[i] < pivot:
            i += 1
        while j > low and xs[j] > pivot:
            j -= 1
        if i <= j:
            xs[i], xs[j] = xs[j], xs[i]
            i += 1
            j -= 1
    quicksort(xs, low, j)
    quicksort(xs, i, high)


def numbers(count: int) -> list[int]:
    state = 42
    out: list[int] = []
    for _ in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out.append(state)
    return out


def each_third(xs: list[int]) -> int:
    ys = sorted(xs)
    total = 0
    for i in range(0, len(xs), 3):
        total ^= ys[i]
    return total


def smooth(size: int, rounds: int) -> float:
    assert 0 < size <= 1_000_000
    a = [float(i % 10) for i in range(size)]
    b = [0.0] * size
    for _ in range(rounds):
        for i in range(1, size - 1):
            b[i] = 0.25 * a[i - 1] + 0.5 * a[i] + 0.25 * a[i + 1]
        a, b = b, a
    return a[size // 2]


def small_sum(xs: list[int]) -> int:
    result = 0
    for x in xs:
        assert -1_000_000 <= x <= 1_000_000
        result += x
    return result


def sums(size: int, rounds: int) -> int:
    assert 0 < size <= 1_000_000 and rounds <= 1_000_000
    xs = [i % 1000 for i in range(size)]
    result = 0
    for i in range(rounds):
        place = i % size
        old = xs[place]
        assert old < 1_000_000
        xs[place] = old + 1
        part = small_sum(xs)
        assert abs(part) < 1_000_000_000_000
        result += part
    return result


def sift_one_based(heap: list[int], size: int) -> int:
    assert 0 < size < len(heap)
    top = heap[1]
    tail = heap[size]
    size -= 1
    j = 1
    while j * 2 <= size:
        c = j * 2
        if c < size and heap[c + 1] < heap[c]:
            c += 1
        if tail <= heap[c]:
            break
        heap[j] = heap[c]
        j = c
    heap[j] = tail
    return top


def sift_zero_based(heap: list[int]) -> int:
    assert heap
    first, item = heap[0], heap.pop()
    size, at = len(heap), 0
    if size == 0:
        return first
    while True:
        down = 2 * at + 1
        if down >= size:
            break
        if down + 1 < size and heap[down + 1] < heap[down]:
            down += 1
        if item <= heap[down]:
            break
        heap[at] = heap[down]
        at = down
    heap[at] = item
    return first


some = numbers(1000)
print(best([i * 37 % 91 + 5 for i in range(40)], [i * 53 % 97 + 1 for i in range(40)], 1000))
print(trace(multiply(matrix(20, 1.0), matrix(20, 2.0), 20)), each_third(some), smooth(100, 20), sums(100, 50))
quicksort(some, 0, len(some) - 1)
print(some[:3], sift_one_based([0, 1, 3, 2, 5, 4], 5), sift_zero_based([1, 3, 2, 5, 4]))
