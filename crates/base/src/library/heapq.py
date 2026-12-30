# A list where no item is smaller than the one at half its place, so that the smallest is first.
from typing import Callable, Iterable, Iterator

def heappush[T](heap: list[T], item: T) -> None:
    heap.append(item)
    _rise(heap, 0, len(heap) - 1)

def heappop[T](heap: list[T]) -> T:
    if len(heap) == 0:
        raise IndexError("index out of range")
    last = heap.pop()
    if len(heap) == 0:
        return last
    first = heap[0]
    heap[0] = last
    _sink(heap, 0)
    return first

def heapreplace[T](heap: list[T], item: T) -> T:
    if len(heap) == 0:
        raise IndexError("index out of range")
    first = heap[0]
    heap[0] = item
    _sink(heap, 0)
    return first

def heappushpop[T](heap: list[T], item: T) -> T:
    if len(heap) > 0 and heap[0] < item:
        return heapreplace(heap, item)
    return item

def heapify[T](heap: list[T]) -> None:
    for place in range(len(heap) // 2 - 1, -1, -1):
        _sink(heap, place)

def _rise[T](heap: list[T], start: int, place: int) -> None:
    item = heap[place]
    while place > start:
        above = (place - 1) >> 1
        other = heap[above]
        if not item < other:
            break
        heap[place] = other
        place = above
    heap[place] = item

# Most items belong far down. So it goes all the way, and then back up.
def _sink[T](heap: list[T], place: int) -> None:
    start = place
    end = len(heap)
    item = heap[place]
    below = 2 * place + 1
    while below < end:
        if below + 1 < end and not heap[below] < heap[below + 1]:
            below += 1
        heap[place] = heap[below]
        place = below
        below = 2 * place + 1
    heap[place] = item
    _rise(heap, start, place)

# The same with the largest first.

def heappush_max[T](heap: list[T], item: T) -> None:
    heap.append(item)
    _rise_max(heap, 0, len(heap) - 1)

def heappop_max[T](heap: list[T]) -> T:
    if len(heap) == 0:
        raise IndexError("index out of range")
    last = heap.pop()
    if len(heap) == 0:
        return last
    first = heap[0]
    heap[0] = last
    _sink_max(heap, 0)
    return first

def heapreplace_max[T](heap: list[T], item: T) -> T:
    if len(heap) == 0:
        raise IndexError("index out of range")
    first = heap[0]
    heap[0] = item
    _sink_max(heap, 0)
    return first

def heappushpop_max[T](heap: list[T], item: T) -> T:
    if len(heap) > 0 and item < heap[0]:
        return heapreplace_max(heap, item)
    return item

def heapify_max[T](heap: list[T]) -> None:
    for place in range(len(heap) // 2 - 1, -1, -1):
        _sink_max(heap, place)

def _rise_max[T](heap: list[T], start: int, place: int) -> None:
    item = heap[place]
    while place > start:
        above = (place - 1) >> 1
        other = heap[above]
        if not other < item:
            break
        heap[place] = other
        place = above
    heap[place] = item

def _sink_max[T](heap: list[T], place: int) -> None:
    start = place
    end = len(heap)
    item = heap[place]
    below = 2 * place + 1
    while below < end:
        if below + 1 < end and not heap[below + 1] < heap[below]:
            below += 1
        heap[place] = heap[below]
        place = below
        below = 2 * place + 1
    heap[place] = item
    _rise_max(heap, start, place)

# Of all items so far, only about as many stay as are needed.
def nsmallest[T](n: int, iterable: Iterable[T]) -> list[T]:
    best: list[T] = []
    is_full = False
    for item in iterable:
        if n > 0 and not (is_full and not item < best[n - 1]):
            best.append(item)
            if len(best) >= 2 * n + 50:
                best.sort()
                del best[n:]
                is_full = True
    best.sort()
    return best[:n]

def nsmallest[T, K](n: int, iterable: Iterable[T], key: Callable[[T], K]) -> list[T]:
    if n <= 0:
        return []
    best: list[tuple[K, T]] = []
    is_full = False
    for item in iterable:
        size = key(item)
        if not is_full or size < best[n - 1][0]:
            best.append((size, item))
            if len(best) >= 2 * n + 50:
                best.sort(key=lambda pair: pair[0])
                del best[n:]
                is_full = True
    best.sort(key=lambda pair: pair[0])
    return [item for _, item in best[:n]]

def nlargest[T](n: int, iterable: Iterable[T]) -> list[T]:
    best: list[T] = []
    is_full = False
    for item in iterable:
        if n > 0 and not (is_full and not best[n - 1] < item):
            best.append(item)
            if len(best) >= 2 * n + 50:
                best.sort(reverse=True)
                del best[n:]
                is_full = True
    best.sort(reverse=True)
    return best[:n]

def nlargest[T, K](n: int, iterable: Iterable[T], key: Callable[[T], K]) -> list[T]:
    if n <= 0:
        return []
    best: list[tuple[K, T]] = []
    is_full = False
    for item in iterable:
        size = key(item)
        if not is_full or best[n - 1][0] < size:
            best.append((size, item))
            if len(best) >= 2 * n + 50:
                best.sort(key=lambda pair: pair[0], reverse=True)
                del best[n:]
                is_full = True
    best.sort(key=lambda pair: pair[0], reverse=True)
    return [item for _, item in best[:n]]

# Goes over all of them at the same time. Of equal items, those of the first list come first.
def merge[T](*iterables: Iterable[T], reverse: bool = False) -> Iterator[T]:
    yield from merge(*iterables, key=lambda item: item, reverse=reverse)

def merge[T, K](*iterables: Iterable[T], key: Callable[[T], K], reverse: bool = False) -> Iterator[T]:
    # The numbers of the lists that aren't at their end, in the order of a heap.
    heap = [number for number, items in enumerate(iterables) if len(items) > 0]
    keys = {number: key(iterables[number][0]) for number in heap}
    places = [0] * len(iterables)

    def comes_first(a: int, b: int) -> bool:
        if keys[b] < keys[a] if reverse else keys[a] < keys[b]:
            return True
        return a < b and not (keys[a] < keys[b] if reverse else keys[b] < keys[a])

    def sink(place: int) -> None:
        number = heap[place]
        below = 2 * place + 1
        while below < len(heap):
            if below + 1 < len(heap) and comes_first(heap[below + 1], heap[below]):
                below += 1
            if not comes_first(heap[below], number):
                break
            heap[place] = heap[below]
            place = below
            below = 2 * place + 1
        heap[place] = number

    for place in range(len(heap) // 2 - 1, -1, -1):
        sink(place)
    while heap:
        first = heap[0]
        yield iterables[first][places[first]]
        places[first] += 1
        if places[first] < len(iterables[first]):
            keys[first] = key(iterables[first][places[first]])
        else:
            last = heap.pop()
            if not heap:
                return
            heap[0] = last
        sink(0)
