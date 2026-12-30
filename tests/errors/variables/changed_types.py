"""A parameter that gets a value of another type."""


def lines(text: str) -> list[str]:
    text = text.split()
    return text


def in_a_loop(words: list[str]) -> None:
    word = 1
    for other in words:
        print(word)
        word = other


def on_one_side(text: str, is_long: bool) -> None:
    if is_long:
        text = len(text)
    print(text)


def again(text: str) -> None:
    text: int = len(text)
    text = "a"


def taken(text: str) -> None:
    def show() -> None:
        print(text)

    text = 1
    show()
