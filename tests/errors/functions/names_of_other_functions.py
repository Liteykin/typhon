"""Functions that return something else, for a name that can still mean the first one."""


def more(n: int) -> int:
    return n + 1


def drawn(n: int) -> str:
    return "g" * n


def one_of_two(is_text: bool) -> None:
    a = more
    if is_text:
        a = drawn
    print(a(2))


def next_round() -> None:
    b = more
    for n in range(3):
        print(b(n))
        b = drawn


def seen_inside() -> None:
    c = more

    def use() -> None:
        print(c(2))

    use()
    c = drawn
    use()


shared = more


def use_shared() -> None:
    print(shared(2))


use_shared()
shared = drawn
use_shared()
one_of_two(True)
next_round()
seen_inside()
