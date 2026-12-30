"""Generators as arguments, and when each of them gives its next item."""

from collections.abc import Iterable, Iterator


def total(values: Iterable[int]) -> int:
    result = 0
    for value in values:
        print("add", value)
        result += value
    return result


def first_big(values: Iterable[int], limit: int) -> int:
    for value in values:
        if value > limit:
            return value
    return -1


def numbers(count: int) -> Iterator[int]:
    print("start")
    for number in range(count):
        print("give", number)
        yield number
    print("end")


def mean(values: Iterable[float]) -> float:
    values = list(values)
    return sum(values) / len(values)


def evens(values: Iterable[int]) -> Iterator[int]:
    for value in values:
        if value % 2 == 0:
            yield value


def names(items: Iterable[str]) -> str:
    return ", ".join(items)


def largest(values: Iterable[int]) -> int:
    return max(values, default=0)


def show(n: int) -> int:
    print("make", n)
    return n * n


def careful(values: Iterable[int]) -> int:
    count = 0
    try:
        for value in values:
            count += value
    except ZeroDivisionError as error:
        print("stopped:", error)
    else:
        print("all")
    return count


class Shelf:
    def __init__(self, books: Iterable[str]) -> None:
        self.books = [book.title() for book in books]

    def add(self, more: Iterable[str]) -> int:
        count = 0
        for number, book in enumerate(more, 1):
            self.books.append(book)
            count = number
        return count

    def __iter__(self) -> Iterator[str]:
        for book in self.books:
            yield book


xs = [3, 1, 2]
print(total(x * 2 for x in xs))
print(total(numbers(3)))
print(first_big((show(n) for n in range(10)), 5))
print(first_big(numbers(10), 2))
print(mean(x / 2 for x in xs))
print(list(evens(numbers(5))))
print(total(evens(n + 1 for n in range(6))))
print(names(str(x) for x in xs), names(n for n in ["a"]))
print(largest(x for x in xs if x < 3), largest(x for x in xs if x > 3))
print(careful(10 // x for x in xs))
print(careful(10 // (x - 1) for x in xs))
shelf = Shelf(name for name in ["one two", "three"])
print(shelf.add(b + "!" for b in ["x", "y"]), shelf.books)
print(names(shelf))
print(total(first_big((a * b for a in xs), 2) for b in range(1, 4)))
for value in evens(show(x) for x in xs):
    print("got", value)


def local(count: int) -> int:
    factor = count
    pairs = [(1, 2), (3, 4)]
    return total(a * b * factor for a, b in pairs) + total(show(n) for n in xs if n != factor)


print(local(2))
print(total(map(show, xs)), total(filter(lambda n: n > 1, xs)))
print(total(a * b for a, b in zip(xs, range(5))), sum(evens(xs)))
print(total({1, 2}), total({5: "a"}), total((1, 2, 3)), total([]))
