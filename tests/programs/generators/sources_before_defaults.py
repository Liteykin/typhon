"""What a generator goes over comes before the other arguments, even if those only use built-in methods."""

from itertools import chain, groupby, islice, pairwise, takewhile


def loud(text: str) -> int:
    print(text)
    return len(text)


xs = [10, 20, 30]
print(next((c for c, d in groupby([sum(xs), 3])), xs.pop()))
xs = [10, 20, 30]
print(next((c + len(list(d)) for c, d in groupby([sum(xs[:5], 1), 1])), (xs.pop() if xs else -1000)))
xs = [10, 20, 30]
print(next((c for c in islice([sum(xs), 3], loud("stop"))), xs.pop()))
xs = [10, 20, 30]
print(next((a + b for a, b in pairwise([sum(xs), 3])), xs.pop()))
xs = [10, 20, 30]
print(sum((c for c in chain([sum(xs)], [loud("second")])), xs.pop()))
xs = [10, 20, 30]
print(next((c for c in takewhile(lambda x: x > loud("test"), [sum(xs)])), xs.pop()))


def text(n: int) -> str:
    return "x" if n else "1"


for n in range(3):
    zs = [1, 2]
    try:
        print(next((c for c in [1 // n]), int(text(n - 1))))
    except (ZeroDivisionError, ValueError) as e:
        print(type(e).__name__)
    try:
        print(sum((c for c in [6 // n]), zs[n]), max((c for c in [zs.pop(), 3]), default=zs.pop()), zs)
    except (ZeroDivisionError, IndexError) as e:
        print(type(e).__name__, zs)


class Count:
    def __init__(self) -> None:
        self.n = 1

    def up(self) -> int:
        self.n += 1
        return self.n


count = Count()
total = 1


def more() -> int:
    global total
    total += 1
    return total


print(next((c for c in [count.up()] if c > 5), count.n), next((c for c in range(more(), 0)), total))
print(sum((c for c in [count.up(), more()]), total), max((c for c in list(range(count.up(), 0))), default=count.n))
