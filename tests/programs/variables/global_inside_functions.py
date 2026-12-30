"""`global` in a function inside of one that has a variable with the same name."""
number = 5


def reads() -> None:
    number = 1

    def inner() -> int:
        global number
        return number

    print(inner(), number)


def sets() -> None:
    number = 1

    def inner() -> None:
        global number
        number = 8

    inner()
    print(number)


def changes(number: int) -> None:
    def inner() -> None:
        global number
        number += 1

    inner()
    print(number)


def deeper() -> None:
    number = 1

    def middle() -> None:
        global number

        def inner() -> int:
            return number

        print(inner(), number)

    middle()
    print(number)


def outer_global() -> None:
    global number
    number = 30

    def inner() -> int:
        return number

    def other() -> int:
        number = 4
        return number

    print(inner(), other(), number)


reads()
print(number)
sets()
print(number)
changes(1)
print(number)
deeper()
outer_global()
print(number)
