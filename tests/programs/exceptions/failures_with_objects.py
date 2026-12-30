"""Failures that go on in the same way, with other objects to release and other values."""


class Box:
    def __init__(self, name: str) -> None:
        self.name = name


def risky(n: int) -> int:
    if n == 0:
        raise ValueError("no")
    return n


def zeros(a: int, b: int, name: str) -> float:
    first = Box(name + "1")
    x = 0.0
    try:
        risky(a)
        second = Box(name + "2")
        x = -0.0
        risky(b)
        x = float(len(first.name) + len(second.name))
    except ValueError:
        return x
    return x


print(zeros(0, 0, "a"), zeros(1, 0, "a"), zeros(1, 1, "a"))


def rounds(n: int, name: str) -> list[str]:
    found: list[str] = []
    for i in range(n):
        first = Box(name + str(i))
        try:
            for j in range(3):
                second = Box(first.name + str(j))
                risky(j - i)
                third = Box(second.name + "x")
                risky(i - 2)
                found.append(first.name + second.name + third.name)
        except ValueError:
            found.append("failed " + first.name)
    return found


print(rounds(5, "b"))


def steps(n: int, name: str) -> str:
    first = Box(name + "1")
    risky(n)
    second = Box(name + "2")
    risky(n - 1)
    third = Box(name + "3")
    risky(n - 2)
    fourth = Box(name + "4")
    risky(n - 3)
    return first.name + second.name + third.name + fourth.name


def tried(n: int) -> str:
    try:
        return steps(n, "c")
    except ValueError as error:
        return f"{n}: {error}"


print([tried(n) for n in range(5)])


def nested(n: int, name: str) -> list[str]:
    log = [name]
    first = Box(name + "1")
    try:
        second = Box(name + "2")
        try:
            risky(n)
            third = Box(name + "3")
            risky(n - 1)
            log.append(third.name)
            risky(n - 2)
            log.append(second.name)
        except ValueError:
            log.append("inner " + second.name)
            fourth = Box(name + "4")
            risky(n - 1)
            log.append(fourth.name)
        finally:
            log.append("last " + first.name)
            risky(n - 3)
    except ValueError:
        log.append("outer " + first.name)
    return log


for n in range(5):
    print(nested(n, "d"))


def while_searching(words: list[str], wanted: int) -> tuple[int, str]:
    found = 0
    for word in words:
        box = Box(word)
        try:
            number = Box(box.name + "!")
            risky(len(number.name) - 2)
            if len(word) == wanted:
                break
            other = Box(number.name + "?")
            risky(len(other.name) - 5)
        except ValueError:
            found += 1
            continue
        found += len(other.name)
    else:
        return found, "none"
    return found, box.name


print(while_searching(["a", "bb", "ccc", "dddd"], 4), while_searching(["a", "bb", "ccc"], 7))


def numbers(n: int, large: int) -> int:
    first = large + n
    risky(n)
    second = first * large
    risky(n - 1)
    third = second * large
    risky(n - 2)
    return third - second


def tried_numbers(n: int) -> int:
    try:
        return numbers(n, 10**15)
    except ValueError:
        return -n


print([tried_numbers(n) for n in range(4)])
