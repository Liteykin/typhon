from collections.abc import Iterator, Generator
from contextlib import contextmanager


@contextmanager
def opened(name: str) -> Iterator[str]:
    print("open", name)
    try:
        yield name
    finally:
        print("close", name)


def lines(name: str) -> Iterator[str]:
    with opened(name) as file:
        for c in file:
            yield c


def all_kinds(n: int) -> Iterator[int]:
    try:
        for i in range(n):
            yield 6 // (3 - i)
    except:
        print("ended")
        raise


def in_finally(n: int) -> Iterator[int]:
    try:
        yield 6 // n
    finally:
        yield 100


def base(n: int) -> Iterator[int]:
    try:
        yield 6 // n
    except BaseException as e:
        print("base", repr(e))
        yield 50


def in_handler(n: int) -> Iterator[int]:
    try:
        yield 6 // n
    except ZeroDivisionError as e:
        yield 51
        print(e)
        yield 52


for c in lines("abc"):
    if c == "b":
        break
    print(c)
print(list(lines("xy")))
it = lines("pq")
print(next(it))
for x in it:
    print(x)
for n in range(5):
    try:
        for i in all_kinds(n):
            print(i)
    except ZeroDivisionError as e:
        print("zero", e)
for i in all_kinds(2):
    break
print("next")
for n in range(2):
    try:
        for i in in_finally(n):
            print(i)
    except ZeroDivisionError as e:
        print("zero", e)
    print(list(base(n)), list(in_handler(n)))
try:
    for i in base(1):
        raise KeyError(i)
except KeyError as e:
    print("key", e)
