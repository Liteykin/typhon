"""A class based on `str` with its own `upper` isn't an ordinary text."""


class Loud(str):
    def upper(self) -> str:
        return "own"


def shout(text: str) -> str:
    return str.upper(text)


print(str.upper(Loud("a")))
print(shout(Loud("b")))
