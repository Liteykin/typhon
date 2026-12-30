# What goes into a generator with `send` and `throw`, and what comes out at its end.
import sys
from collections.abc import Generator, Iterator


def average() -> Generator[float, float, str]:
    total = 0.0
    count = 0
    mean = 0.0
    while count < 3:
        value = yield mean
        total += value
        count += 1
        mean = total / count
    return f"mean {mean}"


def ends(how: str) -> Generator[int, str, str]:
    text = yield 1
    if how == "next":
        next(iter(list[int]()))
    if how == "error":
        int(how)
    return "end " + text


def through(how: str) -> Generator[int, str, str]:
    try:
        text = yield from ends(how)
        print("got", text)
    except ValueError as e:
        print("inside", repr(e))
        yield 5
    except RuntimeError as e:
        print("inside", repr(e))
    finally:
        print("left")
    return "8"


def stubborn() -> Generator[int, None, None]:
    try:
        yield 1
    except GeneratorExit:
        yield 2


def returns_when_closed() -> Generator[int, None, int]:
    try:
        yield 1
    except GeneratorExit:
        return 7
    return 8


def catches() -> Generator[int, None, None]:
    at = 0
    while True:
        try:
            yield at
        except ValueError as e:
            print("caught", e)
            at += 10
        at += 1


def outer() -> Iterator[int]:
    text = yield from ends_after(2)
    print("inner said", text)
    yield 3


def ends_after(count: int) -> Generator[int, None, str]:
    for i in range(count):
        yield i
    return "done"


def first_two(numbers: list[int]) -> Iterator[int]:
    it = iter(numbers)
    yield next(it)
    yield next(it)


def leaves(numbers: list[int]) -> int:
    for number in first_two(numbers):
        if number == 2:
            return next(iter(list[int]()))
    return 0


def talk() -> None:
    it = average()
    print(next(it), it.send(10.0), it.send(20.0))
    try:
        it.send(60.0)
    except StopIteration as e:
        print("stop", e)
    try:
        average().send(1.0)
    except TypeError as e:
        print(e)


def end(how: str, is_plain: bool) -> None:
    g = ends(how) if is_plain else through(how)
    print(next(g))
    try:
        print(g.send("x"))
    except StopIteration as e:
        print("value", str(e), repr(e))
    except RuntimeError as e:
        print("runtime", e)
    except ValueError as e:
        print("wrong", e)
    print(next(g, 7))


def throw() -> None:
    k = catches()
    print(next(k), next(k))
    print(k.throw(ValueError("oh")))
    print(next(k))
    k.close()
    print(next(k, -5))
    g = through("")
    next(g)
    try:
        g.throw(StopIteration("given"))
    except StopIteration as e:
        print("stop", e)
    g = through("")
    try:
        g.throw(KeyError("early"))
    except KeyError as e:
        print("early", e)
    print(next(g, 9))


def close() -> None:
    s = stubborn()
    next(s)
    try:
        s.close()
    except RuntimeError as e:
        print(e)
    r = returns_when_closed()
    print(r.close())
    r = returns_when_closed()
    next(r)
    print(r.close(), r.close())


def stop_inside(numbers: list[int]) -> None:
    try:
        print(list(first_two(numbers)), sum(first_two(numbers)))
    except RuntimeError as e:
        print(e)
    try:
        for number in first_two(numbers):
            if number == 1:
                next(iter(list[int]()))
    except StopIteration as e:
        print("stop", repr(e))
    except RuntimeError as e:
        print("runtime", e)
    try:
        print(leaves(numbers))
    except StopIteration as e:
        print("stop", repr(e))
    except RuntimeError as e:
        print("runtime", e)


talk()
for how in ["", "next", "error"]:
    end(how, True)
    end(how, False)
throw()
close()
for x in outer():
    print(x)
stop_inside([1, 2, 3])
stop_inside([1][len(sys.argv) - 1 :])
