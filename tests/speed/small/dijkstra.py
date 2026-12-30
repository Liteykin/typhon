"""The shortest ways through a graph, with a heap of tuples in a list."""


def push(heap: list[tuple[int, int]], item: tuple[int, int]) -> None:
    heap.append(item)
    at = len(heap) - 1
    while at > 0:
        up = (at - 1) // 2
        if heap[up] <= item:
            break
        heap[at] = heap[up]
        at = up
    heap[at] = item


def pop(heap: list[tuple[int, int]]) -> tuple[int, int]:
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


def main() -> None:
    size = 50_000
    ways = [[((i * 7 + k * 13) % size, (i * k) % 17 + 1) for k in range(1, 6)] for i in range(size)]
    total = 0
    for start in range(5):
        far = [-1] * size
        heap = [(0, start)]
        while heap:
            distance, place = pop(heap)
            if far[place] >= 0:
                continue
            far[place] = distance
            for to, cost in ways[place]:
                if far[to] < 0:
                    push(heap, (distance + cost, to))
        total += sum(far)
    print(total)


main()
