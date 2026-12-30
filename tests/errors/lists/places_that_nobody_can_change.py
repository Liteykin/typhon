"""Only lists, dictionaries and some others have places that can change."""


def one_of_two(value: int | list[int]) -> None:
    value[0] = 5


def maybe(pair: tuple[int, int] | None) -> None:
    pair[0] = 5


def texts(text: str, data: bytes) -> None:
    text[0] = "a"
    del text[0]
    data[0] = 5
    data[1:2] = b"a"
    del data[0]


def tuples(pair: tuple[int, int] | tuple[str, str]) -> None:
    pair[0] = 5
