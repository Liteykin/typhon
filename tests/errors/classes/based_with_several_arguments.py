"""A class below a built-in type passes one value on to it."""


class Word(str):
    pass


class Row(list[int]):
    def __len__(self) -> int:
        return 5


class Table(dict[int, int]):
    pass


def f(**names: int) -> None:
    print(names)


print(Word("a", "b"))
f(**Table({1: 2}))
match Row([1, 2]):
    case [a, b]:
        print(a, b)
