"""`dir` and `vars` for values that don't all have an answer."""


class Listed:
    def __dir__(self) -> list[str]:
        return ["x"]


class Plain:
    y = 1


def show(value: Listed | Plain, number: int | str) -> None:
    print(dir(value))
    print(vars(number))
