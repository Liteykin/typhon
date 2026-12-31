"""The shortest program for it: a tuple that could also have been `None` gets into an `object`."""


def show(value: object) -> None:
    if isinstance(value, tuple):
        print(value[0], len(value))


def ask(value: tuple[float, int] | None) -> None:
    show(value)


ask((0.5, 1))
ask(None)
