"""What a value has inside ends with it, and not before the rest of it is there."""
from dataclasses import dataclass

total = 1


class D:
    def __init__(self, k: int) -> None:
        self.k = k

    def __del__(self) -> None:
        global total
        total = total * 3 + self.k


@dataclass
class Pair:
    first: D
    second: int


class Holder:
    def __init__(self, first: D, second: int) -> None:
        self.first = first
        self.second = second


numbers = [1]


class E:
    def __del__(self) -> None:
        numbers[0] += 5


def both(k: int) -> tuple[D, int]:
    return D(k), total


def listed() -> tuple[E, int]:
    return E(), numbers[0]


def written() -> int:
    return (D(7), total)[1]


def second(pair: tuple[D, int]) -> int:
    return pair[1]


def inside() -> int:
    return ((D(3), 1), total)[1] + ((D(4), total), 1)[0][1]


def by_name(k: int) -> int:
    pair = (D(k), total)
    return pair[1]


def unpacked(k: int) -> int:
    _, number = (D(k), total)
    return number


def compared(k: int) -> tuple[bool, bool]:
    here = total
    return (D(k), total)[1] == here, (D(k), total) == (D(k), here)


def looked_for(k: int) -> bool:
    return total in (D(k), total)


def tests(k: int) -> int:
    return 1 if (D(k), total)[1] == total else 2


def last(k: int) -> int:
    return (D(k), D(k + 1), total)[-1]


def one_of_two(k: int) -> int:
    return (D(k), D(k + 1), total)[0].k + total


def loop() -> None:
    for d in (D(1), D(2)):
        print(d.k, total)
    print("after", total)
    for number in (total, D(3).k, total):
        print(number)


def swapped() -> tuple[int, D]:
    return total, D(6)


def adds(k: int) -> int:
    return both(k)[1] + total + both(k)[1]


print(both(7)[1], total)
total = 1
print(written(), total)
total = 1
print(listed()[1], numbers)
total = 1
print(second((D(5), total)), total)
total = 1
print(inside(), total)
total = 1
print(by_name(2), total)
total = 1
print(unpacked(2), total)
total = 1
print(compared(1), total)
total = 1
print(looked_for(1), total)
total = 1
print(tests(1), total)
total = 1
print(last(1), total)
total = 1
print(one_of_two(1), total)
total = 1
print(adds(1), total)
total = 1
print(Pair(D(1), total).second, total)
total = 1
print(Holder(D(1), total).second, total)
total = 1
print([D(1), D(2)][0].k, total, {"a": (D(1), total)}["a"][1], total)
total = 1
print((D(1), total)[1:], total, len((D(1), total)), total)
total = 1
print(max((total, 1), (total, 2))[1], (lambda: (D(1), total))()[1], total)
total = 1
loop()
total = 1
print(swapped()[0], total, swapped()[1].k, total)
total = 1
kept = (D(1), total)
kept = (D(2), total)
print(kept[1], total)
total = 1
print(*(D(1), total)[1:], total)
