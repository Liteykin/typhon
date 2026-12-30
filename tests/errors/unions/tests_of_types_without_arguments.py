"""`isinstance`, `any` and `all` with too few or too many arguments, right where a test is."""


def test(value: object) -> None:
    if isinstance(value):
        print(1)
    if any():
        print(2)
    if all([1], [2]):
        print(3)
    if isinstance(value, int, str):
        print(4)
