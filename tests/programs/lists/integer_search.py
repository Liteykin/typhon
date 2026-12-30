"""A low half can match before the whole integer. The first full match inside the bounds wins."""


def find(items: list[int], key: int, start: int, stop: int) -> int:
    try:
        return items.index(key, start, stop)
    except ValueError:
        return -1


for size in [0, 1, 7, 8, 9, 15, 16, 17, 31, 32, 33]:
    items = [(i + 1) * 2**32 - 1 for i in range(size)]
    print(-1 in items, find(items, -1, 0, size))
    for at in range(size):
        saved = items[at]
        items[at] = -1
        both = items + items
        print(-1 in items, find(both, -1, 0, size * 2), find(both, -1, at + 1, size * 2))
        print(find(items, -1, -size, at), find(items, -1, at, at + 1), find(items, saved, 0, size))
        items[at] = saved
    print(items[:2], items[-2:], items[1:4], items[1::2])
