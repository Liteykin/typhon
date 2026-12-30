"""A bracket that is never closed, with longer texts after it that look like code or have brackets inside."""


def add(x: int) -> int:
    return (x +


def text() -> str:
    return """ ( " """


def more() -> str:
    # it's "one
    words = '''
def no():
    """
    '''
    return words + 1


def last(xs: list[int]) -> int:
    return xs[0


print(text() + "it\"s", 1 + "a")
