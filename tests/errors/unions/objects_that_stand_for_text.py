"""Methods of an object that is a text, or an object based on it with a method of its own."""


class Name(str):
    def upper(self) -> str:
        return "own"


class Number(int):
    def bit_length(self) -> int:
        return 0


def show(name: Name | str, number: Number | int) -> None:
    print(name.lower(), number + 1)
    print(name.upper())
    print(number.bit_length())


show("a", 1)
