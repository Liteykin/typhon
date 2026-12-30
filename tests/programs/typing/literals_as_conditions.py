"""Values of `Literal` types as conditions, and chosen by one."""

from typing import Literal


def show(number: Literal[1, 0], text: Literal["a", ""], data: Literal[b"a", b""], mixed: Literal["a", 1]) -> None:
    if number:
        print("one", number)
    else:
        print("zero", number)
    if text:
        print("a", text)
    else:
        print("nothing", repr(text))
    if not data:
        print("no bytes")
    chosen: Literal[1, 0, 2] = number if text else 2
    if mixed:
        print(mixed, chosen)


show(1, "a", b"a", "a")
show(0, "", b"", 1)
