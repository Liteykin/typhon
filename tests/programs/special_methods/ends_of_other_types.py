"""A name that gets a value of another type lets go of the one that it had."""
from collections.abc import Iterator


class End:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("end", self.name)


def one_after_the_other() -> None:
    given = [End("list")]
    print("a list", len(given))
    given = (End("tuple"), 1)
    print("a tuple", given[1])
    given = 5
    print("a number", given)


def in_a_loop() -> None:
    for turn in range(3):
        value = [End(f"list {turn}")]
        print("turn", turn, len(value))
        value = {turn: End(f"dict {turn}")}
        print("again", list(value))
    print("after the loop")


def on_one_way(flag: bool) -> None:
    value = End("object")
    print(value.name)
    if flag:
        value = [End("list")]
        print("changed", len(value))
    print("the end of", flag)


def in_a_try(number: int) -> None:
    value = [End("before")]
    print(len(value))
    try:
        value = (End("inside"), 10 // number)
        print(value[1])
    except ZeroDivisionError:
        print("failed")
    print("after the try")


def in_a_generator() -> Iterator[int]:
    value = [End("first")]
    yield len(value)
    value = {1: End("second")}
    yield len(value)
    print("nearly done")


one_after_the_other()
in_a_loop()
on_one_way(True)
on_one_way(False)
in_a_try(5)
in_a_try(0)
for number in in_a_generator():
    print("got", number)
x = [End("a")]
print("first", len(x))
x = (End("b"), 1)
print("second", len(x))
for x in [End("c"), End("d")]:
    print("third", x.name)
x = 5
print("fourth", x)
