"""A parameter after `**options`."""


def show(title: str, **options: int) -> None:
    print(title, options)


def plain(a: int, b: int = 2) -> None:
    print(a, b)


def bad(**options: int, a: int) -> None:
    pass
