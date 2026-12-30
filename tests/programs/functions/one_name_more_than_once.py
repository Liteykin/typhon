"""Functions inside functions that have the name of another one, of a parameter or of a global variable."""


def twice() -> int:
    def step(step: int) -> int:
        return step

    first = step(5)

    def step(step: int) -> int:
        return step + 1

    return first * 10 + step(5)


def set_total() -> int:
    global total
    total = 1

    def more() -> int:
        return total + 1

    return more()


def nested() -> int:
    value = 1

    def outer() -> int:
        def one() -> int:
            return value

        def two() -> int:
            return value * 2

        return one() + two()

    value += 1
    return outer()


total = 0
print(twice(), set_total(), total, nested())
